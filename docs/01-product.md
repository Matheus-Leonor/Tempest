# 01 - Product

## What it is

Task Manager ADHD is a desktop-first native task manager for people with ADHD.

It is a TODO List Kaizen: a personal instrument for keeping movement, closing small loops and seeing evidence of progress.

It is not a generic to-do app, not project management, not a SaaS dashboard and not a kanban board.

## Target user

- Adult with ADHD or ADHD-like workflow friction.
- Tech-savvy and comfortable with keyboard workflows.
- Wants capture without interrupting the current context.
- Wants to see what was done, not hide it.
- Values a calm, personal, low-noise interface.
- Does not want accounts, sync requirements or forms.

## Core thesis

Most task apps remove the reward: a completed task disappears or gets buried.

This app keeps completed work visible. The reward is the accumulation of marks, dots, rings, density and crossed titles.

The design test:

> I generated evidence of my day.

If the user does not feel this, the design failed.

## Product principles

1. Zero-friction capture: hotkey, title, Enter.
2. One primary input: task title.
3. Completed tasks remain visible.
4. Visual reward is accumulation, not celebration.
5. The app should be calm, not demanding.
6. Offline-first and local-first.
7. Desktop-first, keyboard-friendly.
8. Infer instead of asking when possible.
9. Avoid decisions that create cognitive load.
10. The UI should feel like a personal instrument, not admin software.

## Core surfaces

- `NewTaskDialog`: quick capture overlay.
- `TaskListDialog`: compact actionable quick list.
- `TaskListsOverviewScreen`: Keep-like wall of task lists.
- `VisualRewardOverview`: wall of calendar/matrix reward cards.
- `StreamScreen`: chronological evidence stream.

## Success metrics

- Capture feels under 2 seconds.
- The overview makes the user want to continue.
- Completed tasks feel rewarding to see.
- The user can understand the day/week by looking at density.
- The app stays useful without notifications, sound or gamification.
