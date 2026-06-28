//! Mock data so the app is testable today without a database. Mirrors the
//! approved `stitch-export/Task Lists Overview Screen` content (human titles,
//! no project-management language).

use crate::model::{now_millis, Millis, Source, Task, TaskId, TaskList, TaskListId, INBOX_TITLE};
use crate::repository::AppData;

const MINUTE: Millis = 60 * 1000;
const HOUR: Millis = 60 * MINUTE;
const DAY: Millis = 24 * HOUR;

/// A seeded snapshot resembling the approved overview screen.
pub fn sample_data() -> AppData {
    let now = now_millis();
    let mut b = Builder::new(now);

    // The default capture target, pinned first.
    b.list(INBOX_TITLE, 5 * MINUTE)
        .pending("Reply to landlord")
        .pending("Book dentist");

    b.list("Study loop", 10 * MINUTE)
        .done("Review discrete math ch 4", 2 * HOUR)
        .done("Flashcards set A", 90 * MINUTE)
        .pending("Draft thesis outline")
        .pending("Read required papers");

    b.list("Reading queue", DAY)
        .done("Neuromancer (Gibson)", 3 * DAY)
        .done("Design of Everyday Things", 2 * DAY)
        .done("Dune Messiah", 26 * HOUR)
        .pending("Thinking, Fast and Slow");

    b.list("Supply run", HOUR)
        .done("Coffee beans", 3 * HOUR)
        .done("Oat milk", 2 * HOUR)
        .pending("Apples")
        .pending("Almonds");

    b.list("Home reset", 2 * HOUR)
        .done("Clear desk surface", 5 * HOUR)
        .pending("Run dishwasher")
        .pending("Sort mail");

    b.list("Body care", 30 * MINUTE)
        .done("Stretch 10 min", 40 * MINUTE)
        .pending("Drink water")
        .pending("Walk outside");

    b.finish()
}

/// Small helper to build lists and their tasks with timestamps relative to now.
struct Builder {
    now: Millis,
    lists: Vec<TaskList>,
    tasks: Vec<Task>,
}

impl Builder {
    fn new(now: Millis) -> Self {
        Self {
            now,
            lists: Vec::new(),
            tasks: Vec::new(),
        }
    }

    /// Start a new list `updated` millis ago; subsequent task calls attach to it.
    fn list(&mut self, title: &str, updated_ago: Millis) -> &mut Self {
        let id = TaskListId::new();
        self.lists.push(TaskList {
            id,
            title: title.to_string(),
            created_at: self.now - 7 * DAY,
            updated_at: self.now - updated_ago,
            archived_at: None,
        });
        self
    }

    fn pending(&mut self, title: &str) -> &mut Self {
        let list_id = self.current_list();
        self.tasks.push(Task {
            id: TaskId::new(),
            list_id: Some(list_id),
            title: title.to_string(),
            created_at: self.now - 3 * DAY,
            completed_at: None,
            source: Source::InApp,
            position: None,
        });
        self
    }

    fn done(&mut self, title: &str, completed_ago: Millis) -> &mut Self {
        let list_id = self.current_list();
        self.tasks.push(Task {
            id: TaskId::new(),
            list_id: Some(list_id),
            title: title.to_string(),
            created_at: self.now - 4 * DAY,
            completed_at: Some(self.now - completed_ago),
            source: Source::InApp,
            position: None,
        });
        self
    }

    fn current_list(&self) -> TaskListId {
        self.lists.last().expect("call list() first").id
    }

    fn finish(self) -> AppData {
        AppData {
            lists: self.lists,
            tasks: self.tasks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reward::list_progress;

    #[test]
    fn sample_has_lists_and_tasks() {
        let data = sample_data();
        assert!(data.lists.len() >= 5);
        assert!(data.tasks.len() >= 15);
    }

    #[test]
    fn study_loop_progress_is_two_of_four() {
        let data = sample_data();
        let study = data.lists.iter().find(|l| l.title == "Study loop").unwrap();
        let p = list_progress(&data.tasks, study.id);
        assert_eq!(p.done, 2);
        assert_eq!(p.total, 4);
    }
}
