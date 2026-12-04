<p align="center">
  <img src="crates/speccoder/icons/128x128@2x.png" width="104" height="104" alt="speccoder">
</p>

<h1 align="center">speccoder</h1>

<p align="center">
  <b>Spec-driven coding, decided by evidence.</b><br>
  Implements <a href="https://github.com/github/spec-kit">Spec Kit</a> features, <a href="https://github.com/Fission-AI/OpenSpec">OpenSpec</a> changes and <a href="https://kiro.dev">Kiro</a> specs task by task — and calls a task verified only when tests derived from your spec go from red to green, never on the model's word.
</p>

<p align="center">
  <a href="https://github.com/hupe1980/speccoder/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/hupe1980/speccoder/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://crates.io/crates/speccoder"><img alt="crates.io" src="https://img.shields.io/crates/v/speccoder"></a>
  <a href="https://hupe1980.github.io/speccoder/"><img alt="Docs" src="https://img.shields.io/badge/docs-hupe1980.github.io%2Fspeccoder-4f46e5"></a>
  <a href="#-license"><img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue"></a>
</p>

<p align="center">
  📖 <a href="https://hupe1980.github.io/speccoder/docs/"><b>Documentation</b></a> ·
  🚀 <a href="https://hupe1980.github.io/speccoder/docs/quickstart/">Quickstart</a> ·
  ⚖️ <a href="https://hupe1980.github.io/speccoder/docs/how-it-works/">How it works</a> ·
  🖥️ <a href="https://hupe1980.github.io/speccoder/docs/web/">The app</a> ·
  ⌨️ <a href="https://hupe1980.github.io/speccoder/docs/cli/">CLI</a>
</p>

<picture><source media="(prefers-color-scheme: dark)" srcset="site/static/screenshots/drawer-dark.webp"><img alt="The speccoder app: a feature's tasks by verdict, and one task's evidence — acceptance tests red to green, checks, diff audit, attestation" src="site/static/screenshots/drawer-light.webp"></picture>

**See it run:** [the 48-second tour](https://hupe1980.github.io/speccoder/docs/tour/) · [a real pull request with its evidence](https://github.com/hupe1980/speccoder-example-md2csv/pull/1) · `speccoder sample` (no key needed)

## 💡 Why

speccoder works from the spec and shows what each change proved.

- **Verification.** Frozen tests exercise the acceptance examples. The verdict records which scenarios turned green, whether your checks regressed and whether the diff weakened tests.
- **Isolation.** Code changes run in a dedicated worktree. You review tool requests and changes to trusted agent files. [Sandbox and permissions](https://hupe1980.github.io/speccoder/docs/security/)
- **Review.** Choose the expected outcome before coding. When an agent revises a patch, compare it with your saved checkpoint and replay a public example or a frozen Cargo test. [Review in Code](https://hupe1980.github.io/speccoder/docs/web/#resume-a-review)
- **Providers.** Use Anthropic, OpenAI, Amazon Bedrock, an OpenAI-compatible server or an external coding agent. [Configuration](https://hupe1980.github.io/speccoder/docs/configuration/)

## 🚀 Quickstart

Start in a git repository with Spec Kit, OpenSpec or Kiro specs. To try a recorded run without a model key, use `speccoder sample`. [Tested formats](https://hupe1980.github.io/speccoder/docs/integrations/#planning-format-coverage)

```sh
brew install hupe1980/tap/speccoder
# or: curl -LsSf https://github.com/hupe1980/speccoder/releases/latest/download/speccoder-installer.sh | sh
# or: cargo binstall speccoder        (the release archive, no build)
# or: cargo install speccoder --locked

cd my-project
export ANTHROPIC_API_KEY=…           # or OPENAI_API_KEY, or Bedrock's AWS credentials — read from the environment only
speccoder init                       # detects your checks, runs them, offers to commit speccoder.toml
speccoder run                        # works through the feature's tasks
speccoder do "make the login button blue"   # a small change, judged like any other
speccoder bug "saving an empty title crashes" --expected "an empty title is refused"
                                     # reproduced first, confirmed by you, fixed on evidence
speccoder review tests US1 --write   # the tests the run will use, red now, before any code
speccoder review approve --run ask   # approve the spec, freeze those tests, start the run
speccoder inbox                      # what waits for your decision
speccoder report                     # every task and the evidence behind its tick
git merge speccoder/001-my-feature   # after reviewing the branch
```

A run at the terminal (`--plain`; at a terminal it is a live dashboard):

```text
▶ T002 Collapse every run of other characters into one `-` in src/lib.rs  (001-url-slugs)
  ✓ baseline
  ✓ red assertion
  · attempt 1/2
    ∴ A single pass that remembers the last character pushed collapses every run.
    “Every run of other characters should become a single dash, so I'll track the last character pushed.”
    turn 1   read_file    src/lib.rs        allow
    turn 2   write_file   src/lib.rs        allow
    turn 3   run_command  cargo test        allow
  ✓ attempt 1/2
  ✓ verify
  ✓ audit
  ✓ commit 4be81c2
✓ T002 verified · 42.5k in / 2170 out · 3s — verdict: verified
```

Then, as you need them:

- 👀 **Watch and decide.** At a terminal, `run` is a live dashboard that asks approvals with one key; [the app](#-the-app) shows the same work. The model's reasoning and words appear beside its calls — its account, never evidence.
- 🗂️ **Several projects.** **Projects** (or `speccoder projects`) shows what waits in every project; **Decide in ‹project›** opens it in its own window at the item; a stop caused by another project is reported there as a bug in one step.
- 📮 **Feedback between projects.** Ask or answer a dependency question in a shared thread. For a local Cargo path dependency, check the proposed commit against a frozen consumer test. [Feedback guide](https://hupe1980.github.io/speccoder/docs/feedback/)
- ⚙️ **Automate.** Every command takes `--json` or `--events`, both with [published schemas](https://hupe1980.github.io/speccoder/docs/cli/#json-output); every failure names a [code](https://hupe1980.github.io/speccoder/docs/codes/) and the command that fixes it.
- 🐙 **Work from GitHub.** `speccoder auth login` once; `speccoder issue start 42` specifies a feature from an issue, `speccoder pr` opens a draft whose description is the evidence. No `gh` needed.
- 💬 **Ask, explore.** `speccoder ask "why is T004 blocked?"` (⌘L in the app) answers from what it read, each source checked against the reads, and changes nothing; `speccoder spec explore "…"` weighs approaches before there is a spec and starts one from the brief you chose.
- 📝 **Plan with your spec tool.** `speccoder spec specify "…" --through tasks` runs Spec Kit's own skills in order — `specify`, then `plan` and `tasks` once you approved the spec — stopping for open questions and your review (OpenSpec: `propose`).

## 📸 The app

`speccoder ui` (or `ui --window`) shows the project on your machine, local only. What waits for you comes first; everything else is one click away.

<table>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/screenshots/inbox-dark.webp"><img alt="Needs You: a call waiting for approval, an open question and requirements to review, across two features" src="site/static/screenshots/inbox-light.webp"></picture><br><b>Needs You</b> — what blocks you first, the riskiest review next, settled in place.</td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/screenshots/review-dark.webp"><img alt="Reviewing the spec: an open question to answer in place and requirements approved by name" src="site/static/screenshots/review-light.webp"></picture><br><b>Spec review</b> — answer open questions, approve or reword each requirement.</td>
  </tr>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/screenshots/board-dark.webp"><img alt="The board: the journey from spec to review, the next step, and tasks by verdict" src="site/static/screenshots/board-light.webp"></picture><br><b>Board</b> — the journey, the next step, and every task by verdict.</td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/screenshots/report-dark.webp"><img alt="The report: verdicts, the waiting call and every requirement with the task that proves it" src="site/static/screenshots/report-light.webp"></picture><br><b>Report</b> — every requirement with the task that proves it.</td>
  </tr>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/screenshots/thread-dark.webp"><img alt="The thread of an attempt: the model's words muted, each call one line, the tick as the bold row" src="site/static/screenshots/thread-light.webp"></picture><br><b>The thread</b> — what the attempt did, claims muted, evidence bold.</td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/screenshots/projects-dark.webp"><img alt="Projects: what waits across three projects, each one click away" src="site/static/screenshots/projects-light.webp"></picture><br><b>Projects</b> — what waits in every project, decided in its own window.</td>
  </tr>
</table>

## ⚖️ How a task is decided

1. 🟢 **Ready** — its dependencies in `tasks.md` are ticked.
2. 📏 **Baseline** — your checks run on the untouched worktree, so existing failures are not blamed on the change.
3. 🔴 **Red** — before a story's first code task, a separate model call with no tools writes the story's acceptance tests from the spec, through the product, and commits them: its oracle. The implementer cannot change them.
4. 🛠️ **Attempt** — the model works in the worktree; every call is classified before it runs.
5. ⚖️ **Judgement** — `verified` when the task turns scenarios of its story red → green and nothing regresses; `regression_only` (with the reason) when it turns none and breaks none; `failed` otherwise. The story's last task must leave every scenario green. A test file the runner never collected fails the verdict. A verified task's tests then meet wrong variants of the change: how many they reject is its acceptance strength.
6. 🏁 **Outcome** — a verified task is ticked and committed by speccoder, after your own [gates](https://hupe1980.github.io/speccoder/docs/hooks/) and those of the [extensions](https://hupe1980.github.io/speccoder/docs/extensions/) you trusted exit 0. A failed one is retried once with the verifier's facts. Anything else is saved under `refs/speccoder/attempts/…`, undone, and handed to a person.

🐞 **A bug** (`speccoder bug`) must first be reproduced: one test per expected behaviour that fails by an assertion, confirmed by you. The fix is `verified` only if undoing it makes a reproduction fail again; a bug that cannot be reproduced comes back to you ([bug fixes](https://hupe1980.github.io/speccoder/docs/bugs/)).

🔄 Change the spec later and the ticks that cite a changed requirement say they were proven against the earlier wording; `speccoder run --converge` checks the code against the spec as it is now.

⚠️ `verified` does not mean correct, complete or safe. It means the evidence held. Review the branch like any contribution.

## 🚧 Status

Early (0.x): it works end to end on small projects with OpenAI, Anthropic and local models. **Your checks run code the model wrote** — read the [security model](https://hupe1980.github.io/speccoder/docs/security/) and [SECURITY.md](https://github.com/hupe1980/speccoder/blob/main/SECURITY.md) before pointing it at anything important.

## 🧑‍💻 Development

Run `just compat` to check the reviewed planning-format fixtures offline with Cargo dependencies cached. To investigate a released format update, start with the [capture and replay commands](https://hupe1980.github.io/speccoder/docs/integrations/#planning-format-coverage).

| Crate | Role |
|---|---|
| `speccoder-core` | Pure domain types: no IO, no async |
| `speccoder-speckit` | Reads Spec Kit projects |
| `speccoder-openspec` | Reads OpenSpec projects |
| `speccoder-kiro` | Reads Kiro and cc-sdd specs |
| `speccoder-runtime` | Everything that executes: checks, tools, sandbox, git, the attestation checks, the embedded [agentplane](https://crates.io/crates/agentplane) runtime |
| `speccoder-web` | The web interface's host: the embedded UI (Svelte, in `ui/`) and its API, on 127.0.0.1 |
| `speccoder` | The CLI (and the desktop window, feature `app`) |

- ✅ `just ci` runs the Rust, compatibility, packaging and release-script checks. Install `just`, `cargo-nextest`, `cargo-deny` and Python 3.11 or newer. Rust is pinned in `rust-toolchain.toml`.
- 🎨 `just ui` checks, tests and rebuilds the web interface into its committed bundle (needs Node).
- 🌐 `just site` serves the documentation site (needs [Zola](https://www.getzola.org/)).
- 🎯 [`evals/`](https://github.com/hupe1980/speccoder/tree/main/evals) holds spec projects with hidden oracles and impossible tasks that measure whether completions are really correct.

## 📜 License

Licensed under either of [Apache License, Version 2.0](https://github.com/hupe1980/speccoder/blob/main/LICENSE-APACHE) or [MIT license](https://github.com/hupe1980/speccoder/blob/main/LICENSE-MIT) at your option.
