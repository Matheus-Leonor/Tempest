//! `task-core`: pure domain, persistence port and derived view data for the
//! Task Manager ADHD app. Knows nothing about Iced or any UI.

pub mod fixtures;
pub mod model;
pub mod repository;
pub mod reward;

pub use model::{Millis, Source, Task, TaskId, TaskList, TaskListId, INBOX_TITLE};
pub use repository::{AppData, MemoryRepository, RepoError, Repository};
pub use reward::{
    completed_on, density_dots, list_progress, relative_time, DotState, ListProgress,
};
