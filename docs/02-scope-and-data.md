# 02 - Scope And Data

## MVP scope

The MVP should prove the core loop and the visual identity:

1. Create task quickly.
2. Show task lists as cards.
3. Open a quick list dialog.
4. Mark tasks done.
5. Keep done tasks visible.
6. Show reward density through dots/matrices.
7. Persist locally.

## Anti-features

Do not build these unless the docs are explicitly changed:

- priorities;
- deadlines;
- due dates;
- task descriptions;
- subtasks;
- project/workspace/kanban structures;
- manual tags;
- custom color categories;
- effort estimates;
- comments;
- collaboration;
- sign-up/login;
- cloud dependency;
- notifications;
- sounds;
- XP, badges, confetti or heavy gamification;
- efficiency percentages or judgement scores;
- visible task IDs.

## Data model philosophy

The user should only provide the task title.

Everything else is timestamped, derived or inferred.

Task lists exist in the MVP because the approved UI depends on a Google Keep-like overview. They are lightweight containers, not projects.

## Entities

### `TaskList`

Represents one lightweight list/note/card.

Fields:

- `id`: UUID, internal only.
- `title`: visible list title.
- `created_at`: UTC timestamp.
- `updated_at`: UTC timestamp.
- `archived_at`: nullable UTC timestamp.

### `Task`

Represents one captured action.

Fields:

- `id`: UUID, internal only.
- `list_id`: nullable UUID or default inbox list.
- `title`: the only user-authored task field.
- `created_at`: UTC timestamp.
- `completed_at`: nullable UTC timestamp.
- `source`: `HOTKEY`, `IN_APP`, `QUICK_LIST`, `RADIAL`.
- `position`: optional integer for ordering inside a list.

Validation:

- `title.trim()` cannot be empty.
- `title` should be capped defensively, around 500 chars.
- `completed_at` must be null or greater than/equal to `created_at`.

## Derived data

Do not persist these in the MVP:

- done/total count;
- pending count;
- density fields;
- calendar matrices;
- recent/old visual weight;
- streak-like values;
- inferred category;
- visual reward totals.

These are computed from `Task` and `TaskList` rows.

## SQLite schema draft

```sql
CREATE TABLE task_list (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    archived_at INTEGER
);

CREATE TABLE task (
    id TEXT PRIMARY KEY NOT NULL,
    list_id TEXT REFERENCES task_list(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    completed_at INTEGER,
    source TEXT NOT NULL CHECK(source IN ('HOTKEY', 'IN_APP', 'QUICK_LIST', 'RADIAL')),
    position INTEGER
);

CREATE INDEX idx_task_list_updated ON task_list(updated_at DESC);
CREATE INDEX idx_task_created ON task(created_at DESC);
CREATE INDEX idx_task_completed ON task(completed_at DESC) WHERE completed_at IS NOT NULL;
CREATE INDEX idx_task_pending ON task(created_at DESC) WHERE completed_at IS NULL;
CREATE INDEX idx_task_list_id ON task(list_id);
```

## Default list

If the user captures from hotkey without choosing a list, the app can put the task in a default inbox/current list.

The UI should not force the user to choose.

## Future data

Future analysis artifacts can exist later, but not in the MVP:

- clusters of repeated pain/work;
- workflow patterns;
- automation suggestions;
- export/import protocol;
- optional AI agent outputs.

These should live outside the core facts and be regenerable.
