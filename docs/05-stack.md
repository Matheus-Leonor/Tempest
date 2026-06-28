# 05 - Stack

Status: decided.

## Stack

| Layer | Technology | Why |
| --- | --- | --- |
| Language | Rust | Native, no VM, no GC, low memory, fast startup |
| UI | Iced `0.14.0` | GPU rendering via `wgpu`, custom visual, Elm architecture, MIT license |
| Persistence | SQLite via `rusqlite` `0.40.1` | Local-first, simple, one file, synchronous is enough |
| IDs | `uuid` | Internal UUIDs |
| Time | `time` or `chrono` | UTC timestamps and local display |
| Serialization | `serde`, `serde_json` | Export/import and future agent protocol |
| In-app shortcuts | Iced keyboard events | First implementation path; works in the app window without platform risk |
| Global hotkey | XDG GlobalShortcuts portal on GNOME Wayland; `global-hotkey` `0.8.0` only where supported | Fedora/GNOME Wayland cannot rely on X11-only global hotkeys |
| Tray | `tray-icon` | Lightweight system tray integration |
| Logging | `tracing`, `tracing-subscriber` | Structured logs |

Versions above were verified on 2026-06-28. Re-check before implementation if setup happens later.

## Why Iced

Iced fits the project because:

- it is native Rust, not Electron/webview;
- it draws UI through the GPU using `wgpu`;
- it allows a fully custom monochrome visual system;
- it avoids JVM/GC/runtime overhead;
- it is permissively licensed under MIT;
- its Elm-style architecture maps well to stateful task flows;
- it is documented enough for AI-assisted development.

## Trade-offs

- More custom UI work than a mature widget toolkit.
- Fewer ready-made components.
- Hotkey and tray require integration glue.
- Global hotkeys are platform-specific. Fedora/GNOME Wayland needs the XDG portal path, not the X11-only Linux path.
- Mobile is not part of this stack decision.

These trade-offs are acceptable because the product depends on a custom visual system and desktop-first interaction.

## Architecture

Use a Cargo workspace with a UI crate and a core crate.

```text
task-manager-adhd/
├── Cargo.toml
├── crates/
│   ├── app/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── app.rs
│   │       ├── theme.rs
│   │       ├── hotkey.rs
│   │       ├── tray.rs
│   │       └── ui/
│   │           ├── overview.rs
│   │           ├── quick_list.rs
│   │           ├── capture.rs
│   │           ├── reward.rs
│   │           ├── task_card.rs
│   │           └── dots.rs
│   └── core/
│       ├── Cargo.toml
│       ├── migrations/
│       │   └── 0001_initial.sql
│       └── src/
│           ├── lib.rs
│           ├── model.rs
│           ├── db.rs
│           ├── repository.rs
│           └── reward.rs
└── docs/
```

## Iced mental model

```rust
struct App {
    lists: Vec<TaskList>,
    tasks: Vec<Task>,
    quick_list_open: bool,
    capture_open: bool,
    input: String,
}

enum Message {
    OpenCapture,
    CloseCapture,
    InputChanged(String),
    SubmitTask,
    ToggleDone(TaskId),
    OpenQuickList,
    CloseQuickList,
    OpenOverview,
    OpenReward,
    Loaded(AppData),
}
```

State changes happen in `update`. UI is generated in `view`. External events such as hotkeys enter through subscriptions or channels.

## Shortcut strategy

The first implementation uses in-app shortcuts only:

- `Ctrl+K` focuses/open capture while the app is focused.
- `Esc` closes dialogs.
- `Enter` submits capture.

Global capture is a later phase.

On Fedora Silverblue/GNOME Wayland, apps cannot assume they can capture global keyboard shortcuts directly. The correct target is the XDG Desktop Portal `org.freedesktop.portal.GlobalShortcuts`, which creates a session, asks the user/system to bind shortcuts, and emits activation signals.

`global-hotkey` remains useful for Windows, macOS and Linux X11. Its docs list Linux support as X11 only, so it is not the primary path for the user's GNOME Wayland setup.

## SQLite location

Use platform config directories:

- Linux: `~/.config/task-manager-adhd/task.db`
- macOS: `~/Library/Application Support/task-manager-adhd/task.db`
- Windows: `%APPDATA%\task-manager-adhd\task.db`

## Distribution

Early development:

- `cargo run`
- `cargo build --release`

Later:

- Linux: AppImage and `.deb`
- Windows: NSIS/MSI
- macOS: DMG

## Mobile

Mobile is out of scope for this stack.

The current goal is a strong desktop app. If mobile becomes real later, evaluate it as a separate product decision.
