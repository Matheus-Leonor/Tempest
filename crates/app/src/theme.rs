//! Monochrome design tokens and reusable styles. All colors live here; no
//! component hardcodes a color. Tokens come from `docs/03-visual-system.md`.

use iced::widget::overlay::menu;
use iced::widget::{button, container, pick_list, text_input};
use iced::{font, Background, Border, Color, Font, Padding, Theme};

/// Build a `Color` from 8-bit channels at compile time.
const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

fn mix(a: Color, b: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * amount,
        g: a.g + (b.g - a.g) * amount,
        b: a.b + (b.b - a.b) * amount,
        a: a.a + (b.a - a.a) * amount,
    }
}

pub const BG_ABSOLUTE: Color = rgb(0x05, 0x05, 0x05);
pub const SURFACE_CARD: Color = rgb(0x11, 0x11, 0x11);
pub const SURFACE_HIGH: Color = rgb(0x1F, 0x1F, 0x1F);
pub const TEXT_PRIMARY: Color = rgb(0xF4, 0xF4, 0xF0);
pub const TEXT_SECONDARY: Color = rgb(0xA5, 0xA5, 0xA0);
pub const TEXT_MUTED: Color = rgb(0x5F, 0x5F, 0x5A);
pub const BORDER_SUBTLE: Color = rgb(0x33, 0x33, 0x33);
pub const BORDER_DIALOG: Color = rgb(0x4A, 0x4A, 0x4A);
pub const BORDER_STRONG: Color = rgb(0x8E, 0x91, 0x92);
pub const GRID_DOT: Color = rgb(0x30, 0x30, 0x30);

// Font sizes (compact — matches the Stitch reference density).
pub const SIZE_LOGO: f32 = 17.0;
pub const SIZE_TITLE: f32 = 16.0;
pub const SIZE_BODY: f32 = 13.0;
pub const SIZE_SMALL: f32 = 12.0;
pub const SIZE_TINY: f32 = 10.0;
pub const FONT_MEDIUM: Font = Font {
    weight: font::Weight::Medium,
    ..Font::DEFAULT
};
pub const FONT_BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

// Layout.
pub const PAGE_PAD: f32 = 28.0;
pub const CARD_GAP: f32 = 24.0;
pub const CARD_MIN_WIDTH: f32 = 300.0;
pub const CARD_MAX_WIDTH: f32 = 360.0;
pub const CARD_RADIUS: f32 = 14.0;
pub const DIALOG_RADIUS: f32 = 20.0;
pub const DOT_SIZE: f32 = 14.0;
pub const ICON_BUTTON_SIZE: f32 = 26.0;
pub const ICON_SIZE: f32 = 18.0;

/// The app's custom monochrome theme.
pub fn theme() -> Theme {
    Theme::custom(
        "Monochrome Instrument".to_string(),
        iced::theme::Palette {
            background: BG_ABSOLUTE,
            text: TEXT_PRIMARY,
            primary: TEXT_PRIMARY,
            success: TEXT_PRIMARY,
            warning: TEXT_PRIMARY,
            danger: TEXT_PRIMARY,
        },
    )
}

/// Full-window background.
pub fn root(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_ABSOLUTE.into()),
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

/// A thin horizontal divider rendered as a 1px container fill.
pub fn divider(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BORDER_SUBTLE.into()),
        ..Default::default()
    }
}

/// Overview list card surface. Hover/drag state is owned by the App because
/// cards also participate in drag reorder.
pub fn card_surface(hovered: bool, dragging: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(if dragging { SURFACE_HIGH } else { SURFACE_CARD }.into()),
        text_color: Some(TEXT_PRIMARY),
        border: Border {
            color: if dragging {
                BORDER_STRONG
            } else if hovered {
                BORDER_DIALOG
            } else {
                Color::TRANSPARENT
            },
            width: if dragging { 1.5 } else { 1.0 },
            radius: CARD_RADIUS.into(),
        },
        ..Default::default()
    }
}

/// Floating card that follows the cursor during drag.
pub fn drag_ghost(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(SURFACE_HIGH.into()),
        text_color: Some(TEXT_PRIMARY),
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: CARD_RADIUS.into(),
        },
        ..Default::default()
    }
}

/// Task row with a short pulse after state changes. The pulse only changes
/// color, not size, so the card layout remains stable while it animates.
pub fn task_subcard_feedback(
    feedback_alpha: f32,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let flash = feedback_alpha.clamp(0.0, 1.0);
        let flash_fill = mix(SURFACE_HIGH, TEXT_PRIMARY, 0.10 * flash);
        button::Style {
            background: if flash > 0.0 {
                Some(Background::Color(flash_fill))
            } else {
                hovered.then_some(Background::Color(SURFACE_HIGH))
            },
            text_color: TEXT_PRIMARY,
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            shadow: Default::default(),
            snap: true,
        }
    }
}

/// The "+ New task" action inside a list card.
pub fn create_task_button(_theme: &Theme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hovered.then_some(Background::Color(SURFACE_HIGH)),
        text_color: if hovered {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        },
        border: Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: true,
    }
}

/// Small icon-only action used for destructive affordances that appear on hover.
pub fn icon_button(_theme: &Theme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hovered.then_some(Background::Color(SURFACE_HIGH)),
        text_color: if hovered { TEXT_PRIMARY } else { TEXT_MUTED },
        border: Border {
            radius: 999.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: true,
    }
}

/// Full-width option row inside small dialogs.
pub fn option_button(_theme: &Theme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hovered.then_some(Background::Color(SURFACE_HIGH)),
        text_color: if hovered {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        },
        border: Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: true,
    }
}

/// Outlined pill button (Quick capture / New list).
pub fn pill(_theme: &Theme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: if hovered {
            Some(Background::Color(SURFACE_HIGH))
        } else {
            None
        },
        text_color: TEXT_PRIMARY,
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: 999.0.into(),
        },
        shadow: Default::default(),
        snap: true,
    }
}

/// Search field style.
pub fn search(_theme: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(SURFACE_CARD),
        border: Border {
            color: BORDER_SUBTLE,
            width: 1.0,
            radius: 999.0.into(),
        },
        icon: TEXT_MUTED,
        placeholder: TEXT_MUTED,
        value: TEXT_PRIMARY,
        selection: SURFACE_HIGH,
    }
}

/// Semi-transparent backdrop behind a modal dialog.
pub fn dimmer(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.72,
        })),
        ..Default::default()
    }
}

/// Floating dialog surface: stronger border + larger radius than a card.
pub fn dialog_card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(SURFACE_CARD.into()),
        text_color: Some(TEXT_PRIMARY),
        border: Border {
            color: BORDER_DIALOG,
            width: 1.0,
            radius: DIALOG_RADIUS.into(),
        },
        ..Default::default()
    }
}

/// Round status control for dialogs/stream/reward (NOT the overview cards).
/// `done` is a filled white disc; pending is an empty ring.
pub fn status_dot(done: bool) -> impl Fn(&Theme) -> container::Style {
    status_dot_feedback(done, 0.0)
}

/// Round status control with transient feedback for toggles/saves.
pub fn status_dot_feedback(done: bool, feedback_alpha: f32) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: if done {
            Some(TEXT_PRIMARY.into())
        } else if feedback_alpha > 0.0 {
            Some(
                Color {
                    a: 0.16 * feedback_alpha.clamp(0.0, 1.0),
                    ..TEXT_PRIMARY
                }
                .into(),
            )
        } else {
            None
        },
        border: Border {
            color: if done {
                TEXT_PRIMARY
            } else {
                mix(BORDER_STRONG, TEXT_PRIMARY, feedback_alpha)
            },
            width: 1.0 + feedback_alpha.clamp(0.0, 1.0),
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

/// Vertical/horizontal padding helper (struct literal avoids `Into` ambiguity).
pub fn pad(v: f32, h: f32) -> Padding {
    Padding {
        top: v,
        right: h,
        bottom: v,
        left: h,
    }
}

/// The closed list picker control.
pub fn dropdown(_theme: &Theme, _status: pick_list::Status) -> pick_list::Style {
    pick_list::Style {
        text_color: TEXT_PRIMARY,
        placeholder_color: TEXT_MUTED,
        handle_color: TEXT_SECONDARY,
        background: Background::Color(SURFACE_HIGH),
        border: Border {
            color: BORDER_SUBTLE,
            width: 1.0,
            radius: 10.0.into(),
        },
    }
}

/// The open dropdown menu of the list picker.
pub fn dropdown_menu(_theme: &Theme) -> menu::Style {
    menu::Style {
        background: Background::Color(SURFACE_CARD),
        border: Border {
            color: BORDER_DIALOG,
            width: 1.0,
            radius: 10.0.into(),
        },
        text_color: TEXT_PRIMARY,
        selected_text_color: TEXT_PRIMARY,
        selected_background: Background::Color(SURFACE_HIGH),
        shadow: Default::default(),
    }
}

/// Borderless transparent input used for inline task editing inside a card.
pub fn inline_input(_theme: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: TEXT_MUTED,
        placeholder: TEXT_MUTED,
        value: TEXT_PRIMARY,
        selection: SURFACE_HIGH,
    }
}
