//! Root of the Elm loop: state (Model), Message, update and view.
//!
//! The `MemoryRepository` is the source of truth; `data` is a cached snapshot
//! the `view` renders. Mutations go through the repository, then the snapshot
//! is refreshed. Swapping in `SqliteRepository` later touches only `boot`.

use iced::time::{Duration, Instant};
use iced::widget::{operation, stack};
use iced::{Element, Point, Task};
use task_core::{
    fixtures, AppData, MemoryRepository, Repository, Source, Task as CoreTask, TaskId, TaskList,
    TaskListId, INBOX_TITLE,
};

use crate::ui;

/// Widget id of the inline "new task" field, used to focus it on open.
pub const INLINE_INPUT_ID: &str = "inline-add-task";
/// Widget id of the edit-task field, focused on open.
pub const EDIT_INPUT_ID: &str = "edit-task-input";

/// The currently open dialog, if any.
pub enum Modal {
    NewTask {
        input: String,
        list_id: TaskListId,
    },
    NewList {
        input: String,
    },
    ListOptions {
        list_id: TaskListId,
        anchor: Option<Point>,
    },
}

/// In-card inline task draft (Google-Tasks style add row).
pub struct InlineDraft {
    pub list_id: TaskListId,
    pub text: String,
}

/// In-place edit of an existing task's title.
pub struct EditDraft {
    pub task_id: TaskId,
    pub original_text: String,
    pub text: String,
}

#[derive(Debug, Clone)]
enum UndoAction {
    RenameTask {
        task_id: TaskId,
        before: String,
    },
    DeleteTask {
        task: CoreTask,
    },
    DeleteList {
        list: TaskList,
        tasks: Vec<CoreTask>,
    },
    SetTaskDone {
        task_id: TaskId,
        before: Option<i64>,
    },
}

#[derive(Debug, Clone)]
pub struct FeedbackPulse {
    pub task_id: TaskId,
    pub started_at: Instant,
}

pub struct App {
    repo: MemoryRepository,
    pub data: AppData,
    pub modal: Option<Modal>,
    pub adding: Option<InlineDraft>,
    pub editing: Option<EditDraft>,
    pub hovered_task: Option<TaskId>,
    pub hovered_list: Option<TaskListId>,
    pub dragging_list: Option<TaskListId>,
    pub cursor_position: Option<Point>,
    pub drag_cursor: Option<Point>,
    pub now: Instant,
    pub feedback: Vec<FeedbackPulse>,
    pub inbox_id: TaskListId,
    undo_stack: Vec<UndoAction>,
}

#[derive(Debug, Clone)]
pub enum Message {
    ToggleTaskDone(TaskId),
    DeleteTask(TaskId),
    DeleteList(TaskListId),
    OpenListOptions(TaskListId),
    OpenCapture,
    NewList,
    OpenEditTask(TaskId),
    EditTaskInput(String),
    EditTaskSubmit,
    SelectCaptureList(TaskListId),
    ModalInput(String),
    ModalSubmit,
    CloseModal,
    StartInlineAdd(TaskListId),
    InlineAddInput(String),
    InlineAddSubmit,
    HoverTask(Option<TaskId>),
    HoverList(Option<TaskListId>),
    StartListDrag(TaskListId),
    DragOverList(TaskListId),
    EndListDrag,
    CursorMoved(Point),
    Undo,
    Tick(Instant),
    Escape,
    Noop,
}

pub fn boot() -> App {
    let mut repo = MemoryRepository::seeded(fixtures::sample_data());
    let inbox_id = ensure_inbox(&mut repo);
    order_recent_first(&mut repo);
    let data = repo.load().expect("load seeded data");
    App {
        repo,
        data,
        modal: None,
        adding: None,
        editing: None,
        hovered_task: None,
        hovered_list: None,
        dragging_list: None,
        cursor_position: None,
        drag_cursor: None,
        now: Instant::now(),
        feedback: Vec::new(),
        inbox_id,
        undo_stack: Vec::new(),
    }
}

/// Find the Inbox list or create it, returning its id. Keeps a guaranteed
/// default capture target without a list picker.
fn ensure_inbox(repo: &mut MemoryRepository) -> TaskListId {
    let data = repo.load().expect("load for inbox lookup");
    match data.lists.iter().find(|l| l.title == INBOX_TITLE) {
        Some(list) => list.id,
        None => repo.create_list(INBOX_TITLE).expect("create inbox").id,
    }
}

pub fn update(state: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::ToggleTaskDone(id) => {
            let before = state
                .data
                .tasks
                .iter()
                .find(|task| task.id == id)
                .and_then(|task| task.completed_at);
            if let Ok(task) = state.repo.toggle_done(id) {
                state.undo_stack.push(UndoAction::SetTaskDone {
                    task_id: id,
                    before,
                });
                move_list_to_front(state, task.list_id);
                refresh(state);
                pulse(state, id);
            }
        }
        Message::DeleteTask(id) => {
            if let Ok(task) = state.repo.delete_task(id) {
                let list_id = task.list_id;
                if state
                    .editing
                    .as_ref()
                    .is_some_and(|draft| draft.task_id == id)
                {
                    state.editing = None;
                }
                state.hovered_task = None;
                state.feedback.retain(|pulse| pulse.task_id != id);
                state.undo_stack.push(UndoAction::DeleteTask { task });
                move_list_to_front(state, list_id);
                refresh(state);
            }
        }
        Message::DeleteList(id) => {
            if id == state.inbox_id {
                return Task::none();
            }
            if let Ok((list, tasks)) = state.repo.delete_list(id) {
                let deleted_task_ids: Vec<TaskId> = tasks.iter().map(|task| task.id).collect();
                if state
                    .adding
                    .as_ref()
                    .is_some_and(|draft| draft.list_id == id)
                {
                    state.adding = None;
                }
                if state
                    .editing
                    .as_ref()
                    .is_some_and(|draft| deleted_task_ids.contains(&draft.task_id))
                {
                    state.editing = None;
                }
                state.hovered_list = None;
                state.hovered_task = None;
                state.dragging_list = None;
                state.drag_cursor = None;
                state.modal = None;
                state
                    .feedback
                    .retain(|pulse| !deleted_task_ids.contains(&pulse.task_id));
                state
                    .undo_stack
                    .push(UndoAction::DeleteList { list, tasks });
                refresh(state);
            }
        }
        Message::OpenCapture => {
            state.editing = None;
            state.modal = Some(Modal::NewTask {
                input: String::new(),
                list_id: state.inbox_id,
            })
        }
        Message::NewList => {
            state.editing = None;
            state.modal = Some(Modal::NewList {
                input: String::new(),
            })
        }
        Message::OpenListOptions(id) => {
            state.editing = None;
            state.adding = None;
            state.dragging_list = None;
            state.drag_cursor = None;
            state.modal = Some(Modal::ListOptions {
                list_id: id,
                anchor: state.cursor_position,
            });
        }
        Message::OpenEditTask(id) => {
            if let Some(task) = state.data.tasks.iter().find(|t| t.id == id) {
                state.modal = None;
                state.adding = None;
                state.editing = Some(EditDraft {
                    task_id: id,
                    original_text: task.title.clone(),
                    text: task.title.clone(),
                });
                return operation::focus(EDIT_INPUT_ID);
            }
        }
        Message::EditTaskInput(text) => {
            if let Some(draft) = &mut state.editing {
                draft.text = text;
            }
        }
        Message::EditTaskSubmit => return submit_edit(state),
        Message::SelectCaptureList(id) => {
            if let Some(Modal::NewTask { list_id, .. }) = &mut state.modal {
                *list_id = id;
            }
        }
        Message::ModalInput(text) => match &mut state.modal {
            Some(Modal::NewTask { input, .. }) | Some(Modal::NewList { input }) => *input = text,
            _ => {}
        },
        Message::ModalSubmit => submit_modal(state),
        Message::CloseModal => state.modal = None,
        Message::StartInlineAdd(list_id) => {
            state.editing = None;
            state.adding = Some(InlineDraft {
                list_id,
                text: String::new(),
            });
            return operation::focus(INLINE_INPUT_ID);
        }
        Message::InlineAddInput(text) => {
            if let Some(draft) = &mut state.adding {
                draft.text = text;
            }
        }
        Message::InlineAddSubmit => return submit_inline(state),
        Message::HoverTask(id) => state.hovered_task = id,
        Message::HoverList(id) => state.hovered_list = id,
        Message::StartListDrag(id) => {
            state.dragging_list = Some(id);
            state.hovered_list = Some(id);
        }
        Message::DragOverList(target_id) => {
            state.hovered_list = Some(target_id);
            if state
                .dragging_list
                .is_some_and(|dragging_id| dragging_id != target_id)
            {
                reorder_dragged_list(state, target_id);
            }
        }
        Message::EndListDrag => {
            state.dragging_list = None;
            state.drag_cursor = None;
        }
        Message::CursorMoved(position) => {
            state.cursor_position = Some(position);
            if state.dragging_list.is_some() {
                state.drag_cursor = Some(position);
            }
        }
        Message::Undo => return undo(state),
        Message::Tick(now) => {
            state.now = now;
            prune_feedback(state);
        }
        Message::Escape => {
            if state.modal.is_some() {
                state.modal = None;
            } else if state.editing.is_some() {
                state.editing = None;
            } else {
                state.adding = None;
            }
        }
        Message::Noop => {}
    }
    Task::none()
}

fn submit_modal(state: &mut App) {
    match &state.modal {
        Some(Modal::NewTask { input, list_id }) => {
            if !input.trim().is_empty() {
                if let Ok(task) = state.repo.create_task(Some(*list_id), input, Source::InApp) {
                    move_list_to_front(state, task.list_id);
                    refresh(state);
                    pulse(state, task.id);
                }
            }
            state.modal = None;
        }
        Some(Modal::NewList { input }) => {
            if !input.trim().is_empty() {
                if let Ok(list) = state.repo.create_list(input) {
                    move_list_to_front(state, Some(list.id));
                    refresh(state);
                }
            }
            state.modal = None;
        }
        _ => {}
    }
}

/// Commit an in-place task title edit. Empty titles are not saved; the editor
/// stays focused so the user can either type a valid title or press Esc.
fn submit_edit(state: &mut App) -> Task<Message> {
    let Some(draft) = &state.editing else {
        return Task::none();
    };
    let text = draft.text.trim().to_string();
    if text.is_empty() {
        return operation::focus(EDIT_INPUT_ID);
    }

    let task_id = draft.task_id;
    let before = draft.original_text.clone();
    if text == before {
        state.editing = None;
        return Task::none();
    }

    if let Ok(task) = state.repo.rename_task(task_id, &text) {
        state
            .undo_stack
            .push(UndoAction::RenameTask { task_id, before });
        move_list_to_front(state, task.list_id);
        refresh(state);
        pulse(state, task_id);
    }
    state.editing = None;
    Task::none()
}

/// Commit the inline draft. Empty submit closes the editor; otherwise the task
/// is created and the editor stays open and refocused for rapid entry.
fn submit_inline(state: &mut App) -> Task<Message> {
    let Some(draft) = &state.adding else {
        return Task::none();
    };
    let text = draft.text.trim().to_string();
    let list_id = draft.list_id;

    if text.is_empty() {
        state.adding = None;
        return Task::none();
    }

    if let Ok(task) = state.repo.create_task(Some(list_id), &text, Source::InApp) {
        move_list_to_front(state, task.list_id);
        refresh(state);
        pulse(state, task.id);
    }
    if let Some(draft) = &mut state.adding {
        draft.text.clear();
    }
    operation::focus(INLINE_INPUT_ID)
}

fn undo(state: &mut App) -> Task<Message> {
    if let Some(draft) = &mut state.editing {
        draft.text = draft.original_text.clone();
        return operation::focus(EDIT_INPUT_ID);
    }
    if state.modal.is_some() || state.adding.is_some() {
        return Task::none();
    }

    let Some(action) = state.undo_stack.pop() else {
        return Task::none();
    };

    match action {
        UndoAction::RenameTask { task_id, before } => {
            if let Ok(task) = state.repo.rename_task(task_id, &before) {
                move_list_to_front(state, task.list_id);
                refresh(state);
                pulse(state, task_id);
            }
        }
        UndoAction::DeleteTask { task } => {
            let task_id = task.id;
            let list_id = task.list_id;
            if state.repo.restore_task(task).is_ok() {
                move_list_to_front(state, list_id);
                refresh(state);
                pulse(state, task_id);
            }
        }
        UndoAction::DeleteList { list, tasks } => {
            if state.repo.restore_list(list, tasks).is_ok() {
                refresh(state);
            }
        }
        UndoAction::SetTaskDone { task_id, before } => {
            if let Ok(task) = state.repo.set_completed_at(task_id, before) {
                move_list_to_front(state, task.list_id);
                refresh(state);
                pulse(state, task_id);
            }
        }
    }

    Task::none()
}

fn refresh(state: &mut App) {
    state.data = state.repo.load().expect("reload snapshot");
}

fn order_recent_first(repo: &mut MemoryRepository) {
    let mut lists = repo.load().expect("load for recent list order").lists;
    lists.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    let ids: Vec<TaskListId> = lists.iter().map(|list| list.id).collect();
    let _ = repo.reorder_lists(&ids);
}

fn move_list_to_front(state: &mut App, list_id: Option<TaskListId>) {
    let Some(list_id) = list_id else {
        return;
    };

    let mut ids: Vec<TaskListId> = state
        .repo
        .load()
        .expect("load for list reorder")
        .lists
        .iter()
        .map(|list| list.id)
        .collect();

    ids.retain(|id| *id != list_id);
    ids.insert(0, list_id);
    let _ = state.repo.reorder_lists(&ids);
}

fn reorder_dragged_list(state: &mut App, target_id: TaskListId) {
    let Some(dragging_id) = state.dragging_list else {
        return;
    };

    let mut lists = state.data.lists.clone();
    let Some(from) = lists.iter().position(|list| list.id == dragging_id) else {
        return;
    };
    let Some(to) = lists.iter().position(|list| list.id == target_id) else {
        return;
    };

    let dragged = lists.remove(from);
    lists.insert(to, dragged);

    let ids: Vec<TaskListId> = lists.iter().map(|list| list.id).collect();
    let _ = state.repo.reorder_lists(&ids);
    state.data.lists = lists;
}

fn pulse(state: &mut App, task_id: TaskId) {
    let now = Instant::now();
    state.now = now;
    state.feedback.retain(|pulse| pulse.task_id != task_id);
    state.feedback.push(FeedbackPulse {
        task_id,
        started_at: now,
    });
}

fn prune_feedback(state: &mut App) {
    let now = state.now;
    state
        .feedback
        .retain(|pulse| now.duration_since(pulse.started_at) < feedback_duration());
}

pub fn feedback_duration() -> Duration {
    Duration::from_millis(180)
}

pub fn has_active_feedback(state: &App) -> bool {
    state
        .feedback
        .iter()
        .any(|pulse| state.now.duration_since(pulse.started_at) < feedback_duration())
}

pub fn feedback_alpha(state: &App, task_id: TaskId) -> f32 {
    state
        .feedback
        .iter()
        .filter(|pulse| pulse.task_id == task_id)
        .map(|pulse| {
            let elapsed = state.now.duration_since(pulse.started_at);
            let duration = feedback_duration().as_secs_f32();
            (1.0 - (elapsed.as_secs_f32() / duration)).clamp(0.0, 1.0)
        })
        .fold(0.0, f32::max)
}

pub fn view(state: &App) -> Element<'_, Message> {
    let base = match ui::drag_ghost::view(state) {
        Some(ghost) => stack![ui::overview::view(state), ghost].into(),
        None => ui::overview::view(state),
    };

    match &state.modal {
        None => base,
        Some(modal) => stack![base, ui::modal::view(state, modal)].into(),
    }
}
