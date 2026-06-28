//! Derived, non-persisted view data: counts, density dots, relative time.
//! Computed from facts (`Task`/`TaskList`); never stored. The UI renders these
//! but does not compute them.

use crate::model::{Millis, Task, TaskListId};

/// Done / total counts for a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListProgress {
    pub done: usize,
    pub total: usize,
}

impl ListProgress {
    pub fn pending(self) -> usize {
        self.total - self.done
    }
}

/// Visual state of a single reward dot. Communicated by fill/brightness only,
/// never by color (see `docs/03-visual-system.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DotState {
    /// Open / pending: an empty ring.
    Empty,
    /// Recent completion: a bright filled dot.
    FilledRecent,
    /// Older completion: a dim filled dot.
    FilledOld,
}

/// Count done/total for the tasks belonging to `list_id`.
pub fn list_progress(tasks: &[Task], list_id: TaskListId) -> ListProgress {
    let mut done = 0;
    let mut total = 0;
    for task in tasks.iter().filter(|t| t.list_id == Some(list_id)) {
        total += 1;
        if task.is_done() {
            done += 1;
        }
    }
    ListProgress { done, total }
}

/// Threshold (in millis) under which a completion counts as "recent". 24h.
pub const RECENT_WINDOW_MS: Millis = 24 * 60 * 60 * 1000;

/// Build a density field for a list: one dot per task, completed tasks first,
/// brighter when recently completed. The order makes accumulation read as a
/// filling field rather than a scattered grid.
pub fn density_dots(tasks: &[Task], list_id: TaskListId, now: Millis) -> Vec<DotState> {
    let mut dots: Vec<DotState> = tasks
        .iter()
        .filter(|t| t.list_id == Some(list_id))
        .map(|t| match t.completed_at {
            Some(at) if now - at <= RECENT_WINDOW_MS => DotState::FilledRecent,
            Some(_) => DotState::FilledOld,
            None => DotState::Empty,
        })
        .collect();
    // Filled dots lead, so the field reads as a growing mass.
    dots.sort_by_key(|d| match d {
        DotState::FilledRecent => 0,
        DotState::FilledOld => 1,
        DotState::Empty => 2,
    });
    dots
}

/// Absolute calendar date for a completion, e.g. "Jun 28" (local time).
pub fn completed_on(millis: Millis) -> String {
    use chrono::{Local, TimeZone};
    match Local.timestamp_millis_opt(millis).single() {
        Some(dt) => dt.format("%b %-d").to_string(),
        None => String::new(),
    }
}

/// Human "updated 10m ago" style label from a past timestamp.
pub fn relative_time(from: Millis, now: Millis) -> String {
    let secs = ((now - from).max(0)) / 1000;
    if secs < 60 {
        return "just now".to_string();
    }
    let mins = secs / 60;
    if mins < 60 {
        return format!("{mins}m ago");
    }
    let hours = mins / 60;
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = hours / 24;
    format!("{days}d ago")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{now_millis, Source, Task, TaskId, TaskListId};

    fn task(list: TaskListId, done: Option<Millis>) -> Task {
        Task {
            id: TaskId::new(),
            list_id: Some(list),
            title: "t".into(),
            created_at: 0,
            completed_at: done,
            source: Source::InApp,
            position: None,
        }
    }

    #[test]
    fn progress_counts_only_matching_list() {
        let a = TaskListId::new();
        let b = TaskListId::new();
        let tasks = vec![task(a, Some(1)), task(a, None), task(b, Some(1))];
        assert_eq!(list_progress(&tasks, a), ListProgress { done: 1, total: 2 });
    }

    #[test]
    fn density_puts_filled_dots_first() {
        let now = now_millis();
        let a = TaskListId::new();
        let tasks = vec![task(a, None), task(a, Some(now)), task(a, None)];
        let dots = density_dots(&tasks, a, now);
        assert_eq!(dots[0], DotState::FilledRecent);
        assert_eq!(dots[2], DotState::Empty);
    }

    #[test]
    fn relative_time_buckets() {
        assert_eq!(relative_time(0, 30 * 1000), "just now");
        assert_eq!(relative_time(0, 10 * 60 * 1000), "10m ago");
        assert_eq!(relative_time(0, 3 * 60 * 60 * 1000), "3h ago");
        assert_eq!(relative_time(0, 2 * 24 * 60 * 60 * 1000), "2d ago");
    }
}
