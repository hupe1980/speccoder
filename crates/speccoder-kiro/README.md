# speccoder-kiro

Reads requirements, tasks, approvals and steering from Kiro and cc-sdd projects. Supports EARS acceptance criteria, bugfix statements, optional tasks and explicit dependencies.

Entry points:

- `inspect` — the project snapshot with the selected spec and its tasks in number order.
- `parse::requirements`, `parse::tasks`, `parse::steering` — the files, as written.
- `write::tick`, `write::append_convergence` — the one-byte tick (with its parent's, when it was the last required sub-task) and the next numbered Convergence task.

The [synthetic fixtures](tests/fixtures/README.md) cover Kiro task and bugfix layouts and the cc-sdd task graph.

This internal crate follows speccoder’s version. Its API can change in a minor release.

[API docs](https://docs.rs/speccoder-kiro) · [Guide](https://hupe1980.github.io/speccoder/docs/kiro/) · [Repository](https://github.com/hupe1980/speccoder)

Licensed under either of Apache-2.0 or MIT, at your option.
