//! Floating dialogs (new task, new list) drawn over the overview.

use iced::widget::{button, column, container, mouse_area, pick_list, row, text, text_input};
use iced::{Element, Length, Padding, Point};
use task_core::TaskListId;

use crate::app::{App, Message, Modal};
use crate::theme;

/// A selectable list in the capture dropdown. `Display` shows the title.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ListChoice {
    id: TaskListId,
    title: String,
}

impl std::fmt::Display for ListChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.title)
    }
}

/// Render the active modal. Capture/new-list are centered dialogs; list options
/// is a small anchored popover next to the triggering card action.
pub fn view<'a>(state: &'a App, modal: &'a Modal) -> Element<'a, Message> {
    match modal {
        Modal::NewTask { input, list_id } => overlay(new_task_dialog(state, input, *list_id)),
        Modal::NewList { input } => overlay(capture_dialog("New list", "Name the list", input)),
        Modal::ListOptions { list_id, anchor } => {
            anchored_overlay(list_options_dialog(state, *list_id), *anchor)
        }
    }
}

fn overlay<'a>(dialog: Element<'a, Message>) -> Element<'a, Message> {
    // Clicks on the dialog are swallowed; clicks on the backdrop close it.
    let dimmed = container(mouse_area(dialog).on_press(Message::Noop))
        .center(Length::Fill)
        .style(theme::dimmer);

    mouse_area(dimmed).on_press(Message::CloseModal).into()
}

fn anchored_overlay<'a>(
    dialog: Element<'a, Message>,
    anchor: Option<Point>,
) -> Element<'a, Message> {
    let anchor = anchor.unwrap_or(Point::new(320.0, 120.0));
    let left = (anchor.x - 260.0).max(12.0);
    let top = (anchor.y + 10.0).max(12.0);

    let positioned = container(mouse_area(dialog).on_press(Message::Noop))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top,
            right: 0.0,
            bottom: 0.0,
            left,
        });

    mouse_area(positioned).on_press(Message::CloseModal).into()
}

fn new_task_dialog<'a>(
    state: &'a App,
    input: &'a str,
    selected: TaskListId,
) -> Element<'a, Message> {
    let field = text_input("What is the next task?", input)
        .on_input(Message::ModalInput)
        .on_submit(Message::ModalSubmit)
        .size(theme::SIZE_BODY)
        .padding(theme::pad(10.0, 14.0))
        .style(theme::search);

    let choices: Vec<ListChoice> = state
        .data
        .lists
        .iter()
        .map(|l| ListChoice {
            id: l.id,
            title: l.title.clone(),
        })
        .collect();
    let current = choices.iter().find(|c| c.id == selected).cloned();

    let picker = pick_list(choices, current, |c: ListChoice| {
        Message::SelectCaptureList(c.id)
    })
    .style(theme::dropdown)
    .menu_style(theme::dropdown_menu)
    .text_size(theme::SIZE_BODY)
    .padding(theme::pad(8.0, 12.0))
    .width(Length::Fill);

    let picker_row = row![
        text("List")
            .size(theme::SIZE_SMALL)
            .color(theme::TEXT_SECONDARY),
        picker,
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center);

    let card = column![
        text("New task")
            .size(theme::SIZE_TITLE)
            .color(theme::TEXT_PRIMARY),
        field,
        picker_row,
        text("Enter to add · Esc to close")
            .size(theme::SIZE_TINY)
            .color(theme::TEXT_MUTED),
    ]
    .spacing(16)
    .width(Length::Fill);

    container(card)
        .style(theme::dialog_card)
        .padding(24)
        .width(Length::Fixed(480.0))
        .into()
}

fn capture_dialog<'a>(
    title: &'a str,
    placeholder: &'a str,
    input: &'a str,
) -> Element<'a, Message> {
    let field = text_input(placeholder, input)
        .on_input(Message::ModalInput)
        .on_submit(Message::ModalSubmit)
        .size(theme::SIZE_BODY)
        .padding(theme::pad(10.0, 14.0))
        .style(theme::search);

    let card = column![
        text(title)
            .size(theme::SIZE_TITLE)
            .color(theme::TEXT_PRIMARY),
        field,
        text("Enter to add · Esc to close")
            .size(theme::SIZE_TINY)
            .color(theme::TEXT_MUTED),
    ]
    .spacing(16)
    .width(Length::Fill);

    container(card)
        .style(theme::dialog_card)
        .padding(24)
        .width(Length::Fixed(480.0))
        .into()
}

fn list_options_dialog<'a>(state: &'a App, list_id: TaskListId) -> Element<'a, Message> {
    let title = state
        .data
        .lists
        .iter()
        .find(|list| list.id == list_id)
        .map(|list| list.title.as_str())
        .unwrap_or("List");

    let delete = button(
        row![
            text("Delete list")
                .size(theme::SIZE_BODY)
                .color(theme::TEXT_PRIMARY),
            iced::widget::Space::new().width(Length::Fill),
            text("Ctrl+Z undo")
                .size(theme::SIZE_TINY)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(16)
        .align_y(iced::Alignment::Center),
    )
    .style(theme::option_button)
    .padding(theme::pad(10.0, 12.0))
    .width(Length::Fill)
    .on_press(Message::DeleteList(list_id));

    let card = column![
        text(title)
            .size(theme::SIZE_TITLE)
            .font(theme::FONT_MEDIUM)
            .color(theme::TEXT_PRIMARY),
        delete,
    ]
    .spacing(14)
    .width(Length::Fill);

    container(card)
        .style(theme::dialog_card)
        .padding(14)
        .width(Length::Fixed(260.0))
        .into()
}
