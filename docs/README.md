# Docs

These docs are the current project documentation.

## Read order

1. [01-product.md](01-product.md)
2. [02-scope-and-data.md](02-scope-and-data.md)
3. [03-visual-system.md](03-visual-system.md)
4. [04-screens-and-components.md](04-screens-and-components.md)
5. [05-stack.md](05-stack.md)
6. [06-roadmap.md](06-roadmap.md)
7. [07-implementation-plan.md](07-implementation-plan.md)
8. [08-architecture.md](08-architecture.md)

Also read the root workflow:

- [../user_workflow.md](../user_workflow.md)

## Visual source of truth

The approved visual references live in:

- [../stitch-export](../stitch-export)

Use the exported images as visual truth. The generated `DESIGN.md` files may contain useful token hints, but some exports still include unwanted instructions such as visible IDs, telemetry copy, signal colors or efficiency percentages. The docs here override those mistakes.

## Non-negotiables

- Desktop-first native app.
- Rust + Iced.
- SQLite local-first.
- Strict monochrome visual system unless explicitly changed.
- Capture-only task input.
- Completed tasks remain visible.
- Visual reward by accumulation, dots, rings and matrices.
- No project-management bloat.
