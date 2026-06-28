# 04 - Screens And Components

## Approved references

### Monochrome Instrument

Reference:

- `stitch-export/Monochrome Instrument.png`

Use for:

- base tokens;
- button/input/card style;
- contrast;
- grid/dot background;
- rounded component geometry.

Adjustment:

- Do not copy the pink/red trash icon color.

### Quick List Dialog

Reference:

- `stitch-export/Quick List Dialog (Desktop)/screen.png`

Use as primary dialog reference.

Requirements:

- floating desktop dialog;
- black card;
- rounded/squircle corners;
- title `Quick list`;
- progress dots at top;
- tasks with status circle;
- completed task struck through and dimmed;
- actions `Close` and `See more`.

Implementation note:

- The exported design uses all-caps footer actions. This is acceptable as a visual detail, but prefer normal casing if all-caps feels too rigid in the real app.

### New Task Dialog

Reference:

- `stitch-export/New Task Dialog (Desktop)/screen.png`

Use for:

- centered overlay;
- focused input;
- block cursor;
- bottom hint.

Required fixes:

- remove visible `ID: TK-001`;
- remove the three pagination dots;
- change `NEW TASK` to `New task`;
- keep only one input field;
- no category, date, priority, ID, description or extra buttons.

Preferred copy:

- title: `New task`;
- prompt: `What is the next task?`;
- hint: `Enter to add · Esc to close`.

### Task Lists Overview

Reference:

- `stitch-export/Task Lists Overview Screen/screen.png`

Use for:

- main overview;
- Google Keep-like cards;
- task-list cards with title, preview, done/total count and density footer;
- search;
- actions `Quick capture` and `New list`.

Required fixes:

- remove or defer `Archive`, `History`, `Manual`, `Status`, `Feedback`;
- remove `© 2024 Kaizen System` unless a final product footer is intentionally designed;
- fill the screen with more cards when using real data;
- avoid project-management language like `Proj:` unless it is just sample data.

### Visual Reward Overview

Reference:

- `stitch-export/Visual Reward Overview/screen.png`
- `stitch-export/Task Matrix Widget/screen.png`
- `stitch-export/Quick Progress Widget - Matrix Style/screen.png`

Use for:

- visual reward overview;
- many cards/widgets with matrix/calendar dots;
- reward by category/task list/time window;
- progress rows such as Streak/Tasks if they remain non-judgemental.

Required fixes:

- use more cards than the export shows;
- prefer matrix/progress cards like `Home reset` and `Body care`;
- avoid a single oversized `Reading 24` card unless it is one card among many;
- remove `EFFICIENCY`;
- remove `STATUS: LOGGING`, `SYSTEM_ACTIVE`, `T-MINUS` and similar telemetry;
- avoid sidebar-heavy dashboards.

### Stream

No final approved Stitch export exists in `stitch-export`, but earlier screens proved the concept.

Requirements:

- chronological list;
- pending and completed tasks together;
- completed tasks remain visible;
- status dot/ring;
- title struck through when done;
- density/day header later.

## MVP screens

### `TaskListsOverviewScreen`

The first main window candidate.

Must include:

- top bar with app name;
- search field;
- `Quick capture`;
- `New list`;
- card grid/masonry;
- cards with done/total and task previews.

### `TaskListDialog`

Quick overlay for current tasks.

Must include:

- 3 to 6 tasks;
- status controls;
- strike-through done state;
- progress dots;
- `Close`;
- `See more`.

### `NewTaskDialog`

Fast capture overlay.

Must include:

- one text input;
- Enter to add;
- Esc to close;
- no other fields.

### `VisualRewardOverview`

Reward overview.

Must include:

- multiple matrix cards;
- filled/empty/dim circles;
- counts without efficiency score;
- categories/task lists as card titles;
- no colored heatmap.

### `RadialQuickMenu`

Do not block the project on this.

Stitch was not reliable for radial menus. Implement a simple prototype directly in Iced after the MVP shell exists.

Suggested actions:

- New task;
- Quick list;
- Mark done;
- Overview;
- Reward.

## Component state rules

### Task row/card item

Pending:

- readable title;
- empty status control.

Done:

- title struck through;
- dimmed text;
- filled/check status;
- remains visible.

### Density preview

Use small dots in card footer/top area. More completed tasks means more filled or brighter dots.

### Matrix card

Use rows/columns of circles. It can represent days, task slots, weeks or categories depending on context.

Do not require the user to understand exact math at first glance. The visual pattern should be satisfying even before reading numbers.
