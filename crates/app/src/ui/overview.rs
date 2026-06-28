//! `TaskListsOverviewScreen`: the Keep-like wall of task-list cards.

use iced::widget::{button, column, container, responsive, row, scrollable, text, Space};
use iced::{Element, Length, Size};

use crate::app::{App, Message};
use crate::theme;
use crate::ui::task_card;

pub fn view(state: &App) -> Element<'_, Message> {
    container(responsive(move |size| page(state, size)))
        .style(theme::root)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn page<'a>(state: &'a App, size: Size) -> Element<'a, Message> {
    let content = column![header(), grid(state, size.width)]
        .spacing(24)
        .padding(theme::PAGE_PAD);
    scrollable(content).height(Length::Fill).into()
}

fn header() -> Element<'static, Message> {
    let logo = text("Tempest")
        .size(theme::SIZE_LOGO)
        .color(theme::TEXT_PRIMARY);

    let capture = button(text("Criar").size(theme::SIZE_SMALL))
        .style(theme::pill)
        .padding(theme::pad(8.0, 16.0))
        .on_press(Message::OpenCapture);

    let new_list = button(text("Nova lista").size(theme::SIZE_SMALL))
        .style(theme::pill)
        .padding(theme::pad(8.0, 16.0))
        .on_press(Message::NewList);

    row![logo, Space::new().width(Length::Fill), capture, new_list]
        .spacing(20)
        .width(Length::Fill)
        .align_y(iced::Alignment::Center)
        .into()
}

fn grid<'a>(state: &'a App, window_width: f32) -> Element<'a, Message> {
    let gap = theme::CARD_GAP;
    // Usable width inside the page padding, leaving room for the scrollbar.
    let avail = (window_width - 2.0 * theme::PAGE_PAD - 16.0).max(theme::CARD_MIN_WIDTH);
    let cols = (((avail + gap) / (theme::CARD_MIN_WIDTH + gap)).floor() as usize).clamp(1, 4);
    let card_w = ((avail - (cols as f32 - 1.0) * gap) / cols as f32).min(theme::CARD_MAX_WIDTH);

    let mut columns = vec![Vec::new(); cols];
    for (index, list) in state.data.lists.iter().enumerate() {
        let column_index = index % cols;
        columns[column_index].push(list);
    }

    let mut masonry = row![].spacing(gap).width(Length::Fill);
    for lists in columns {
        let mut col = column![].spacing(gap).width(Length::Fixed(card_w));
        for list in lists {
            col = col.push(task_card::view(state, list, card_w));
        }
        masonry = masonry.push(col);
    }

    masonry.into()
}
