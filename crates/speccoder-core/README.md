# speccoder-core

Shared types and rules for speccoder’s project snapshots, task graph, verification verdicts and command results. The crate performs no I/O.

Entry points:

- `snapshot` — what a spec project holds (features or changes, tasks, diagnostics) and `graph::schedule`, which orders tasks from documented structure only.
- `verify` — check outcomes and the verdict levels (`verified`, `regression_only`, `failed`, …), red kinds and flaky re-runs.
- `command` — `CommandResult` (the `--json` envelope, v2), its status and exit code, and the per-command payloads; every output type derives `schemars::JsonSchema`, from which the published schemas are generated.
- `codes` — the catalog of codes every non-ok result carries, with fixes and docs links.
- `spec` — the spec formats (Spec Kit, OpenSpec, Kiro) and their requirements and scenarios.
- `hooks` — the `[hooks.<name>]` grammar, the gate rule (only exit 0 passes) and the public events `task.ticked` and `task.stopped`.
- `extensions` — extension names, the `[views.<name>]` grammar, what each contribution reaches in words, what widened since a trust, and SARIF findings.
- `thread`, `projects`, `feedback` — the payloads of an attempt's thread, the view across projects, and feedback between projects (outbox items, conversation summaries, attributed messages, paged reads and consumer recheck receipts). The recheck verdict depends on two baseline observations and two candidate observations.
- `agent_files` — a checkout's agent files and their trust (payload `trust`).
- `next` — the steps that continue after a result.

This internal crate follows speccoder’s version. Its API can change in a minor release.

[API docs](https://docs.rs/speccoder-core) · [Guide](https://hupe1980.github.io/speccoder/docs/) · [Repository](https://github.com/hupe1980/speccoder)

Licensed under either of Apache-2.0 or MIT, at your option.
