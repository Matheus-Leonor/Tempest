//! Entry point. Wires the Iced 0.14 application to the Elm loop in `app`.

mod app;
mod theme;
mod ui;

pub fn main() -> iced::Result {
    iced::application(app::boot, app::update, app::view)
        .title("Tempest")
        .theme(theme_of)
        .subscription(subscription)
        .run()
}

fn theme_of(_state: &app::App) -> iced::Theme {
    theme::theme()
}

/// Keyboard shortcuts and transient UI feedback ticks.
fn subscription(state: &app::App) -> iced::Subscription<app::Message> {
    use iced::{event, time, Subscription};
    use std::time::Duration;

    let keys = event::listen_with(shortcut);
    let feedback_ticks = if app::has_active_feedback(state) {
        time::every(Duration::from_millis(16)).map(app::Message::Tick)
    } else {
        Subscription::none()
    };

    Subscription::batch([keys, feedback_ticks])
}

fn shortcut(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<app::Message> {
    use iced::keyboard::{key::Named, Event, Key};
    use iced::mouse;

    match event {
        iced::Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Some(app::Message::CursorMoved(position))
        }
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            Some(app::Message::EndListDrag)
        }
        iced::Event::Keyboard(Event::KeyPressed {
            key: Key::Named(Named::Escape),
            repeat: false,
            ..
        }) => Some(app::Message::Escape),
        iced::Event::Keyboard(Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat: false,
            ..
        }) if modifiers.command()
            && (key.to_latin(physical_key) == Some('z') || key == Key::Named(Named::Undo)) =>
        {
            Some(app::Message::Undo)
        }
        _ => None,
    }
}
