# speccoder-runtime

Runs speccoder’s planning, implementation and verification services. It supervises git, model calls, tools and sandboxed commands, then records the evidence for each verdict.

Entry points:

- `inspect`, `format::open` — the project in its spec format (Spec Kit, OpenSpec or Kiro), behind one adapter.
- `run_with`, `run_feature_with` — one attempt at a task, or a feature worked through, judged and ticked only on evidence.
- `oracle::tests` — resolve a reviewed example and carry its chosen outcome into the frozen contract.
- `service::code::review_delta` — read a bounded patch between the saved candidate and the current tip on the same feature.
- `service::code::compare_native` — run one reviewed Cargo assertion in independent offline builds of the displayed base and tip.
- `behavior::compare` — check the fixed Git program and run one public input twice per pinned revision in isolated offline scratch directories.
- `verify::run_checks` — the configured checks.
- `convergence::converge_with` — a finished feature assessed against its spec, gaps appended as tasks.
- `replay_with` — whether a recorded run reproduces.
- `progress::status_with` — what a running or finished run is doing.
- `ask::turn_with` — one Ask turn: a read-only answer whose sources are checked against what it read.
- `explore::explore_in`, `explore::choose` — an idea explored read-only, and the brief chosen from it.
- `hooks` — the person's gates and observers: trust by digest, gates in the checks' sandbox, events delivered at least once from git.
- `thread::of`, `thread::explain` — an attempt as one thread from its journal and git; a waiting call's facts, no model asked.
- `projects` — the recent projects rolled up read-only; another opened in its own host; a stop reported to another project.
- `agent_files` — the table of what a checkout tells agents, trust by digest, the trusted bytes a model is given.
- `feedback` — local outboxes, peer conversations, upstream decisions and consumer-owned Cargo checks.
- `extensions` — Agent Plugins folders and Spec Kit extensions: one digest each, trust, add from a folder or a commit, views run read-only in the sandbox.

This internal crate follows speccoder’s version. Its API can change in a minor release.

[API docs](https://docs.rs/speccoder-runtime) · [Guide](https://hupe1980.github.io/speccoder/docs/) · [Repository](https://github.com/hupe1980/speccoder)

Licensed under either of Apache-2.0 or MIT, at your option.
