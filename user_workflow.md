# User Workflow

This is the single workflow document for the project.

## Product concept

TODO List Kaizen: a task app for keeping constant movement until action becomes habitual.

The app is not only for organizing tasks. It is an instrument that helps the user quickly capture what needs to be done, keep moving, see what was already done, and feel visual reward through accumulation.

Core feeling:

> I generated evidence of my day.

## Core loop

1. Capture a task quickly.
2. See a quick list without opening a heavy app surface.
3. Mark a task as done.
4. Keep completed tasks visible.
5. Let the UI gain density through completed work.
6. See all task lists and reward matrices in overview screens.

## Primary flows

### Pure capture

1. User triggers hotkey.
2. System opens `NewTaskDialog`.
3. User types only the task title.
4. User presses Enter.
5. System creates the task and closes the dialog.

This is the lowest-friction flow. It should feel under 2 seconds.

### Capture with review

1. User opens quick actions.
2. User chooses New task.
3. System opens `NewTaskDialog`.
4. User creates the task.
5. System can open `TaskListDialog` when the flow was explicitly review-oriented.

Creating a task should not always force the list to open. That would add friction.

### Quick list

1. User triggers hotkey or quick action.
2. System opens `TaskListDialog`.
3. User sees 3 to 6 current tasks.
4. User can close, see more, or mark a task as done.

### Mark done

1. User clicks the status control beside a task.
2. System marks task as completed.
3. Task title becomes struck through.
4. Status becomes filled/checked.
5. Completed task remains visible.
6. Density/reward indicators gain one unit of evidence.

### Task lists overview

1. User opens the main app window.
2. System shows all lightweight task lists as cards, similar to Google Keep notes.
3. Each card shows title, preview tasks, done/total count, last updated info and small density texture.
4. User can open a list, quick capture, create a new list, or search.

This is not Trello, Notion, Jira or project management. A task list is a lightweight note/list.

### Visual reward overview

1. User opens reward/overview.
2. System shows many cards/widgets, each one representing a task list/category/time window.
3. Cards use calendar-like matrices of circles.
4. Filled circles mean completed loops.
5. Empty rings mean open/unfilled slots.
6. Dim filled circles mean older completions.
7. Brighter filled circles mean recent completions.

This screen should create the feeling of visible movement across the week/month.

## Components required for MVP

### `NewTaskDialog`

- Floating desktop overlay.
- One input only: task title.
- Enter creates task.
- Esc closes/discards.
- No ID, no category, no priority, no deadline, no description.
- Visual reference: `stitch-export/New Task Dialog (Desktop)/screen.png`, with required fixes documented in `docs/04-screens-and-components.md`.

### `TaskListDialog`

- Floating quick-list dialog.
- Shows 3 to 6 tasks.
- Status control on the left.
- Completed tasks are struck through and dimmed.
- Actions: Close, See more.
- Visual reference: `stitch-export/Quick List Dialog (Desktop)/screen.png`.

### `TaskListsOverviewScreen`

- Main overview of task lists as cards/notes.
- Google Keep-like grid/masonry.
- Cards show title, task preview, done/total count and density preview.
- Visual reference: `stitch-export/Task Lists Overview Screen/screen.png`.

### `VisualRewardOverview`

- Overview made of many visual reward cards.
- Cards use matrix/calendar dots and progress rows.
- Visual references:
  - `stitch-export/Visual Reward Overview/screen.png`
  - `stitch-export/Task Matrix Widget/screen.png`
  - `stitch-export/Quick Progress Widget - Matrix Style/screen.png`

### `StreamScreen`

- Chronological stream of tasks.
- Pending and completed tasks appear together.
- Completed tasks stay visible.
- Useful as a later primary/home view if the overview does not cover daily use well.

### `RadialQuickMenu`

- Desired interaction inspired by game radial menus.
- Stitch did not produce a reliable radial menu.
- Implement directly in code as a simple prototype after the core flows work.

## Input rules

The user should not be asked for:

- priority;
- deadline;
- category;
- effort estimate;
- tags;
- subtasks;
- description;
- task ID;
- project metadata.

The user is the author, not an operator filling a system form.

## Visual reward rules

- Reward is accumulation, not celebration.
- Do not use confetti, XP, badges, sounds or aggressive streak mechanics.
- Use dots, rings, density fields, matrices, crossed titles and filled states.
- Completed tasks do not disappear.
- Avoid judgement metrics like efficiency percent.

## MVP order

1. Static app shell with visual tokens.
2. `TaskListsOverviewScreen` with mock data.
3. `TaskListDialog` with mock data.
4. `NewTaskDialog`.
5. Task creation and done toggle in memory.
6. SQLite persistence.
7. Visual reward cards/matrices.
8. Hotkey global.
9. Simple radial quick menu prototype.
