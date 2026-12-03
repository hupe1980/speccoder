# speccoder-speckit

Reads Spec Kit features, task states and dependencies from the checkout. Task edits use byte ranges and line hashes. [Coverage by release and profile](https://hupe1980.github.io/speccoder/docs/integrations/#planning-format-coverage)

Entry points:

- `inspect` / `inspect_with` — the project snapshot: metadata, constitution, features, the selected feature's artifacts, tasks and schedule, with diagnostics.
- `tasks::parse` — task IDs, done state, `[P]`, `[USn]`, phases, subsections, explicit dependencies.
- `mark_task_complete` — the one-byte tick, guarded by the task line's hash.
- `append_convergence` — a `Convergence` phase appended so the old file stays an exact prefix.
- `stories` — a task's user-story section, and stories as requirements with Given/When/Then scenarios.
- `checklists::status` — unfinished checklist items.

This internal crate follows speccoder’s version. Its API can change in a minor release.

[API docs](https://docs.rs/speccoder-speckit) · [Guide](https://hupe1980.github.io/speccoder/docs/) · [Repository](https://github.com/hupe1980/speccoder)

Licensed under either of Apache-2.0 or MIT, at your option.
