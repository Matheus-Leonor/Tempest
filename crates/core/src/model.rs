//! Domain model. Pure data + validation, no persistence, no UI.

use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// Maximum task/list title length we accept (defensive, not a product rule).
pub const MAX_TITLE_LEN: usize = 500;

/// Title of the default capture list. Quick capture lands here so a real list
/// is never polluted (see `docs/02-scope-and-data.md`, "Default list").
pub const INBOX_TITLE: &str = "Inbox";

/// Milliseconds since the Unix epoch (UTC). We store time as a plain integer
/// so the model needs no date library; formatting is a view concern.
pub type Millis = i64;

/// Current wall-clock time in epoch millis.
pub fn now_millis() -> Millis {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_millis() as Millis
}

/// Strongly-typed id for a [`Task`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub Uuid);

/// Strongly-typed id for a [`TaskList`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskListId(pub Uuid);

impl TaskId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl TaskListId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

/// Where a task came from. Inferred by the app, never asked of the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Hotkey,
    InApp,
    QuickList,
    Radial,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Hotkey => "HOTKEY",
            Source::InApp => "IN_APP",
            Source::QuickList => "QUICK_LIST",
            Source::Radial => "RADIAL",
        }
    }
}

/// A lightweight list/note (Google-Keep-like card). Not a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskList {
    pub id: TaskListId,
    pub title: String,
    pub created_at: Millis,
    pub updated_at: Millis,
    pub archived_at: Option<Millis>,
}

/// A single captured action. The title is the only user-authored field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: TaskId,
    pub list_id: Option<TaskListId>,
    pub title: String,
    pub created_at: Millis,
    pub completed_at: Option<Millis>,
    pub source: Source,
    pub position: Option<i64>,
}

impl Task {
    pub fn is_done(&self) -> bool {
        self.completed_at.is_some()
    }
}

/// Reasons a title can be rejected. Returned by [`validate_title`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleError {
    Empty,
    TooLong,
}

/// Validate and normalize a title: trims, rejects empty and over-long.
/// Returns the cleaned title on success.
pub fn validate_title(raw: &str) -> Result<String, TitleError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(TitleError::Empty);
    }
    if trimmed.chars().count() > MAX_TITLE_LEN {
        return Err(TitleError::TooLong);
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_trimmed() {
        assert_eq!(validate_title("  buy milk  ").unwrap(), "buy milk");
    }

    #[test]
    fn empty_title_is_rejected() {
        assert_eq!(validate_title("   "), Err(TitleError::Empty));
    }

    #[test]
    fn over_long_title_is_rejected() {
        let long = "x".repeat(MAX_TITLE_LEN + 1);
        assert_eq!(validate_title(&long), Err(TitleError::TooLong));
    }

    #[test]
    fn ids_are_unique() {
        assert_ne!(TaskId::new(), TaskId::new());
    }
}
