# 06 - Roadmap

## Principle

Move to code now. The Stitch export is enough for the first implementation.

Do not wait for perfect design. Implement the approved components, then adjust with screenshots.

## Phase 0 - Project setup

- Create Cargo workspace.
- Pin Iced `0.14.0`.
- Read examples/docs for Iced `0.14.0` before writing real UI code.
- Add `crates/core`.
- Add `crates/app`.
- Add Iced hello window.
- Add theme tokens from `docs/03-visual-system.md`.
- Add mock data for task lists and tasks.

## Phase 1 - Static UI skeleton

- Implement app shell.
- Implement `TaskListsOverviewScreen` with mock data.
- Implement card component.
- Implement task preview rows.
- Implement density footer/dot preview.
- Implement `Quick capture` and `New list` buttons visually.

Done when the app visually resembles `stitch-export/Task Lists Overview Screen/screen.png`.

## Phase 2 - Dialogs

- Implement `TaskListDialog`.
- Implement status controls.
- Implement done strike-through state.
- Implement `NewTaskDialog`.
- Remove forbidden export artifacts: visible IDs and pagination dots.

Done when dialogs resemble the approved Stitch exports with required fixes.

## Phase 3 - In-memory behavior

- Add task creation in memory.
- Add task done toggle.
- Add list creation in memory.
- Update done/total counts from state.
- Update density previews from state.

Done when the app can be used without persistence during one session.

## Phase 4 - SQLite

- Add migrations.
- Add `TaskList` and `Task` repository.
- Persist create/toggle/list operations.
- Load state on startup.

Done when data survives app restart.

## Phase 5 - Visual Reward Overview

- Implement reward overview route/state.
- Implement matrix card.
- Implement progress-row card.
- Use multiple cards, not a single dashboard tile.
- Compute simple density from real task completions.

Done when the screen resembles `stitch-export/Visual Reward Overview/screen.png` but with more matrix cards and no telemetry/efficiency copy.

## Phase 6 - Hotkey and overlays

- Add in-app shortcuts first if not already done.
- Explore global hotkey integration as a platform-specific feature.
- On Fedora/GNOME Wayland, target XDG Desktop Portal `GlobalShortcuts`.
- Use `global-hotkey` only for Windows, macOS and Linux X11 paths.
- Add quick-list shortcut if useful.
- Add system tray later if it does not slow the core.

## Phase 7 - Simple radial prototype

- Implement only after capture, quick list and overview are useful.
- Keep it simple.
- Actions: New task, Quick list, Mark done, Overview, Reward.
- Do not block MVP on radial polish.

## Phase 8 - Validation

Use the app for at least one real week.

Validate:

- capture feels under 2 seconds;
- task lists overview is useful;
- quick list is faster than opening the full app;
- visual reward makes progress feel visible;
- no anti-feature slipped in.

If the user does not feel "I generated evidence of my day", iterate visual reward before adding more features.
