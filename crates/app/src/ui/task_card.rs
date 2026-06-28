//! A single Google-Keep-like task-list card.

use iced::widget::{button, column, container, mouse_area, row, text, text_input, Space};
use iced::{mouse, Element, Length};
use task_core::model::now_millis;
use task_core::reward::{density_dots, list_progress, relative_time, DotState};
use task_core::{Task, TaskList, TaskListId};

use crate::app::{App, Message};
use crate::theme;
use crate::ui::widgets;

const DENSITY_LIMIT: usize = 14;

pub fn view<'a>(state: &'a App, list: &'a TaskList, width: f32) -> Element<'a, Message> {
    let now = now_millis();
    let tasks: Vec<&Task> = state
        .data
        .tasks
        .iter()
        .filter(|t| t.list_id == Some(list.id))
        .collect();
    // Pending stay on top; completed sink below the add row.
    let (pending, completed): (Vec<&Task>, Vec<&Task>) =
        tasks.into_iter().partition(|t| !t.is_done());
    let progress = list_progress(&state.data.tasks, list.id);
    let list_hovered = state.hovered_list == Some(list.id);
    let dragging = state.dragging_list == Some(list.id);
    let has_options = list.id != state.inbox_id;

    let header = row![
        text(list.title.clone())
            .size(theme::SIZE_TITLE)
            .font(theme::FONT_MEDIUM)
            .color(theme::TEXT_PRIMARY),
        Space::new().width(Length::Fill),
        text(format!("{} / {}", progress.done, progress.total))
            .size(theme::SIZE_SMALL)
            .color(theme::TEXT_SECONDARY),
        list_options_action(list.id, has_options),
    ]
    .spacing(8)
    .width(Length::Fill)
    .align_y(iced::Alignment::Center);

    let mut body = column![].spacing(2);
    for &task in &pending {
        body = body.push(widgets::task_subcard(
            task,
            edit_text(state, task),
            crate::app::feedback_alpha(state, task.id),
            state.hovered_task == Some(task.id),
        ));
    }
    // Inline add row (Google-Tasks style) when this list is being added to;
    // otherwise the "+ New task" trigger. Sits between pending and completed.
    match &state.adding {
        Some(draft) if draft.list_id == list.id => {
            body = body.push(inline_editor(&draft.text));
        }
        _ => body = body.push(create_task_action(list.id)),
    }
    for &task in &completed {
        body = body.push(widgets::task_subcard(
            task,
            edit_text(state, task),
            crate::app::feedback_alpha(state, task.id),
            state.hovered_task == Some(task.id),
        ));
    }

    let divider = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(theme::divider);

    let footer = row![
        text(format!("updated {}", relative_time(list.updated_at, now)))
            .size(theme::SIZE_TINY)
            .color(theme::TEXT_MUTED),
        Space::new().width(Length::Fill),
        density_strip(&state.data.tasks, list, now),
    ]
    .width(Length::Fill)
    .align_y(iced::Alignment::Center);

    let content = column![header, body, divider, footer]
        .spacing(12)
        .width(Length::Fill);

    let card = container(content)
        .style(theme::card_surface(list_hovered, dragging))
        .padding(16)
        .width(Length::Fixed(width));

    mouse_area(card)
        .on_enter(Message::DragOverList(list.id))
        .on_move(move |_| Message::DragOverList(list.id))
        .on_exit(Message::HoverList(None))
        .on_press(Message::StartListDrag(list.id))
        .on_release(Message::EndListDrag)
        .interaction(if dragging {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Grab
        })
        .into()
}

fn edit_text<'a>(state: &'a App, task: &Task) -> Option<&'a str> {
    state
        .editing
        .as_ref()
        .filter(|draft| draft.task_id == task.id)
        .map(|draft| draft.text.as_str())
}

/// The "+ New task" action that opens capture pre-targeting this list.
fn create_task_action<'a>(list_id: task_core::TaskListId) -> Element<'a, Message> {
    let label = row![
        text("+")
            .size(theme::SIZE_BODY)
            .color(theme::TEXT_SECONDARY),
        text("New task")
            .size(theme::SIZE_SMALL)
            .color(theme::TEXT_SECONDARY),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    button(label)
        .style(theme::create_task_button)
        .padding(theme::pad(8.0, 8.0))
        .width(Length::Fill)
        .on_press(Message::StartInlineAdd(list_id))
        .into()
}

fn list_options_action<'a>(list_id: TaskListId, visible: bool) -> Element<'a, Message> {
    if !visible {
        return Space::new()
            .width(Length::Fixed(theme::ICON_BUTTON_SIZE))
            .height(Length::Fixed(theme::ICON_BUTTON_SIZE))
            .into();
    }

    let dots = column![menu_dot(), menu_dot(), menu_dot()]
        .spacing(3)
        .align_x(iced::Alignment::Center);

    button(container(dots).center(Length::Fill))
        .style(theme::icon_button)
        .padding(0)
        .width(Length::Fixed(theme::ICON_BUTTON_SIZE))
        .height(Length::Fixed(theme::ICON_BUTTON_SIZE))
        .on_press(Message::OpenListOptions(list_id))
        .into()
}

fn menu_dot<'a>() -> Element<'a, Message> {
    container(Space::new())
        .width(Length::Fixed(3.5))
        .height(Length::Fixed(3.5))
        .style(|_theme| iced::widget::container::Style {
            background: Some(theme::TEXT_MUTED.into()),
            border: iced::Border {
                radius: 999.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Inline editable row for a new task (replaces the "+ New task" trigger while
/// active). Focused on open; Enter creates and keeps it open, Esc cancels.
fn inline_editor<'a>(text: &'a str) -> Element<'a, Message> {
    let ring = container(Space::new())
        .width(Length::Fixed(theme::DOT_SIZE))
        .height(Length::Fixed(theme::DOT_SIZE))
        .style(theme::status_dot(false));

    let field = text_input("Title", text)
        .id(crate::app::INLINE_INPUT_ID)
        .on_input(Message::InlineAddInput)
        .on_submit(Message::InlineAddSubmit)
        .size(theme::SIZE_BODY)
        .style(theme::inline_input);

    container(
        row![ring, field]
            .spacing(10)
            .width(Length::Fill)
            .align_y(iced::Alignment::Center),
    )
    .padding(theme::pad(8.0, 8.0))
    .width(Length::Fill)
    .into()
}

/// A compact micro-dot density band that reads as accumulated texture.
fn density_strip<'a>(all_tasks: &[Task], list: &TaskList, now: i64) -> Element<'a, Message> {
    let dots = density_dots(all_tasks, list.id, now);
    let mut r = row![].spacing(3);
    for dot in dots.iter().take(DENSITY_LIMIT) {
        let color = match dot {
            DotState::FilledRecent => theme::TEXT_SECONDARY,
            DotState::FilledOld => theme::TEXT_MUTED,
            DotState::Empty => theme::GRID_DOT,
        };
        let cell = container(Space::new())
            .width(Length::Fixed(5.0))
            .height(Length::Fixed(5.0))
            .style(move |_t| iced::widget::container::Style {
                background: Some(color.into()),
                border: iced::Border {
                    radius: 1.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });
        r = r.push(cell);
    }
    r.into()
}
