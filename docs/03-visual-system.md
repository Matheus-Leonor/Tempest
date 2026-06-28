# 03 - Visual System

## Source of truth

The visual source of truth is:

- `stitch-export/Monochrome Instrument.png`
- `stitch-export/Quick List Dialog (Desktop)/screen.png`
- `stitch-export/Task Lists Overview Screen/screen.png`
- `stitch-export/Visual Reward Overview/screen.png`
- `stitch-export/Task Matrix Widget/screen.png`
- `stitch-export/Quick Progress Widget - Matrix Style/screen.png`
- `stitch-export/New Task Dialog (Desktop)/screen.png`

The images are more authoritative than generated `DESIGN.md` prose when they conflict.

## Identity

Name of the direction:

> Monochrome Instrument

The app should feel like:

- a personal productivity instrument;
- a monochrome task log;
- a wall of notes and reward widgets;
- a dot/matrix system that shows movement;
- terminal-inspired, but not fake telemetry;
- mobile/watch softness translated to desktop.

It should not feel like:

- SaaS dashboard;
- corporate analytics;
- Trello/Asana/Jira;
- hacker terminal cosplay;
- sci-fi cockpit;
- mobile phone screen stretched onto desktop.

## Color

Strict monochrome for the current product direction.

Allowed:

- black;
- white;
- greys;
- transparency;
- hairline borders;
- fill/empty/dim states.

Forbidden:

- red;
- orange;
- green;
- blue;
- colored category/status tags;
- colored heatmaps;
- colored success/error markers in the main UI.

Some Stitch `DESIGN.md` files include `error`, `signal-orange`, `signal-green` or red tokens. Ignore those. They are not part of the approved direction.

## Suggested tokens

```text
bg_absolute       #050505
surface_base      #0A0A0A
surface_card      #111111
surface_muted     #1A1A1A
surface_high      #1F1F1F
text_primary      #F4F4F0
text_secondary    #A5A5A0
text_muted        #5F5F5A
border_subtle     #333333
border_strong     #8E9192
grid_dot          #303030
inverse_text      #111111
```

## Typography

Mono can be a protagonist. The issue is not monospace; the issue is fake technical noise.

Use:

- modern readable monospace for tasks, inputs, quick lists and small labels;
- strong display type for large counts, dates and reward numbers;
- dot-matrix or halftone effect for large numeric/reward figures when practical.

Avoid:

- tiny unreadable terminal text;
- excessive all-caps;
- all UI copy looking like server logs;
- fake metadata labels.

## Shapes

- Cards and dialogs use large rounded/squircle corners.
- Use 1px hairline borders.
- Avoid heavy shadows. Depth comes from tonal layering.
- Perfect circles are reserved for dots, status rings and reward matrices.
- Square checkboxes are acceptable inside task-list cards; circles/dots are preferred for quick dialogs, stream and reward widgets.

## Dot language

- Empty ring: open/pending/unfilled.
- Filled dot: completed/closed loop.
- Dim filled dot: older completion.
- Brighter filled dot: recent completion.
- Dense field: accumulated movement.

Do not use color to communicate these states.

## Copy rules

Use human task language.

Allowed examples:

- New task
- Quick list
- Quick capture
- See more
- Home reset
- Reading
- Body care
- 24 / 35 complete
- 12 done this week

Avoid:

- `ID: TK-001`;
- `PRI: L1`;
- `OPERATOR`;
- `LOG_EVENT`;
- `SYSTEM_ACTIVE`;
- `STATUS: LOGGING`;
- `T-MINUS`;
- `EFFICIENCY`;
- server/sync/telemetry language.

## Visual reward

Reward is not celebration. It is visible accumulation.

Use:

- matrix cards;
- density fields;
- calendar-like dot grids;
- progress rows;
- crossed completed task titles;
- count summaries.

Avoid:

- confetti;
- XP;
- badges;
- streak flames;
- judgement scores;
- efficiency percentages.
