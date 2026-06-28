//! Small shared UI primitives used by cards and dialogs.

use iced::widget::{button, column, container, mouse_area, row, text, text_input, Space};
use iced::{Element, Length};
use task_core::{completed_on, Task, TaskId};

use crate::app::Message;
use crate::theme;

/// A task rendered as a hoverable sub-card (used inside overview list cards).
/// The status dot toggles; clicking elsewhere on the sub-card opens the editor.
pub fn task_subcard<'a>(
    task: &'a Task,
    edit_text: Option<&'a str>,
    feedback_alpha: f32,
    show_delete: bool,
) -> Element<'a, Message> {
    if let Some(edit_text) = edit_text {
        return edit_task_row(task, edit_text, feedback_alpha);
    }

    let row = button(task_content(task, feedback_alpha, show_delete))
        .style(theme::task_subcard_feedback(feedback_alpha))
        .padding(theme::pad(8.0, 8.0))
        .width(Length::Fill)
        .on_press(Message::OpenEditTask(task.id));

    mouse_area(row)
        .on_enter(Message::HoverTask(Some(task.id)))
        .on_exit(Message::HoverTask(None))
        .into()
}

/// Inline editor shown in-place when a task title is clicked. Enter saves,
/// Esc is handled globally and cancels the edit.
fn edit_task_row<'a>(
    task: &'a Task,
    edit_text: &'a str,
    feedback_alpha: f32,
) -> Element<'a, Message> {
    let field = text_input("Task title", edit_text)
        .id(crate::app::EDIT_INPUT_ID)
        .on_input(Message::EditTaskInput)
        .on_submit(Message::EditTaskSubmit)
        .size(theme::SIZE_BODY)
        .style(theme::inline_input);

    container(
        row![
            status_marker(task.is_done(), task.id, feedback_alpha),
            field
        ]
        .spacing(10)
        .width(Length::Fill)
        .align_y(iced::Alignment::Center),
    )
    .padding(theme::pad(8.0, 8.0))
    .width(Length::Fill)
    .into()
}

/// Shared content for a task: status dot + title, plus a completion-date label
/// when done. Completed titles are struck through and dimmed.
fn task_content<'a>(task: &Task, feedback_alpha: f32, show_delete: bool) -> Element<'a, Message> {
    let done = task.is_done();

    let title = if done {
        text(strike(&task.title)).color(theme::TEXT_MUTED)
    } else {
        text(task.title.clone()).color(theme::TEXT_PRIMARY)
    }
    .size(theme::SIZE_BODY);

    let main = row![
        status_marker(done, task.id, feedback_alpha),
        title,
        Space::new().width(Length::Fill),
        delete_action(task.id, show_delete),
    ]
    .spacing(10)
    .width(Length::Fill)
    .align_y(iced::Alignment::Center);

    match task.completed_at {
        Some(at) => column![main, completion_label(at)].spacing(2).into(),
        None => main.into(),
    }
}

/// "done · Jun 28", indented to sit under the title (not the dot).
fn completion_label<'a>(completed_at: i64) -> Element<'a, Message> {
    row![
        Space::new().width(Length::Fixed(theme::DOT_SIZE + 10.0)),
        text(format!("done · {}", completed_on(completed_at)))
            .size(theme::SIZE_TINY)
            .color(theme::TEXT_MUTED),
    ]
    .into()
}

/// Clickable round status control: filled disc when done, ring when pending.
pub fn status_marker<'a>(done: bool, id: TaskId, feedback_alpha: f32) -> Element<'a, Message> {
    let dot = container(Space::new())
        .width(Length::Fixed(theme::DOT_SIZE))
        .height(Length::Fixed(theme::DOT_SIZE))
        .style(theme::status_dot_feedback(done, feedback_alpha));

    mouse_area(dot).on_press(Message::ToggleTaskDone(id)).into()
}

fn delete_action<'a>(id: TaskId, visible: bool) -> Element<'a, Message> {
    if !visible {
        return Space::new()
            .width(Length::Fixed(theme::ICON_BUTTON_SIZE))
            .height(Length::Fixed(theme::ICON_BUTTON_SIZE))
            .into();
    }

    let icon = container(
        text("x")
            .size(theme::ICON_SIZE)
            .font(theme::FONT_BOLD)
            .color(theme::TEXT_SECONDARY),
    )
    .center(Length::Fill);

    button(icon)
        .style(theme::icon_button)
        .padding(0)
        .width(Length::Fixed(theme::ICON_BUTTON_SIZE))
        .height(Length::Fixed(theme::ICON_BUTTON_SIZE))
        .on_press(Message::DeleteTask(id))
        .into()
}

/// Overlay a combining strike (U+0336) on each char so the line tracks the text
/// exactly. Stand-in until a drawn line-through replaces it.
pub fn strike(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for ch in s.chars() {
        out.push(ch);
        out.push('\u{0336}');
    }
    out
}
