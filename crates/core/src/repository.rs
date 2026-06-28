//! The persistence port (`Repository`) and the in-memory adapter used for the
//! MVP. A `SqliteRepository` adapter is added later in `db.rs` without the app
//! layer changing: the app depends on this trait, not on a concrete store.

use crate::model::{
    now_millis, validate_title, Millis, Source, Task, TaskId, TaskList, TaskListId,
};

/// A snapshot of everything the UI needs, loaded at startup.
#[derive(Debug, Clone, Default)]
pub struct AppData {
    pub lists: Vec<TaskList>,
    pub tasks: Vec<Task>,
}

/// Errors a repository can return.
#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    #[error("title cannot be empty")]
    EmptyTitle,
    #[error("title is too long")]
    TitleTooLong,
    #[error("task not found")]
    TaskNotFound,
    #[error("task list not found")]
    ListNotFound,
    #[error("storage error: {0}")]
    Storage(String),
}

impl From<crate::model::TitleError> for RepoError {
    fn from(e: crate::model::TitleError) -> Self {
        match e {
            crate::model::TitleError::Empty => RepoError::EmptyTitle,
            crate::model::TitleError::TooLong => RepoError::TitleTooLong,
        }
    }
}

/// The persistence port. The source of truth for facts (`TaskList`, `Task`).
/// Derived/visual data is computed elsewhere (see `reward.rs`).
pub trait Repository {
    /// Load the full snapshot (used once at startup).
    fn load(&self) -> Result<AppData, RepoError>;

    /// Create a new list and return it.
    fn create_list(&mut self, title: &str) -> Result<TaskList, RepoError>;

    /// Delete a list and all tasks that belong to it.
    fn delete_list(&mut self, list_id: TaskListId) -> Result<(TaskList, Vec<Task>), RepoError>;

    /// Restore a list and a set of tasks from a previously deleted snapshot.
    fn restore_list(&mut self, list: TaskList, tasks: Vec<Task>) -> Result<TaskList, RepoError>;

    /// Reorder lists by id. Unknown ids are ignored; missing lists are appended.
    fn reorder_lists(&mut self, ordered_ids: &[TaskListId]) -> Result<(), RepoError>;

    /// Create a task in the given list (or the inbox when `None`) and return it.
    fn create_task(
        &mut self,
        list_id: Option<TaskListId>,
        title: &str,
        source: Source,
    ) -> Result<Task, RepoError>;

    /// Delete a task and return the removed snapshot.
    fn delete_task(&mut self, task_id: TaskId) -> Result<Task, RepoError>;

    /// Restore a task from a previously deleted snapshot.
    fn restore_task(&mut self, task: Task) -> Result<Task, RepoError>;

    /// Flip a task between pending and done, returning the updated task.
    fn toggle_done(&mut self, task_id: TaskId) -> Result<Task, RepoError>;

    /// Restore a specific completion state, returning the updated task.
    fn set_completed_at(
        &mut self,
        task_id: TaskId,
        completed_at: Option<Millis>,
    ) -> Result<Task, RepoError>;

    /// Change a task's title, returning the updated task.
    fn rename_task(&mut self, task_id: TaskId, title: &str) -> Result<Task, RepoError>;
}

/// In-memory adapter. Source of truth while the app runs; nothing persists
/// across restarts. Used today; swapped for `SqliteRepository` later.
#[derive(Debug, Default)]
pub struct MemoryRepository {
    lists: Vec<TaskList>,
    tasks: Vec<Task>,
}

impl MemoryRepository {
    /// Empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Store pre-populated with the given snapshot (see `fixtures.rs`).
    pub fn seeded(data: AppData) -> Self {
        Self {
            lists: data.lists,
            tasks: data.tasks,
        }
    }

    fn touch_list(&mut self, list_id: TaskListId, when: i64) {
        if let Some(list) = self.lists.iter_mut().find(|l| l.id == list_id) {
            list.updated_at = when;
        }
    }
}

impl Repository for MemoryRepository {
    fn load(&self) -> Result<AppData, RepoError> {
        Ok(AppData {
            lists: self.lists.clone(),
            tasks: self.tasks.clone(),
        })
    }

    fn create_list(&mut self, title: &str) -> Result<TaskList, RepoError> {
        let title = validate_title(title)?;
        let now = now_millis();
        let list = TaskList {
            id: TaskListId::new(),
            title,
            created_at: now,
            updated_at: now,
            archived_at: None,
        };
        self.lists.push(list.clone());
        Ok(list)
    }

    fn delete_list(&mut self, list_id: TaskListId) -> Result<(TaskList, Vec<Task>), RepoError> {
        let position = self
            .lists
            .iter()
            .position(|list| list.id == list_id)
            .ok_or(RepoError::ListNotFound)?;
        let list = self.lists.remove(position);
        let mut kept = Vec::with_capacity(self.tasks.len());
        let mut deleted = Vec::new();

        for task in self.tasks.drain(..) {
            if task.list_id == Some(list_id) {
                deleted.push(task);
            } else {
                kept.push(task);
            }
        }

        self.tasks = kept;
        Ok((list, deleted))
    }

    fn restore_list(&mut self, list: TaskList, tasks: Vec<Task>) -> Result<TaskList, RepoError> {
        self.lists.retain(|existing| existing.id != list.id);
        self.lists.push(list.clone());

        for task in tasks {
            self.tasks.retain(|existing| existing.id != task.id);
            self.tasks.push(task);
        }

        Ok(list)
    }

    fn reorder_lists(&mut self, ordered_ids: &[TaskListId]) -> Result<(), RepoError> {
        let mut reordered = Vec::with_capacity(self.lists.len());

        for id in ordered_ids {
            if let Some(index) = self.lists.iter().position(|list| list.id == *id) {
                reordered.push(self.lists.remove(index));
            }
        }

        reordered.append(&mut self.lists);
        self.lists = reordered;
        Ok(())
    }

    fn create_task(
        &mut self,
        list_id: Option<TaskListId>,
        title: &str,
        source: Source,
    ) -> Result<Task, RepoError> {
        let title = validate_title(title)?;
        let now = now_millis();
        let task = Task {
            id: TaskId::new(),
            list_id,
            title,
            created_at: now,
            completed_at: None,
            source,
            position: None,
        };
        self.tasks.push(task.clone());
        if let Some(id) = list_id {
            self.touch_list(id, now);
        }
        Ok(task)
    }

    fn delete_task(&mut self, task_id: TaskId) -> Result<Task, RepoError> {
        let position = self
            .tasks
            .iter()
            .position(|task| task.id == task_id)
            .ok_or(RepoError::TaskNotFound)?;
        let task = self.tasks.remove(position);
        if let Some(id) = task.list_id {
            self.touch_list(id, now_millis());
        }
        Ok(task)
    }

    fn restore_task(&mut self, task: Task) -> Result<Task, RepoError> {
        self.tasks.retain(|existing| existing.id != task.id);
        self.tasks.push(task.clone());
        if let Some(id) = task.list_id {
            self.touch_list(id, now_millis());
        }
        Ok(task)
    }

    fn toggle_done(&mut self, task_id: TaskId) -> Result<Task, RepoError> {
        let now = now_millis();
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == task_id)
            .ok_or(RepoError::TaskNotFound)?;
        task.completed_at = match task.completed_at {
            Some(_) => None,
            None => Some(now),
        };
        let updated = task.clone();
        if let Some(id) = updated.list_id {
            self.touch_list(id, now);
        }
        Ok(updated)
    }

    fn set_completed_at(
        &mut self,
        task_id: TaskId,
        completed_at: Option<Millis>,
    ) -> Result<Task, RepoError> {
        let now = now_millis();
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == task_id)
            .ok_or(RepoError::TaskNotFound)?;
        task.completed_at = completed_at;
        let updated = task.clone();
        if let Some(id) = updated.list_id {
            self.touch_list(id, now);
        }
        Ok(updated)
    }

    fn rename_task(&mut self, task_id: TaskId, title: &str) -> Result<Task, RepoError> {
        let title = validate_title(title)?;
        let now = now_millis();
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == task_id)
            .ok_or(RepoError::TaskNotFound)?;
        task.title = title;
        let updated = task.clone();
        if let Some(id) = updated.list_id {
            self.touch_list(id, now);
        }
        Ok(updated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_toggle_roundtrip() {
        let mut repo = MemoryRepository::new();
        let list = repo.create_list("Study loop").unwrap();
        let task = repo
            .create_task(Some(list.id), "Read papers", Source::InApp)
            .unwrap();

        assert!(!task.is_done());

        let done = repo.toggle_done(task.id).unwrap();
        assert!(done.is_done());

        let pending_again = repo.toggle_done(task.id).unwrap();
        assert!(!pending_again.is_done());
    }

    #[test]
    fn empty_task_title_is_rejected() {
        let mut repo = MemoryRepository::new();
        let err = repo.create_task(None, "   ", Source::Hotkey).unwrap_err();
        assert!(matches!(err, RepoError::EmptyTitle));
    }

    #[test]
    fn toggling_missing_task_errors() {
        let mut repo = MemoryRepository::new();
        let err = repo.toggle_done(TaskId::new()).unwrap_err();
        assert!(matches!(err, RepoError::TaskNotFound));
    }

    #[test]
    fn rename_changes_title() {
        let mut repo = MemoryRepository::new();
        let task = repo.create_task(None, "old", Source::InApp).unwrap();
        let renamed = repo.rename_task(task.id, "  new title ").unwrap();
        assert_eq!(renamed.title, "new title");
    }

    #[test]
    fn rename_rejects_empty() {
        let mut repo = MemoryRepository::new();
        let task = repo.create_task(None, "old", Source::InApp).unwrap();
        assert!(repo.rename_task(task.id, "   ").is_err());
    }

    #[test]
    fn delete_and_restore_task_roundtrip() {
        let mut repo = MemoryRepository::new();
        let task = repo.create_task(None, "old", Source::InApp).unwrap();
        let deleted = repo.delete_task(task.id).unwrap();
        assert_eq!(deleted.id, task.id);
        assert!(matches!(
            repo.delete_task(task.id),
            Err(RepoError::TaskNotFound)
        ));

        let restored = repo.restore_task(deleted).unwrap();
        assert_eq!(restored.id, task.id);
        assert_eq!(repo.load().unwrap().tasks.len(), 1);
    }

    #[test]
    fn delete_list_removes_its_tasks_only() {
        let mut repo = MemoryRepository::new();
        let a = repo.create_list("A").unwrap();
        let b = repo.create_list("B").unwrap();
        repo.create_task(Some(a.id), "a1", Source::InApp).unwrap();
        repo.create_task(Some(a.id), "a2", Source::InApp).unwrap();
        repo.create_task(Some(b.id), "b1", Source::InApp).unwrap();

        let (deleted, tasks) = repo.delete_list(a.id).unwrap();
        assert_eq!(deleted.id, a.id);
        assert_eq!(tasks.len(), 2);

        let data = repo.load().unwrap();
        assert_eq!(data.lists.len(), 1);
        assert_eq!(data.tasks.len(), 1);
        assert_eq!(data.tasks[0].list_id, Some(b.id));
    }

    #[test]
    fn restore_list_roundtrip() {
        let mut repo = MemoryRepository::new();
        let list = repo.create_list("A").unwrap();
        repo.create_task(Some(list.id), "a1", Source::InApp)
            .unwrap();
        let (deleted, tasks) = repo.delete_list(list.id).unwrap();

        let restored = repo.restore_list(deleted, tasks).unwrap();
        let data = repo.load().unwrap();
        assert_eq!(restored.id, list.id);
        assert_eq!(data.lists.len(), 1);
        assert_eq!(data.tasks.len(), 1);
        assert_eq!(data.tasks[0].list_id, Some(list.id));
    }

    #[test]
    fn reorder_lists_uses_requested_order() {
        let mut repo = MemoryRepository::new();
        let a = repo.create_list("A").unwrap();
        let b = repo.create_list("B").unwrap();
        let c = repo.create_list("C").unwrap();

        repo.reorder_lists(&[c.id, a.id]).unwrap();
        let data = repo.load().unwrap();
        let ids: Vec<TaskListId> = data.lists.iter().map(|list| list.id).collect();

        assert_eq!(ids, vec![c.id, a.id, b.id]);
    }

    #[test]
    fn set_completed_at_restores_exact_state() {
        let mut repo = MemoryRepository::new();
        let task = repo.create_task(None, "old", Source::InApp).unwrap();
        let restored = repo.set_completed_at(task.id, Some(42)).unwrap();
        assert_eq!(restored.completed_at, Some(42));

        let pending = repo.set_completed_at(task.id, None).unwrap();
        assert_eq!(pending.completed_at, None);
    }

    #[test]
    fn load_returns_seeded_data() {
        let mut repo = MemoryRepository::new();
        repo.create_list("A").unwrap();
        let data = repo.load().unwrap();
        assert_eq!(data.lists.len(), 1);
    }
}
