# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), and the project
adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.21.0] - 2026-12-04

### Added

- Save a review checkpoint in Code and inspect the edits since that commit, including reversions.
- Compare a frozen Cargo test or a public shell example on two revisions. Pin a shell example to replay it after the next revision.
- Open a task commit to inspect its recorded evidence after the branch advances.

### Fixed

- When test authors disagree, Test Review shows both outcomes and rejects stale choices. The chosen outcome reaches the coding agent and the held-out test author.

## [0.20.0] - 2026-12-03

### Added

- Two local projects can exchange feedback questions and answers through MCP or the workbench. Read a persistent conversation with `speccoder feedback --thread HANDLE`.
- Consumers can check a proposed Cargo path dependency fix against a frozen integration test. Both projects see the tested revisions and the result.
- `just compat` replays the reviewed Spec Kit, OpenSpec and Kiro fixtures offline. The integrations guide lists the operations tested for each profile.

### Fixed

- The macOS CLI builds from the published Cargo package. Its desktop window loads the interface embedded in `speccoder-web`.
- OpenSpec cross-checks identify failed commands, missing results and disagreements about the change or its tasks. The general router points to direct planning skills.
- Codex-only installations expose their planning skills. Shared Codex and Claude aliases resolve to one project-owned skill.

### Security

- Updated `url` and `cookie` to patched versions, replaced the yanked `pin-project-lite` version and refreshed `rmcp` and `trash` to remove active dependencies on `chrono`.

## [0.19.1] - 2026-11-17

### Fixed

- OpenSpec 2 projects: a skill kept once in `.agents/skills/` and linked
  from `.claude/skills/` (OpenSpec 2, `npx skills`) is hosted where it
  lives instead of being refused as a link. A link to anywhere else is
  still refused.

## [0.19.0] - 2026-11-16

### Added

- **The definition of done**: `speccoder done` says whether a change can
  ship — a changelog entry, docs whose links resolve and that describe what
  is there, current screenshots, no stale version, green CI — each line
  with its fix ([docs](https://hupe1980.github.io/speccoder/docs/done/)).
  `[done]` and `[screenshots.<name>]` in `speccoder.toml`.

- **Your editor, one click away**: every diff file, hunk and line number,
  file in Code, finding and file in the thread opens in your own editor at
  its line — the branch's version from the feature's worktree. Choose it
  once (VS Code, Cursor, Zed, Windsurf, Sublime Text, the JetBrains IDEs),
  saved as `[ui] editor` and shared with `speccoder open src/lib.rs:42`
  ([docs](https://hupe1980.github.io/speccoder/docs/web/#your-editor)).

- **Merge before merge**: `speccoder forecast` pairs the feature's branch
  with every other open branch and makes each merge without touching your
  checkout: conflicting files, and your frozen oracle run on the merged
  code — a scenario that passes on its branch and fails on the merge is
  named with its contract and how to see it (`FORECAST-CONFLICT`). Results
  are kept per tree, so a second look runs nothing. The Pull Request card
  shows it with **Check Open Branches**; the Overview's feature card says
  *Conflicts with N branches*
  ([docs](https://hupe1980.github.io/speccoder/docs/forecast/)).

- **Story claims**: a run claims its story on the shared remote before its
  first task — a ref created only while none exists, so of two people or
  agents exactly one gets it — and stops at another person's claim
  (`CLAIMED`). Claims last a day, are renewed while a run works, and end
  when the story's branch is merged. `speccoder claim` lists, claims,
  releases and takes over; Needs You offers **Take It Over**, the Overview
  says *Dana has US2*, and `pr` stops at another person's story
  ([docs](https://hupe1980.github.io/speccoder/docs/claims/)).

### Changed

- Projects made with `speccoder new` number Spec Kit features by timestamp,
  so two branches never make the same number; a feature is selected by its
  name without the number too (`speccoder feature export`), and a number two
  features share is refused instead of guessed (`discover.same-number`).

- `speccoder pr` checks the definition of done on the branch before it
  pushes (`DONE-NOT-DONE`); `--force` hands off with the open lines in the
  description, which now lists every line. The Pull Request card shows them
  above **Open Draft PR**, with **Open Anyway** after a stop.

### Fixed

- `commit.gpgSign = false` no longer turns attestation signing on.
- A task's evidence rows no longer vanish from the inspector beside a long
  thread.
- A short command in a card no longer breaks after its hyphen.

## [0.18.0] - 2026-11-16

### Added

- **A checkout you trust**: what a repository tells agents — `AGENTS.md`,
  `CLAUDE.md`, skills, an agent's own settings (`.claude/settings.json`,
  `.mcp.json`, `.codex/`, `.gemini/`) — is trusted by its digest.
  speccoder's model gets only trusted bytes (a changed file as you trusted
  it), a repository skill runs only once trusted, and an external agent
  does not start while a file it reads is new or changed
  (`CHECKOUT-UNTRUSTED`). Needs You shows each change as a diff with
  **Trust N Files**; `speccoder trust` in the terminal
  ([security](https://hupe1980.github.io/speccoder/docs/security/#agent-files)).

### Changed

- Existing projects' agent files start untrusted: review them once in
  Needs You or with `speccoder trust`. New projects and the sample are
  trusted already.

### Security

- speccoder's git refuses a worktree whose `.git` file was changed to
  point at another git directory (`GIT-REDIRECTED`), and never runs an
  external diff or text conversion: an attempt could otherwise make it
  run a filter of its choosing outside the sandbox. The worktree's `.git`
  file is read-only to commands where the sandbox can carve it.
- Secrets are masked in every speccoder process (the web app and
  `speccoder mcp` too), in commit messages, pull request bodies and MCP
  replies, including secret-named environment variables and well-known
  token shapes.

## [0.17.0] - 2026-11-15

### Added

- **Feedback between projects**: `[upstream.<name>]` declares a project
  this one depends on, with an outbox file of open items
  (`### AP-43 — …` under `## Open`). The upstream's Needs You lists what
  is asked of it — **Start a Spec**, **Record as Bug**, **Decline…** —
  and each item's status comes back: not seen, taken up, fixed in a
  commit, declined. Nothing is written into the other project
  ([feedback](https://hupe1980.github.io/speccoder/docs/feedback/)).
- `speccoder mcp`: the feedback tools for your coding agent over MCP —
  report, list, withdraw, and for the upstream's agent the requests and
  resolve (a commit of its own); each session starts with what was
  answered since. `speccoder feedback` lists it all.
- An upstream with a GitHub repository gets each item as a prepared
  issue: **Open on GitHub** (filled in, no sign-in) or **File Issue…**
  (shown first, filed once).

### Fixed

- **Projects** opens in a project whose setup is not done yet.
- The project switcher shows `?` when nothing is known to wait but a
  project could not be read.

## [0.16.0] - 2026-11-15

### Added

- **Several projects, one view**: the sidebar's project switcher and
  **All Projects** (⇧⌘P; `speccoder projects`) show every project by
  where it stands, with what waits, the live task and the current
  feature's spend — a count that could not be read is `?`, never 0 —
  and one **Needs You across projects** list; Needs You names the other
  projects where something waits. **Decide in ‹project›** opens that
  project in its own window or tab, with its own key, at the item
  ([Projects](https://hupe1980.github.io/speccoder/docs/web/#projects)).
- **Report to another project**: a task that stopped because of another
  project asks one line — what should happen instead — and records the
  bug there through that project's own `bug` (one commit of its spec
  files; nothing runs until it is reproduced there); **Edit There First**
  opens its bug sheet filled from the stop instead.
- `speccoder ui --at inbox:F/T` and `--bug-from TEXT`.
- **The thread**: an attempt as one column in the app's inspector — the
  model's thoughts and words muted as its claims, each call one line with
  its outcome (*contained*, *you approved*, *refused*) and its output or
  diff in place, reads folded, the evidence (red → green, held-out, the
  tick or the stop) the only bold rows. Live while it runs, the same after
  a reload, with *↓ N new*, the task's other attempts and a nudge box
  ([the thread](https://hupe1980.github.io/speccoder/docs/running/#the-thread)).
- **Explain** on a call waiting for you (the approval sheet `e`, Needs
  You, the thread, `?` at the terminal prompt): the program, what its
  arguments reach, the rule that asks, where they came from, the model's
  last words, the task's scenarios — with no model asked. **Ask About This
  Call** opens Ask with the call attached; Ask never recommends a decision.

### Changed

- **Stop stops the attempt**: the app's Stop and the first Ctrl-C of a
  line-mode run end the running attempt at its next call (agentplane
  0.61's stop); it is saved as stopped by you, never failed, and
  `task.stopped` carries `stopped_by`. A second Ctrl-C quits at once.
- `speccoder task show T --account` is now `--thread`.
- A project `speccoder ui` serves is remembered among the recent
  projects, as one opened from the welcome is.
- A command the sandbox contained is recorded as such in its call's
  result.
- agentplane 0.61.0.

## [0.15.0] - 2026-11-14

### Added

- **Extensions**: a folder of someone else's gates, views, skills and MCP
  servers, trusted by one digest over every file in it
  ([Extensions](https://hupe1980.github.io/speccoder/docs/extensions/)).
  - Agent Plugins 1.0 folders (`plugin.json`, `skills/`, `mcp.json`) in
    `.speccoder/extensions/<name>/` work as they are; speccoder's part is
    `dev.speccoder/extension.toml`. Spec Kit extensions are listed and
    trusted the same way.
  - `speccoder extensions add <folder | URL@commit>` copies one in and runs
    nothing of it; `trust` shows what it contributes and can reach;
    `remove` deletes it. `--trust-extension name=digest` in CI.
  - A changed file makes it untrusted again; the trust view names what
    changed and lists a widened reach first. The digest covers what git
    tracks, so trust and runs see the same bytes; one that cannot be
    loaded blocks every tick.
  - Its gates and observers follow the `[hooks]` rules. A gate may leave
    SARIF findings (`SPECCODER_FINDINGS`), shown with the block in Needs
    You and the run.
  - Views: findings, a table, metrics or a document, from a file or a
    command run read-only in the sandbox, on each feature's board or the
    Overview, with **Run again**.
  - Its skills are offered as `/<extension>:<skill>`; its stdio MCP
    servers join the model's tools under the approval rules.
  - A Spec Kit extension's optional hooks are offered at their step of the
    journey; its mandatory hooks run only once it is trusted.
  - Settings › Extensions, a Needs You kind and a `doctor` check.

### Changed

- The sandbox is procage 0.8.0: a planted link can no longer move a Linux
  mount (R-33), a macOS allow rule no longer matches a path's case
  variants (R-37), a run whose child was reaped elsewhere ends its whole
  session (R-23), and on macOS 27 reading a command's output no longer
  hangs on a pipe the violation helper held.
- An MCP server's name is lowercase letters, digits and single `_` inside
  (`-` is no longer accepted): the name a tool reference can carry.

### Removed

- Naming decisions recorded by speccoder 0.2.0: the journal is replaced
  across upgrades, as for any other release.

## [0.14.0] - 2026-11-07

### Added

- **Hooks**: your own commands around a run, declared as
  `[hooks.<name>]` in `speccoder.toml`
  ([Hooks](https://hupe1980.github.io/speccoder/docs/hooks/)).
  - A **gate** (`at = "tick"` or `"pr"`) stops a tick or a pull request
    unless it exits 0. A crash, a timeout or a changed file blocks too.
    It runs in the checks' sandbox, and its words reach you, never the
    model.
  - An **observer** (`on = [...]`) hears `task.ticked` and
    `task.stopped` as CloudEvents, at least once, read back from git: a
    signed webhook (Standard Webhooks) or a command with the event on
    stdin.
  - A hook runs only after you trusted its exact bytes
    (`speccoder hooks trust`; `--trust-hook name=digest` in CI).
  - `speccoder hooks` lists, trusts, tests and delivers them; Settings ›
    Hooks shows them with **Trust…** and **Test**.
  - Needs You shows a blocked tick, or a gate that waits for your trust.
  - `--events` carries `task.ticked` and `task.stopped`.

### Changed

- Built on agentplane 0.60.0.
- Accepting a task by hand passes the tick gates like any tick.

## [0.13.0] - 2026-11-06

### Added

- **Kiro specs** (and cc-sdd's): `speccoder run` in a project with
  `.kiro/specs/<name>/`. Each requirement's acceptance criteria become
  tests before any code; a task is ticked only when the criteria its
  `_Requirements:_` cites pass; a parent is ticked with its last required
  sub-task; optional `[ ]*` tasks are left alone; cc-sdd's `(P)` tasks
  run side by side in parallel lanes; Kiro's own ticks show as ticked
  without evidence. In the app, Spec & Plan shows the
  requirements as a living spec: each criterion with its state and the
  task that turned it. Steering is read as Kiro includes it (`fileMatch`
  and `auto` with their condition stated, `#[[file:…]]` inlined); cc-sdd
  specs whose tasks are not approved are not run
  ([Kiro specs](https://hupe1980.github.io/speccoder/docs/kiro/)).
- **Kiro bugfix specs** run as a bug: one reproduction per Expected
  statement, red on the untouched code, your one confirmation, the
  Unchanged set held, the revert rejected; the verified fix ticks the
  spec's `tasks.md` in its commit. The board shows it as one bug card
  with its stage and next step
  ([Bugfix specs](https://hupe1980.github.io/speccoder/docs/kiro/#bugfix-specs)).

### Changed

- A run stopped by one problem in the spec names it and its fix, instead
  of counting problems.
- An editor's slash menu (ACP) offers the planning commands of the
  project's format: Spec Kit's five, OpenSpec's `/propose`, none for Kiro.
- `speccoder sample` replays a new recording: a Rust word counter whose
  stories' tests are written and frozen before any code, then three tasks
  verified red to green.

### Fixed

- The app's Spec & Plan shows an OpenSpec change's proposal and design,
  not only its task list.
- A new project's plan no longer reads as changed (`NEW-PLAN-CHANGED`)
  when a tool's version check is slow: the versions are shown, not bound.

## [0.12.0] - 2026-11-06

### Added

- The sample's **Take the tour**: five stops on the recorded run (the
  board, a task's tests red then green, its attestation, its evidence
  tour, the report), each lighting one part of the screen with a
  caption; ← → step, `Esc` ends it. A 48-second video (MP4) of it on the new
  [Tour](https://hupe1980.github.io/speccoder/docs/tour/) page, recorded
  by `scripts/record-tour.cjs` from the same tour.
- **A run you can cap**: `speccoder run --cap 2M` (or `'$5'`, at your
  `[model]` prices), or `[budget] cap`. Every model call counts; no task
  starts once it is spent, an attempt ends at what is left, and the stop
  (`RUN-CAP`) gives the command to go on.
- A run starts with its estimate — this project's average per ticked
  task times the tasks left — and its cap; the app shows it under
  **Up next**.
- `report --cost` and the app's Spend name what attempts that were not
  kept cost.

### Fixed

- The app's evidence tour reads the feature's `speccoder/<feature>`
  branch: it found no tick while the work was unmerged.
- The evidence tour says **recorded**, not **signed**, for a statement
  nobody signed.
- The sample no longer asks for a model key it does not need.
- A task's usage now counts the gaming monitor's call.

## [0.11.0] - 2026-11-05

### Changed

- Your package caches (`~/.cargo/registry`, `~/.cache`, `~/.npm`,
  `~/go/pkg/mod`, `~/Library/Caches`, …) are read-only to what a run
  executes: a model's test or build script can no longer plant code in
  your later builds. Tools write what they derive (Go's build cache, uv's
  locks) to the run's private cache; only `prepare` and commands with the
  network fill the shared ones. A denied write there names its fix;
  `doctor` and the approval prompt say so.
- `prepare` unpacks a Rust project's crates (`cargo fetch --locked
  --offline`) before the baseline, since builds now only read the cache.
- agentplane 0.59.0: a run resumed after a person's answer shows only
  what it had not shown, also when the answer lands in another process.

## [0.10.1] - 2026-11-04

### Fixed

- The verifier recomputes a tick's policy hash as the speccoder that made
  the tick did: evidence of an earlier release no longer reads as
  tampered (every tick of 0.9.x failed the 0.10.0 evidence check).

## [0.10.0] - 2026-11-04

### Changed

- Commands the OS sandbox confines run without asking (`[approvals]
  contained = "allow"`, the default; `init` writes it): a probe, a
  shell, the project's own command. The network beyond loopback, git
  that changes the repository, protected paths, MCP and every command
  without an enforced sandbox ask as before. Each is recorded as
  contained: live, in the report, in the signed evidence (**Ran without
  asking**) and on the tick (`Contained: N`). `init`, `new` and
  `doctor` say which applies.
- Autopilot runs contained calls and refuses only what would still ask.

### Fixed

- After an answer at a prompt, the live output goes on from the answered
  call instead of printing the attempt's turns again.
- One word an argument shares with what the model read (`python`, the
  project's name) is no longer called copied, so "for this task" is
  offered again.
- A stop with fix lines prints no `Next:` that contradicts them.
- A test whose run shows Python's invalid-escape warning for its own
  file is refused and asked for again: its string is not what its
  author wrote (`"A \\\| B"`).

## [0.9.8] - 2026-11-04

### Fixed

- A task whose named scenarios stay red offers ruling each one's test
  wrong, beside a nudge; a test that can never pass is named, its
  ruling first with the reason filled in.
- A Python test asserting `\r\n` in output it reads with `text=True`
  is refused and asked for again: text mode turns it into `\n`.

## [0.9.7] - 2026-11-03

### Fixed

- Planning is also told the project's commands, where its code is and
  the language version its manifest requires: a plan extends the
  command's package instead of new top-level ones the command never
  imports.

## [0.9.6] - 2026-11-03

### Changed

- `speccoder new` without `--stack` uses the stack the idea names
  (`a Python CLI`), else asks among the installed ones; without a
  terminal, or with `--yes`, it stops (`NEW-STACK`). A CLI no longer
  defaults to Rust.

### Fixed

- Planning is told the checkout's stack (its manifests and checks): a
  plan no longer leaves the language open and its tasks build in
  another one. Tasks that do are named (`PLAN-OTHER-STACK`).
- Approving the last requirement says what waited for it: the planning
  command, or `speccoder run`.

## [0.9.5] - 2026-11-03

### Changed

- A convergence task about the command line (its title, or a scenario
  it cites) has its own tests run the project's command, as a story's
  oracle does: its author is given the command, and a test that never
  runs it is asked for again.
- A test runs a Python command only through it (the script, `-m pkg`):
  importing its module and calling `main()` in-process no longer counts.

## [0.9.4] - 2026-11-03

### Fixed

- A story is tested through the project's command when a scenario's
  *When* runs it, even if its Independent Test names only the input.
- A check also allows itself narrowed to test paths or names
  (`uv run --locked python -m pytest -q tests/x.py --junitxml=…`):
  its own options kept, no other added.
- A waiting call of a task ticked since no longer holds the feature's
  other tasks: it is withdrawn.
- Withdrawing a call of a run that cannot be unwound closes the run
  instead of failing.
- NOT-DEMONSTRATED never quotes a test runner's banner as its reason.

## [0.9.3] - 2026-11-03

### Fixed

- A task's stop in a feature's run names the task in its `fix:` lines,
  never `<task>`.
- Two Ask conversations started in the same millisecond (two tabs of
  the interface) are two, never one.

## [0.9.2] - 2026-11-03

### Fixed

- A story's acceptance tests are written even when a task wrote a test
  file of that name before the story had them: the test author is given
  a free file per scenario.

## [0.9.1] - 2026-11-03

### Fixed

- `speccoder task rule --tests-wrong` finds a convergence task that is
  only on the feature's branch, as `task show` does.

## [0.9.0] - 2026-11-03

### Added

- When a sandboxed command fails, speccoder says what the sandbox denied
  it: under a failed check's output, in a check that cannot run on the
  untouched code (`CHECK-BROKEN`), in the next attempt's digest and in the
  agent's `run_command` result. On Linux only refused system calls are
  listed; on macOS the list is best effort.

### Changed

- **The sandbox is [procage](https://github.com/hupe1980/procage).** The
  rules are the same, and also: container engines and, on Linux, D-Bus
  and systemd are unreachable even with the network on; everything a
  command starts ends with it; test servers on Unix sockets in the
  workspace work on Linux. Linux needs Landlock (5.13) instead of ABI 3;
  each run says what an older kernel leaves out.
- **One test per scenario.** A convergence task citing a story's scenario
  is judged by that story's oracle (written first when missing), never by
  a second test of its own; when what it cites already holds it stops
  before any model call (`TASK-HOLDS`).
- **Converge reads the oracles first.** Finished stories get their oracle
  run (written when missing); each red scenario becomes a task without
  the model's word, and findings that cite held scenarios or restate a
  done task are dropped, said why.
- **Proven means red→green.** A story whose scenarios no tick turned
  green reads *holds — never seen red*; a red story
  check offers the ruling beside `converge`.
- **Untestable needs a person.** A scenario the test author calls
  untestable stops its story's last task before any model call
  (`STORY-UNTESTABLE`) until `speccoder story accept US2-2 --reason …`,
  committed on the feature's branch.

### Fixed

- A task's own test red only on what the code does not have and the
  task does not add (a module, an attribute of the wrong shape) counted
  as red; it is asked for again, told the runner's line.
- An oracle test that never runs the product's declared command is
  refused; the author is told the commands.
- Held-out and strengthening authors skipped the placeholder, skip and
  import checks; every author's files now pass the same ones.
- A re-asked oracle sealed its held-out tests twice and could keep the
  worse pass; refusals were told as the person's notes.
- `report --cost` left out test-author calls; a tick and a saved attempt
  now count every model call of the run.
- One test file that stopped collecting read as one regression per test.
- A check that cannot run stopped no task once any oracle had a red
  scenario.
- `iter().skip(1)` read as a skipped test; a task's own test file now
  carries the feature's number.
- A gap test's author never saw the tests of tasks on the same
  requirement; an oracle with nothing kept is asked again, its stop naming
  the story.

### Upgrading

- A container engine (Docker, Podman) stays unreachable with
  `[sandbox] network = "on"` or its socket's directory in
  `[sandbox] writable`: a check that starts containers needs
  `[sandbox] mode = "off"`.
- A command with the network on reaches only the Unix sockets in the
  writable paths, as with it off; list a socket's directory in
  `[sandbox] writable` when a command needs it.

## [0.8.4] - 2026-11-02

### Fixed

- A gap test could call code that is not there (a module the task does
  not add, a misspelled class) and stop the task after a whole attempt.
  Its author now sees the code's declarations, such an import is refused
  before anything runs, and a refused test is asked for once more, told
  why.

## [0.8.3] - 2026-11-02

### Added

- **Check a story.** `speccoder story check US3` (or **Check This Story**
  on its card in the spec view) writes a story's oracle when it has none
  and runs it once on the feature's branch: each scenario then reads held
  or not, and a finished story's red ones point to `speccoder converge`.
  For stories ticked before they had an oracle.

### Fixed

- A stop could offer the same command twice, once naming the feature and
  once not.

## [0.8.2] - 2026-11-01

### Fixed

- A stop's own fix lines (*rule its tests wrong*) were replaced by the
  code's defaults before the terminal and the app showed them.
- A stop in a parallel lane lost its code and fix lines (a story's
  checkpoint ruling among them).
- A test that raises *not implemented* (`raise NotImplementedError`,
  `todo!()`, …) was taken as red although nothing can turn it green: it is
  refused like a skipped test.

## [0.8.1] - 2026-11-01

### Added

- **Rule any task's tests wrong.** `speccoder task rule T --tests-wrong
  --reason R` takes a task outside a story (a convergence gap): its own
  test is written again, your words told to every author of its tests,
  the tick records them (`Ruling: tests-wrong`). A stop on that test names
  it (`Own-Test:` on the saved attempt) and offers the ruling in Needs You,
  the inspector, the report and the run's fix lines.
- Every test author sees the project's tests on the code its task or story
  names, and is told not to contradict them.
- Payloads: a saved attempt's `own_test`; a story's `before_oracle`; the
  `rule_scenario` action's `scenario` may be null (the task's own test).

### Fixed

- A story ticked before it had an oracle read *0 of 2 green · no task
  closes it — see `speccoder doctor`*; it reads *ticked before its oracle*.
  A story no task closes points to `speccoder spec tasks`.
- A feature with convergence tasks counted its ticks on the branch but its
  tasks in the checkout (*26 of 25*): both come from the same list.
- The Model's Account read a lane run, or a run whose journal was not on
  this machine, as a silent model: it searches the lanes' journals, and
  says when no journal holds the run.
- The inspector's ruling buttons and long evidence rows were misaligned.

## [0.8.0] - 2026-11-01

### Added

- **The living spec.** Spec & Plan shows each user story as a card with
  its priority and its oracle's progress, and each acceptance scenario as
  Given / When / Then steps with its state and the task that turned it
  green. MUST, SHOULD and MAY stand out.

### Changed

- **One oracle per story** (breaking). A story's acceptance tests are
  written once, before its first code task implements anything, through
  the interface its Independent Test names — a contract per scenario,
  committed on the unit branch (`Oracle: US1`) and frozen; tests you froze
  at review are the oracle instead. Every task of the story is judged by
  the scenarios it turns green (`verified`, `Scenarios:`), or ticks
  `regression_only` `in_progress`; a scenario it turns red fails it. The story's last task
  must leave every scenario green and its held-out tests passing, or stops
  (`STORY-OPEN`) with a ruling per scenario: `speccoder task rule T
  --tests-wrong --scenario US3-2 --reason "…"` writes that scenario's
  tests again. The implementer is told the story's red scenarios and their
  contracts.
- Payloads: `share` (report, run) is replaced by `judged` and `progress`;
  a saved attempt lists its `story_open` scenarios.

### Removed

- Per-task acceptance tests inside a story, the story file grown by
  sections (`Story-File:`), `speccoder task defer` (`Defer-To:`).
- The already-passing bisection: the `regression.bisected` event and
  `implemented_by` on `already_passing`.

### Upgrading

- A tick recorded as `deferred_to_checkpoint` reads as having no reason.
  A verifier older than this release does not know the reasons
  `in_progress` and `regression_unchecked`.

### Fixed

- The **Run with …** menu above the spec was clipped out of sight.
- The sample's board and playback showed none of its recorded ticks: its
  copy fetched only `main`; it now fetches every recorded ref. The sample
  is recorded again, each task turning scenarios of its story's oracle.
- The model's account was empty for models that neither reason aloud nor
  comment beside their calls (GPT-5.4 mini): it now ends with how the
  attempt ended — the final report's summary, or why it stopped.
- A Convergence task was given every scenario of the spec to test, so its
  tests could need other gaps' fixes and never pass. It is judged by the
  scenario it cites (`US3/AC2`, as Spec Kit's converge writes it) and its
  test author sees the phase's other tasks.
- The Ask panel's close button was easy to miss.
- Acceptance tests that never failed on an assertion (taken out as
  broken, not collected, timed out) were still run at green and failed
  every attempt, whatever it did. Green runs only tests that went red or
  already passed.
- An acceptance file that skips or expects a test to fail is refused.
- A task naming a module without its extension (`src/services/parser`)
  saw that very file listed as changed outside its scope.
- An attempt stopped by its budget or a crash recorded no token usage, so
  `report --cost` undercounted it; a saved incomplete attempt's reason
  repeated its outcome instead of the model's words.
- A passing attempt whose tick or commit failed reported `verified`; it
  now stops with its work saved.
- A diff or file listing git could not produce was audited as empty.

## [0.7.2] - 2026-11-01

### Fixed

- Acceptance tests that do not build or collect (a Python section
  repeating `from __future__ import annotations` mid-file) were left in
  place and failed every test of the project for the attempt. They are
  taken out again; a repeated `from __future__` line is left out of a
  story file's new section.

## [0.7.1] - 2026-11-01

### Added

- **Every scenario judged.** In a story of several tasks, code decides
  what judges each one: a task naming its scenarios in its line,
  `(scenarios US3-1)`, is judged by exactly those; the story's checkpoint
  — its last open code task — by every scenario no earlier tick verified,
  together. Ticks record their scenarios with a digest of the wording
  (`Scenarios:`). `report` and the board show each story's scenarios and
  what judges each open task.
- **Judge it at the checkpoint** (`speccoder task defer T018`, Needs You,
  the inspector): a task whose tests need later tasks of its story is
  judged by its regression checks, its scenarios at the story's
  checkpoint (`deferred_to_checkpoint`).
- The test author and the implementer see the story's other tasks.
- Plan checks `PLAN-SCENARIO-UNKNOWN` and `PLAN-STORY-UNJUDGED`; the
  speccoder preset asks each implementing task to name its scenarios.

### Fixed

- A story task's tests could need its later tasks (an entry point, an
  error message): its attempts could never pass.
- An external agent whose call waits for a person was not always told to
  stop its turn (`session/cancel`).

### Upgrading

- Ticks made before this release record no scenarios: their stories'
  checkpoints judge every scenario. A verifier older than this release
  does not know the reasons `story_verified` and `deferred_to_checkpoint`.

## [0.7.0] - 2026-10-31

### Added

- **Ask** (⌘L, `speccoder ask`, the composer's *Just ask*, a question in
  the palette): a read-only conversation about the project. Sources are
  numbered only where speccoder checked the model read them, and open
  where they live. **Stop** (Esc) ends the answer where it is, billed
  only that far. A suggested change is a card you review and confirm,
  never run; what it records names the conversation as its origin. Its
  budget is `[ask]`'s.
- **Add to Ask** (⌘⇧L, or the pill above selected words) from evidence,
  requirements, open questions, Needs You items, trace rows and diffs;
  **New Ask Conversation** (⌥⌘N). In the terminal Ask offers to record
  what it suggests (`[y/N]`); in an editor over ACP, words without a `/`
  are a question.
- **Promotion** (`speccoder spec promote`, Needs You, the task
  inspector): a quick change or bug fix that grew — more files than
  `[ladder] promote_files`, two packages, two failures for different
  reasons, ambiguous words, a change to what judges — is offered as a
  spec of its own, its requirement carried word for word. The earlier
  tick is inherited, never verified.
- **Explore** (`speccoder spec explore`, the composer's *Explore*, *Not
  sure yet? Explore first*): an idea thought through read-only, ending in
  approaches to choose from. Your choice makes a brief with a digest;
  *Start spec from this brief* plans from it word for word, and the spec
  records where it came from.
- `--events` adds `ladder.offered` and `unit.promoted`; `report --cost`
  and Spend show Ask's tokens apart.

### Changed

- An agent's stop must carry evidence speccoder checks: a refused call,
  the spec's exact words, a frozen test or a question. A stop without it
  ("beyond the task's scope") is answered and the attempt goes on.
- Built on agentplane 0.57.0.

### Fixed

- A second quick change recorded before the first was handed off reaches
  its run: the branch takes the checkout's task list, keeping its ticks.
- An expired or missing `aws login` or SSO session on Bedrock stops the
  task with `PROVIDER-REFUSED` and the renewal command, not as a run
  failure after retries.

## [0.6.1] - 2026-10-30

### Changed

- `[model] max_run_tokens` defaults to 500000 (was 200000), enough for
  an attempt's 30 turns.

### Fixed

- `list_files` and `search_code` read `"."` as the workspace instead of
  refusing it (`empty path`): an agent no longer takes the project for
  empty.
- A spent token budget stops the task with `BUDGET-EXHAUSTED` and the
  setting to raise, not `RUN-FAILED` with `Exhausted(Recorded { … })`.
- A change the task or its acceptance tests need outside the task's
  paths (an entry point, a module they import) is in scope and shown to
  the reviewer; the agent no longer stops for it.

## [0.6.0] - 2026-10-30

### Added

- **Shape.** A writing check as you type (no model) and **✦ Shape**,
  which proposes testable words; code marks what it added and dropped,
  and you decide each before the words are used. `speccoder shape`,
  `review edit --shape`.
- **Needs You by what it means:** *Blocked on you* (oldest first), *Ready
  to review* (riskiest evidence first, its reasons as chips), *Working*,
  *Idle* — in the app and `speccoder inbox` (`--json`: `groups`,
  `working`, `idle`, `risk`).
- Approvals of one tool decided together: **Approve N** / **Reject N…**,
  `speccoder task approve T1 T2 …`; each still its own decision.
- A tick made by an external agent carries `Executor: <preset>`.

### Changed

- Notifications only when something blocks work (a call waiting, a task
  that did not pass), named by the task's title. The sidebar and Dock
  badges count only *Blocked on you*.
- A parallel lane or bisection worktree starts with the feature
  worktree's `target/` and Node folders cloned copy-on-write when the
  lockfile is the same (APFS, Btrfs, XFS): a Rust lane's first build went
  from 6.3 s to 0.2 s. `.venv/` is never cloned.
- Built on agentplane 0.56.1.

### Fixed

- An OpenAI model sending its structured answer as two messages no longer
  stops the task with `ACCEPTANCE-UNWRITTEN` (agentplane 0.56.1).
- An author's answer that cannot be used says why, in the provider's
  words, instead of `generation did not succeed: failed`.

### Upgrading

- A finished feature and a stall no longer notify: add `"feature_done"`,
  `"stalled"` to `[ui.notify] on` to keep them.
- `speccoder replay` of a run recorded before this release reports a
  divergence (model-call arguments are written differently).

## [0.5.2] - 2026-10-30

### Fixed

- A Python project's acceptance tests run with its own pytest (the
  check's command, e.g. `uv run python -m pytest`), not `python3 -m
  pytest`, which fails where the system Python has no pytest.
- A failed verdict says what the failing check said first
  (``check `acceptance` failed: No module named pytest``), at the stop
  and in `task show`.

## [0.5.1] - 2026-10-30

### Fixed

- An attempt the model reports as unfinished stops with
  `ATTEMPT-INCOMPLETE` and quotes what the model says is missing, instead
  of `BUDGET-EXHAUSTED` and advice to raise `[budget]`.
- The attempt is told the configured checks' exact commands, so it runs
  them instead of guessing (`pytest`, `python -m pytest`) and reporting
  unfinished work because none ran.

### Upgrading

- `speccoder replay` of a run recorded before this release reports a
  divergence (the attempt's prompt changed).

## [0.5.0] - 2026-10-30

### Added

- **Agents as executors, governed call by call.** `[executor] agent =
  "copilot"` (or `opencode`, `claude`, `codex`, `gemini`; any ACP agent
  with `kind = "acp"` and `argv`) runs the agent over the Agent Client
  Protocol. speccoder puts it into its ask-first mode and decides every
  permission request itself: everything the agent does on its own asks
  you (you can allow its plain reads for the task), and its file and
  terminal calls go through speccoder's protected paths, masking and
  sandbox. A change it makes without asking is reported as *decides
  alone*; a missing sign-in stops with `EXECUTOR-LOGIN` and the agent's
  own login as a step.
- **Pick an agent.** `speccoder run --agent opencode` and the app's Run ▾
  menu for one run; `doctor --agents` and Settings › Executor show each
  agent as installed, signed in and asks first; the live card shows its
  plan and the tally (asked · allowed · waited · refused); a failed task
  offers Try with the next agent.
- **Every task finds its doer.** A task naming only paths in its
  feature's folder is planning work: it may write design documents there,
  never `spec.md`, `tasks.md`, `review.json` or the constitution, and
  ticks `regression_only` (`planning_work`). A `[YOU]` task, or one that
  stopped `BLOCKED`, waits for you; the board and *Before you run* show
  who does what.
- **No stop is a dead end.** A `BLOCKED` stop offers **I did it**,
  **Hint & retry** and **Skip**: one key at a terminal (`d`/`h`/`s`),
  buttons in the app, `task done` / `task hint` on the command line.
- **Run it here.** In the app, a fix that is a speccoder command runs or
  opens its view; your own fix (`npm install`, `git add … && git commit`)
  runs from a card after a yes, in the OS sandbox with network, only as
  speccoder built it. Sign-ins open a terminal. Every error has **Copy**
  (masked) and **Copy Bug Report**; `--copy` at the CLI.

### Changed

- **`[executor] kind = "claude"` and `"codex"` are gone**: write
  `agent = "claude"` / `agent = "codex"`. `kind = "command"` stays.
- A task line's leading `/` (`/specs/001-x/plan.md`) names the
  repository root.

### Fixed

- An acceptance author's command given as one string
  (`["cargo test --test acceptance_us1"]`) was refused, so new projects'
  tasks ticked `regression_only`; it is now that command's words.

### Upgrading

- `speccoder replay` of a run recorded before 0.5.0 reports a divergence
  (model calls are recorded with a different key order); ticks and
  attempts in git are unaffected.

## [0.4.0] - 2026-10-28

### Added

- **Amazon Bedrock as a model provider.** `[model] provider = "bedrock"`
  with a `region`. Credentials come from AWS — a Bedrock API key
  (`AWS_BEARER_TOKEN_BEDROCK`) or an `aws login`/SSO profile — never from
  the file. `init --provider bedrock [--region]` writes
  `global.anthropic.claude-sonnet-5-5`; `doctor` names the source.
- **A run's worktree gets its dependencies.** Before the baseline, a Node
  or uv project is installed in the worktree with the toolchain's locked,
  offline install, once per lockfile and again when an attempt changes it
  (`PREPARE-FAILED` when it cannot; `[worktree] prepare = "off"` skips it).
- **A run's worktree gets the git-ignored files its tests need.**
  `[worktree] include = [".env"]` and an existing `.worktreeinclude` copy
  them from your checkout. Secret-named values in a copied `.env`, and the
  lines of a copied key file, are masked as `[redacted:NAME]` in what the
  model, the journal and the screen receive; a commit never holds a copied
  file, and a diff that adds such a value stops the task
  (`SECRET-IN-DIFF`).

### Changed

- **Built on agentplane 0.55.0.**

### Fixed

- A Node project stopped at the baseline in a run's worktree, which has no
  `node_modules/`; the worktree is now prepared first.
- A uv project's checks ran `.venv/bin/python`, which a worktree never has;
  `init` now writes `uv run --locked --offline python -m pytest …`, and a
  check run through `uv run`, `poetry run` or `uvx` allows exactly itself.
- An empty pytest suite (exit 5) failed the baseline as a broken check; it
  now passes as *no tests yet*, as nextest's `--no-tests=warn` does.

## [0.3.0] - 2026-10-27

### Added

- **Start a project from one line of intent.** `speccoder new` (and **New
  Project** in the app) plans `git init`, the stack's own scaffold (cargo,
  uv + pytest, npm + vitest, go), the format's own init (Spec Kit with the
  speccoder preset, or OpenSpec), `speccoder init --yes` and one commit as
  you. Every command is shown, network steps name the hosts they reach, and
  each runs sandboxed. The run is bound to the plan's digest and resumable;
  `--undo` moves an untouched folder to the Trash or reverts the commit.
- **Plan through**: `speccoder spec specify "…" --through tasks` (and
  `issue start N --through tasks`) runs the format's own skills in order,
  stopping only for open questions and your approval of the spec.
  `feature similar` finds a requirement a description duplicates.
- **The composer and New Feature.** ⌘N suggests the rung — bug fix, quick
  change, feature — from the words, with its reason; the New Feature sheet
  shows the skills that will run, what they write and what they cost.
- **A welcome outside a project**: New Project, Open Project…, Clone from
  GitHub…, Try the Sample, recent projects. `speccoder sample` replays a
  recorded run strictly, without a model key.
- **A test file the runner never collected fails the verdict**
  (`TESTS-NOT-COLLECTED`), decided from the toolchain's rule (Cargo, pytest,
  vitest/jest, Go), the check's JUnit report, or a listing from the check's
  own command (or its `list` command). When speccoder cannot tell, the task
  stops, never ticked (`TESTS-COLLECTION-UNKNOWN`).
- **Every regression-only tick says why** — no story, no scenarios,
  acceptance off, no usable tests, none collected, not red first, or already
  passing (naming the task that implemented it) — in the trailer, the signed
  statement, status, report, the board, the TUI and ACP. A feature with
  mostly regression-only ticks gets one *Little Was Verified* item.
- **Tests go where the runner finds them.** speccoder detects the test
  layout and gives it to the implementer and the test authors; its own
  acceptance tests go to one file per story.
- **Plan checks before the run** (`doctor --feature`, *Before you run*):
  tests named where the runner won't collect them, a story's behaviour in
  Setup or Foundational, tasks that only write tests. `speccoder task
  acceptance-at T --story US` writes a story's acceptance tests at that task.
- **`speccoder preset add`**: a bundled Spec Kit preset whose tasks template
  plans for evidence, installed by `specify preset add`. Spec Kit's scripts
  get the installed `specify`'s Python (`SPECKIT_PYTHON_EXECUTABLE`), which
  has PyYAML; `doctor` warns when there is none.

### Changed

- **Built on agentplane 0.54.0.**
- **One binary.** `speccoder-verify` is now `speccoder attest verify
  --branch` (with `attest tour` and `attest badge`); the evidence Action
  downloads `speccoder`. The check and its payload are unchanged; exit codes
  are speccoder's (`0`, `26` failure, `15` neutral). `--require-signed` is
  on by default with `--branch`.
- **Watch a project while a run works on it.** `status`, `report
  --approvals`, `inbox`, `task show --account` and the app read a running
  journal at once instead of waiting. Only a second writer is refused, at
  once. A run killed before closing its journal leaves it for the next
  writer to repair; the listings say so.
- **OpenAI's words beside its calls are shown** (Responses API), live, in
  waiting calls and in `task show --account`.
- **`speccoder eval` stops on a refused account by the provider's error
  code**, not by words in the message. Not yet recognised: Anthropic's
  "credit balance is too low" (`invalid_request_error`).

### Fixed

- A call that could not be asked about (`--no-prompt`) said only "not a
  configured check or allowed command"; it now names the command and how to
  allow it.
- `review approve --run` and `run` on a feature without tasks said "feature
  done"; now `NO-TASKS` (exit 16) names `speccoder spec tasks`.
- On macOS, `mktemp` failed inside the sandbox, so Spec Kit's scripts could
  fail.
- A planning skill that stopped incomplete gave no reason; it now quotes the
  skill.
- Flags after a description were read as part of it; a description starting
  with `-` goes after `--`.
- Reading a project (`task show --account`, a replay, `doctor`) no longer
  creates a journal or the state directory.
- The test suite no longer writes to your real state directory.

### Upgrading

- A 0.2.0 journal still opens and its runs still list and show. A decision
  recorded under 0.2.0 does not read in this build: the attempt that waited
  on it fails once, saying so, and the next `speccoder run` asks again.
  Ticks and attempt refs in git are untouched.
- Upgrade every speccoder that works on a project together: a 0.2.0
  process holds the journal alone.

## [0.2.0] - 2026-10-26

### Added

- **Bug fixes as their own lane.** `speccoder bug "<what happens>" --expected
  "<what should>"` records the bug where the format keeps them (Spec Kit's
  `bug` extension, else a standing bug unit), writes one reproduction per
  expected behaviour that must fail by an assertion, asks you once to
  confirm it, and ticks the fix only when the reproductions pass, the
  unchanged behaviour still passes, the held-out variants pass and the
  revert is rejected. `cannot_reproduce` and `already_satisfied` never tick.
  `--test` brings your own failing test, `--candidate PATCH|pr:N` judges
  someone else's fix, `--issue N` closes the issue when the fix is verified.
- **Review the oracle.** `speccoder review tests <REQ>` writes a
  requirement's acceptance tests during review: two independent authors,
  disagreements shown as ambiguities, red-checked in the sandbox, a held-out
  set sealed. `speccoder review approve --run ask|autopilot` freezes them and
  starts the run, which reuses them without another author call.
- **Anchored comments.** Comment on spec passages, tests and findings, send
  them as one revision; Undo Revision restores the documents byte for byte.
- **`speccoder-verify` and the `speccoder / evidence` check.** A small
  binary — no model, no network — checks every ticked task of a branch
  against its signed evidence with the maintainer's trust. A GitHub Action
  publishes the result as a check run on the pull request.
- **The evidence tour** of each task — requirement, frozen tests, red, diff,
  green, strength — in the check, the pull request, the app and
  `speccoder-verify tour`. The task-verification predicate is documented,
  with a JSON Schema.
- `speccoder actions [--task T] [--json]`: what can be done now, the list
  every interface offers.
- An asking budget: after `[approvals] budget` prompts (default 12) further
  calls wait together in one Needs You item (`speccoder approvals batch`).
- The model's reasoning summary (Anthropic, OpenAI Responses), shown as its
  account, never as evidence.
- `task restore` and `task drop` for changes a run set aside.
- Setup gaps a run would trip on (an uncommitted lockfile, unignored build
  output) stop it with a one-click fix (`SETUP-INCOMPLETE`, `speccoder fix`).
- The app shows runs started in a terminal, and untracked and ignored files
  in its Files view.
- `cargo binstall speccoder`.

### Changed

- **Approvals cover exactly what you saw** — the file a write reaches, a
  command's exact argv with its directory and program, an MCP tool's
  definition — are checked again when the call runs, and end with their
  run.
- **`[commands] allow` and `[sandbox] network_allow` match exact commands.**
  Prefixes go in `allow_prefix` / `network_allow_prefix` and are saved only
  after a preview of what they would allow (`speccoder config coverage`).
  Always Allow adds exactly one command. An `approvals.json` from 0.1.0 is
  refused; `speccoder doctor` says so.
- A write that removes a test is refused before it happens.
- `speccoder pr` also pushes the held-out tests of the closed tasks and adds
  each task's tour to the description.
- Decisions record the interface they were made in (`terminal`, `web`,
  `acp`).
- A feature's branch takes setup changes (configuration, `.gitignore`,
  lockfiles) from the checkout.
- `error[CHECK-BROKEN]` quotes the check's own error.
- agentplane 0.53.0.

### Fixed

- Needs You, `inbox` and `status` said nothing was waiting when another
  speccoder held the journal or the decisions could not be read; they now
  say the calls are unknown, and why.
- An OpenSpec project without a change was offered no first step.
- With `CARGO_TARGET_DIR` set, every Rust check failed in the sandbox (it may
  not write outside the worktree); checks build in the worktree instead.
- The app refused its own concurrent journal reads.
- `attest verify` reported a missing `cosign` as an untrusted signer.

### Security

- On a case-insensitive volume (macOS) another letter case reached a
  protected file (`Speccoder.toml`, `.CURSOR/…`); protected paths now match
  in any case.
- A write through a symlinked directory could reach a protected file;
  protection is judged on the file a write reaches.
- An approval could reach more than was shown: an Always Allow that widened
  to a prefix, a path grant a symlink carried to another file, an MCP grant
  that outlived a changed tool definition, a task grant that seeded later
  runs.
- Approve and Reject in the app, the dashboard and Needs You decided
  whichever call waited for the task; they now name the call and its
  digest, and a changed call is refused (`CALL-CHANGED`).
- A command whose arguments the model copied from content it read can be
  approved once only.
- Claude Code as the executor got each allowed command as a prefix rule
  (`Bash(cargo test:*)`); it gets the exact command (`Bash(cargo test)`).

## [0.1.0] - 2026-10-25

The first release. speccoder implements GitHub Spec Kit features and
OpenSpec changes task by task, and ticks a task only on evidence the model
cannot produce or edit.

### Added

**Judged by evidence**

- Per task: baseline checks, spec-derived acceptance tests that must fail
  first (red) and pass after (green), the project's checks again, and a
  diff audit for weakened tests, skips and config edits. Verdicts:
  `verified`, `regression_only` or `failed`; a task the model cannot do
  honestly stops as `blocked`.
- Acceptance strength: plausible wrong versions of the change must fail
  the tests; a test that rejects what the spec allows goes to a person.
  Optional held-out tests, mutation testing and a gaming monitor.
- Every tick is a commit with its evidence in trailers and an in-toto
  attestation in git notes (`speccoder attest verify`).
- When the spec changes, ticks proven against the earlier wording say so,
  word by word; `run --converge` re-checks the code against the spec as it
  is and adds tasks for what no longer holds.

**Safe by construction**

- Work on `speccoder/<feature>` in its own worktree, or in place.
- An OS sandbox for every command: Seatbelt on macOS, Landlock and seccomp
  on Linux — writes only to the worktree, no credentials, no network
  beyond loopback, no Unix sockets outside the workspace.
- A policy classifies every tool call before it runs: allowed, sent to a
  person, or denied. Approvals for once, the task or the run, inline, in
  an editor (ACP), in the app or later — each recorded with who decided.
- Every model and tool call journaled by agentplane: a killed run resumes
  without repeating finished calls; any recorded run replays offline.

**The person's work**

- Needs You (`speccoder inbox`): every decision waiting in every feature,
  the most urgent first, each settled in place.
- Spec review (`speccoder review`): approve each requirement's wording or
  request changes; answer open questions in place; reword a requirement;
  see what changed and the spec's history. `[review] required` makes a
  run wait for it.
- Quick changes (`speccoder do "…"`): a story, an approved requirement and
  a task in a standing feature, committed and run like any task.
- The model's account: what the model says beside its calls, live and
  afterwards (`task show --account`), always shown as a claim.

**Interfaces**

- A terminal dashboard for `run` and bare `speccoder`; `--plain`, screen
  reader mode, ASCII and colour themes.
- The app (`speccoder ui`, `--window` for a native window):
  Needs You, Overview, Board, Code, Spec & Plan, Report and
  Settings; a menu bar, a status bar, context menus, a command palette and
  a setup assistant. Local only, on 127.0.0.1 with a per-start token.
- Editors over ACP; MCP servers as tools, pinned by digest.
- `--json` and `--events` on every command with published JSON Schemas;
  every failure carries a stable code and the command that fixes it.

**Spec formats and planning**

- Spec Kit 0.13 to 1.2: its planning skills hosted with speccoder's model
  (`speccoder spec specify|plan|tasks|…`), extension hooks, and a step
  type for Spec Kit workflows (`speccoder workflow install`).
- OpenSpec 1.0 and newer: changes, spec deltas, `openspec archive`
  preflight, `speccoder spec propose|archive`.

**Models and agents**

- Anthropic, OpenAI and any OpenAI-compatible server (Ollama, vLLM, …);
  keys from the environment only. Claude Code, Codex or any command as
  the agent making the attempts, judged the same way.
- Parallel `[P]` tasks in lanes, best-of-n attempts, retries with the
  verifier's facts, token and cost reporting.

**GitHub, without `gh`**

- `speccoder auth login` through speccoder's GitHub App (a short code in
  the browser; keychain storage); `issue start 42` specifies a feature
  from an issue and can comment on it; `pr` opens a draft whose
  description is the evidence.

**Distribution**

- Release archives for macOS (Apple silicon) and Linux (x86_64, aarch64)
  with SHA-256 checksums and build-provenance attestations; a shell installer
  (`--verify-attestation`); a Homebrew tap; the crates on crates.io.
- Documentation at https://hupe1980.github.io/speccoder/.

## [0.0.1] - 2026-10-20

### Added

- Name reservation placeholder for `speccoder` on crates.io.

[Unreleased]: https://github.com/hupe1980/speccoder/compare/v0.21.0...HEAD
[0.21.0]: https://github.com/hupe1980/speccoder/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/hupe1980/speccoder/compare/v0.19.1...v0.20.0
[0.19.1]: https://github.com/hupe1980/speccoder/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/hupe1980/speccoder/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/hupe1980/speccoder/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/hupe1980/speccoder/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/hupe1980/speccoder/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/hupe1980/speccoder/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/hupe1980/speccoder/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/hupe1980/speccoder/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/hupe1980/speccoder/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/hupe1980/speccoder/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/hupe1980/speccoder/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/hupe1980/speccoder/compare/v0.9.8...v0.10.0
[0.9.8]: https://github.com/hupe1980/speccoder/compare/v0.9.7...v0.9.8
[0.9.7]: https://github.com/hupe1980/speccoder/compare/v0.9.6...v0.9.7
[0.9.6]: https://github.com/hupe1980/speccoder/compare/v0.9.5...v0.9.6
[0.9.5]: https://github.com/hupe1980/speccoder/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/hupe1980/speccoder/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/hupe1980/speccoder/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/hupe1980/speccoder/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/hupe1980/speccoder/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/hupe1980/speccoder/compare/v0.8.4...v0.9.0
[0.8.4]: https://github.com/hupe1980/speccoder/compare/v0.8.3...v0.8.4
[0.8.3]: https://github.com/hupe1980/speccoder/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/hupe1980/speccoder/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/hupe1980/speccoder/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/hupe1980/speccoder/compare/v0.7.2...v0.8.0
[0.7.2]: https://github.com/hupe1980/speccoder/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/hupe1980/speccoder/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/hupe1980/speccoder/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/hupe1980/speccoder/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/hupe1980/speccoder/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/hupe1980/speccoder/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/hupe1980/speccoder/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/hupe1980/speccoder/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/hupe1980/speccoder/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/hupe1980/speccoder/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/hupe1980/speccoder/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/hupe1980/speccoder/compare/v0.0.1...v0.1.0
[0.0.1]: https://github.com/hupe1980/speccoder/releases/tag/v0.0.1
