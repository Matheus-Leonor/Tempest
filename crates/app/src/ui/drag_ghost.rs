//! Lightweight visual feedback while dragging a task-list card.

use iced::widget::{column, container, text};
use iced::{Element, Length, Padding};
use task_core::reward::list_progress;

use crate::app::{App, Message};
use crate::theme;

pub fn view(state: &App) -> Option<Element<'_, Message>> {
    let list_id = state.dragging_list?;
    let cursor = state.drag_cursor?;
    let list = state.data.lists.iter().find(|list| list.id == list_id)?;
    let progress = list_progress(&state.data.tasks, list.id);

    let content = column![
        text(list.title.clone())
            .size(theme::SIZE_TITLE)
            .font(theme::FONT_MEDIUM)
            .color(theme::TEXT_PRIMARY),
        text(format!("{} / {}", progress.done, progress.total))
            .size(theme::SIZE_TINY)
            .color(theme::TEXT_SECONDARY),
    ]
    .spacing(6)
    .width(Length::Fill);

    let card = container(content)
        .style(theme::drag_ghost)
        .padding(14)
        .width(Length::Fixed(220.0));

    Some(
        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: cursor.y + 14.0,
                right: 0.0,
                bottom: 0.0,
                left: cursor.x + 14.0,
            })
            .into(),
    )
}
