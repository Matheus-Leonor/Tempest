# 08 - Architecture

The architecture combines two patterns:

1. MVU / The Elm Architecture for the Iced UI.
2. Lightweight Ports & Adapters between app and core.

This keeps the MVP testable today with an in-memory repository and allows SQLite later without rewriting UI components.

## Architecture diagram

```text
┌──────────────────────────────────────────────────────────────┐
│                      crates/app (binary)                     │
│                   MVU - The Elm Architecture                 │
│                                                              │
│     user                                                     │
│       │ interacts                                            │
│       ▼                                                      │
│   ┌────────┐    Message    ┌────────────┐   mutates ┌──────┐ │
│   │  view  │ ───────────►  │   update   │ ────────► │Model │ │
│   │ render │ ◄───────────  │            │ ◄──────── │state │ │
│   └────────┘  Element<Msg> └─────┬──────┘   reads   └──────┘ │
│                                  │                           │
│                 calls via trait  │  Repository = port        │
└──────────────────────────────────┼───────────────────────────┘
                                   │
              ┌────────────────────┴────────────────────┐
              ▼                                         ▼
   ┌────────────────────┐                   ┌────────────────────┐
   │ MemoryRepository   │   today           │ SqliteRepository   │ later
   │ fixtures/mock data │   adapter A       │ rusqlite/task.db   │ adapter B
   └────────────────────┘                   └─────────┬──────────┘
              ▲                                        │
              │          crates/core (lib, no Iced)    ▼
   ┌──────────┴────────────────────────────────┐  SQLite
   │ model.rs       Task, TaskList, validation │
   │ repository.rs  Repository trait/ports     │
   │ reward.rs      density/matrix view data   │
   │ fixtures.rs    mock data                  │
   └───────────────────────────────────────────┘
```

## Dependency rules

- `app` depends on `core`.
- `core` never depends on `app`.
- `core` never imports Iced.
- `view` never touches SQLite.
- repository methods are called from `update`, not from UI components.
- DB stores facts only.
- `reward.rs` derives counts, density and matrix data from facts.
- colors and style tokens live in `theme.rs`, not inside components.

## MVU pattern

### Model

The app state stores everything needed by the current UI:

```rust
struct App {
    route: Route,
    lists: Vec<TaskList>,
    tasks: Vec<Task>,
    capture_open: bool,
    quick_list_open: bool,
    capture_input: String,
    search_input: String,
}
```

### Message

Messages represent every user/system event:

```rust
enum Message {
    OpenCapture,
    CloseCapture,
    CaptureChanged(String),
    SubmitCapture,
    OpenQuickList,
    CloseQuickList,
    ToggleTaskDone(TaskId),
    OpenOverview,
    OpenReward,
    SearchChanged(String),
}
```

### Update

`update` mutates state and calls the repository port when needed.

Example flow:

```text
click status dot
  -> Message::ToggleTaskDone(task_id)
  -> update calls repository.toggle_done(task_id)
  -> update refreshes state/derived reward data
  -> view re-renders crossed title, filled dot and denser reward dots
```

### View

`view` is pure rendering from state into Iced elements.

UI components are mostly functions:

```rust
fn task_card(list: &TaskList, tasks: &[Task]) -> Element<Message>
fn quick_list_dialog(tasks: &[Task]) -> Element<Message>
fn density_dots(data: DensityData) -> Element<Message>
```

## Repository port

The app should depend on a repository trait, not a concrete database.

```rust
trait Repository {
    fn load(&self) -> Result<AppData, RepoError>;
    fn create_list(&mut self, title: &str) -> Result<TaskList, RepoError>;
    fn create_task(&mut self, list_id: Option<TaskListId>, title: &str, source: Source) -> Result<Task, RepoError>;
    fn toggle_done(&mut self, task_id: TaskId) -> Result<Task, RepoError>;
}
```

Implementations:

- `MemoryRepository`: used now, seeded by `fixtures.rs`.
- `SqliteRepository`: added later through `db.rs` and migrations.

## Repo structure

```text
task_manager/
├── Cargo.toml
├── docs/
├── stitch-export/
├── user_workflow.md
└── crates/
    ├── core/
    │   ├── Cargo.toml
    │   ├── migrations/
    │   │   └── 0001_initial.sql
    │   └── src/
    │       ├── lib.rs
    │       ├── model.rs
    │       ├── repository.rs
    │       ├── db.rs
    │       ├── reward.rs
    │       └── fixtures.rs
    └── app/
        ├── Cargo.toml
        └── src/
            ├── main.rs
            ├── app.rs
            ├── theme.rs
            └── ui/
                ├── mod.rs
                ├── shell.rs
                ├── overview.rs
                ├── task_card.rs
                ├── quick_list.rs
                ├── capture.rs
                ├── reward.rs
                └── dots.rs
```

## MVP today cut

For a testable MVP today, cut platform and persistence risk:

- no SQLite at first;
- no global hotkey at first;
- no tray at first;
- no radial menu at first;
- use `MemoryRepository`;
- use mock data;
- implement overview, capture dialog, quick list dialog and done toggle.

The goal:

> Open the app, see lists, capture a task, mark it done, and see visual evidence increase.
