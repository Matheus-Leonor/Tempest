# 07 - Implementation Plan

This plan exists to avoid drifting from the docs or relying on stale Iced API memory.

## Decision

Use one primary coding agent for the Iced codebase.

Do not split implementation between multiple agents working in parallel. Iced follows a centralized Elm-style architecture: one app state, one message flow, one update pipeline. Parallel agents touching UI state, messages and components will create inconsistency faster than they create progress.

Use multimodal agents as reviewers, not primary implementers:

- run the app;
- capture screenshots;
- compare with `stitch-export`;
- ask for visual critique;
- feed the critique back into the primary coding agent.

## Current technical guardrail

Iced changes API shape across versions. Do not trust model memory for API signatures.

Rules:

1. Pin one Iced version in `Cargo.toml`.
2. Before writing UI code, read examples/docs for that exact version.
3. Run `cargo check` after every small step.
4. Fix compiler errors immediately instead of accumulating them.
5. Treat `cargo check` as the source of truth.

As of this planning pass, docs.rs shows:

- `iced` latest as `0.14.0`;
- `rusqlite` latest as `0.40.1`;
- `global-hotkey` latest as `0.8.0`.

Confirm again during setup if implementation happens later.

## Agent strategy

### Primary coding agent

Responsible for:

- Cargo workspace;
- Iced architecture;
- app state and messages;
- UI components;
- SQLite integration;
- hotkey/tray integration later.

### Multimodal reviewer

Responsible for:

- comparing screenshots to Stitch references;
- identifying visual drift;
- checking spacing, density, contrast and component shape;
- suggesting adjustments without editing the codebase directly.

### User role

The user remains the final visual judge.

## Code patterns

### Workspace

```text
crates/
  core/
    model.rs
    repository.rs
    db.rs
    reward.rs
    fixtures.rs

  app/
    app.rs
    theme.rs
    ui/
      shell.rs
      overview.rs
      task_card.rs
      quick_list.rs
      capture.rs
      reward.rs
      dots.rs
      widgets.rs
```

### `core`

Rules:

- no Iced dependency;
- pure domain structs and logic;
- testable with SQLite `:memory:`;
- timestamps as epoch millis;
- internal UUIDs never shown in UI;
- errors with `thiserror`.

### `app`

Rules:

- Iced only here;
- one top-level `App` state;
- one top-level `Message`;
- `update` mutates state and returns Iced tasks;
- `view` renders from state;
- UI components are mostly free functions returning `Element<Message>`;
- no direct SQL in view code.

### Styling

Rules:

- no hex literals inside components;
- all colors live in `theme.rs`;
- strict monochrome unless docs change;
- dot, matrix and density primitives centralized in `ui/dots.rs`;
- cards/dialogs share a small style vocabulary.

### Visual primitives

Build these early:

- `AppShell`;
- `Card`;
- `PillButton`;
- `SearchInput`;
- `TaskStatus`;
- `TaskPreviewRow`;
- `DensityDots`;
- `DotMatrix`;
- `ProgressRows`;

`DotMatrix` is the most important custom visual primitive. Start simple with rows/columns if possible; move to `canvas` when layout precision or performance requires it.

## Hotkey and daemon decision

Global capture is central to the product, but it should not block the visual MVP.

The user's target environment is Fedora Silverblue + GNOME, which is Wayland by default. That matters:

- Wayland intentionally blocks arbitrary global keyboard capture.
- `global-hotkey` documents Linux support as X11 only.
- GNOME Wayland should be treated as an XDG Desktop Portal `GlobalShortcuts` integration, not a simple crate integration.

Use option A:

> Start single-window first, then refactor into daemon/tray/overlay if needed.

Reason:

- proves visual product faster;
- avoids mixing Iced API learning with platform hotkey/tray issues;
- makes the future overlay refactor explicit instead of accidental.

Known risk:

- `global-hotkey` supports Linux X11 only.
- Fedora/GNOME Wayland requires XDG Desktop Portal support and may show a system permission/configuration dialog.

Mitigation:

- implement in-app shortcuts first;
- add global hotkey after core UI and persistence are working;
- implement global hotkey as platform-specific adapters:
  - Wayland/GNOME: XDG GlobalShortcuts portal;
  - Linux X11, Windows, macOS: `global-hotkey` where it works;
- document any Wayland limitation clearly.

## Phases and estimates

Estimates assume focused solo work with AI assistance and some Iced learning/debugging.

| Phase | Work | Estimate |
| --- | --- | --- |
| 0 | Setup: workspace, pinned Iced, hello window, fonts, tokens | 0.5-1 day |
| 1 | Static overview: cards, grid/masonry approximation, density footer | 2-3 days |
| 2 | Dialogs: Quick list + New task | 2-3 days |
| 3 | In-memory behavior: create, toggle, counts | 1-2 days |
| 4 | SQLite: migrations, repository, load/persist | 1-2 days |
| 5 | Reward matrices: matrix/progress cards, density from data | 3-5 days |
| 6 | Hotkey/tray/overlay exploration, including Wayland portal risk | 3-5 days |
| 7 | Radial prototype | 2-3 days |
| 8 | Real use validation | 1 week continuous |

Practical expectation:

- visual prototype with mock data: 3-5 focused days;
- usable local MVP without global hotkey: 1.5-2 focused weeks;
- complete MVP with reward + hotkey exploration: around 3 focused weeks;
- radial and polish: about 1 extra week.

## First implementation pass

Do this before writing feature code:

1. Pin Iced.
2. Read the exact version examples.
3. Create workspace.
4. Create `core` with models and fixtures.
5. Create `app` hello window.
6. Add theme tokens.
7. Render one static `TaskListsOverviewScreen` card.
8. Run `cargo check`.

Only then expand to the full overview.
