# speccoder-openspec

Reads changes, task lists and spec deltas from a project’s `openspec/` directory. The adapter checks archive prerequisites and compares parsed tasks with JSON supplied by the OpenSpec CLI. [Tested formats](https://hupe1980.github.io/speccoder/docs/integrations/#planning-format-coverage)

Entry points:

- `inspect` — the project snapshot with the selected change, its tasks as a chain and its requirements.
- `tasks::parse`, `delta::parse` — tasks (`1.2`, nested, fenced), deltas (ADDED, MODIFIED, REMOVED, RENAMED) and scenarios.
- `preflight` — `missing_target`, `renamed_conflict`, `missing_scenario` and the other refusals.
- `write::tick`, `write::append_convergence` — the one-byte tick and the next numbered group.
- `crosscheck::compare` — speccoder's parse against OpenSpec's own JSON.

This internal crate follows speccoder’s version. Its API can change in a minor release.

[API docs](https://docs.rs/speccoder-openspec) · [Guide](https://hupe1980.github.io/speccoder/docs/) · [Repository](https://github.com/hupe1980/speccoder)

Licensed under either of Apache-2.0 or MIT, at your option.
