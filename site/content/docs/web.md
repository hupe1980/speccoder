+++
title = "The web interface"
description = "speccoder ui: the feature, its evidence and the next step in a browser tab or a desktop window, served from your machine with nothing fetched from the network."
weight = 55

[extra]
group = "Use"
+++

```sh
speccoder ui            # the project in your browser
speccoder ui --window   # the same page in a desktop window
```

The window uses the system's WebView on macOS and Windows; on Linux it needs a build with `--features app` (WebKitGTK). When a call needs you, the window asks for attention; the Dock badge counts the decisions waiting.

The page offers exactly what `speccoder actions` lists, through the same dispatcher as the terminal and an editor; every button shows its command on hover.

## What you see

Six views, in the toolbar and on `1`–`6`:

| View | Shows |
|---|---|
| **Needs You** | The start page: what blocks work, what is ready to review (riskiest first), what runs and what is idle |
| **Overview** | Every feature at a glance, and the repository's open GitHub issues |
| **Board** | The feature's tasks in lanes by verdict |
| **Code** | What the feature's branch changed, and its files |
| **Spec & Plan** | The feature's documents, the spec's review and its tests |
| **Report** | Verdicts, requirements and the tasks that prove them, the pull request, spend |

The **journey** (Spec → Plan → Tasks → Commit → Run → Review) sits above a feature's views, with one button for the next step (`n`); a step whose file was never written is struck through. **Before you run** lists what `speccoder doctor` warns about, each with its fix; when a failure would stop the run, the button reads **Run Anyway**.

A project without `speccoder.toml` opens in the **setup assistant**: what was found, the model and its key, the proposed checks, then **Set Up** (what `speccoder init` does), **Commit**, and your first feature. A repository that is not yet a spec project gets **Make it a project**: the [New Project sheet](#new-project) for that folder.

### Needs You

<figure class="shot"><img class="shot-light" src="../../screenshots/inbox-light.webp" alt="Needs You: a call waiting for approval, an open question and requirements to review, across two features" width="1440" height="900" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/inbox-dark.webp" alt="Needs You: a call waiting for approval, an open question and requirements to review, across two features" width="1440" height="900" loading="lazy" decoding="async"></figure>

- **Blocked on you** first: what nothing moves without — calls waiting, questions, rulings, bug stops, tasks that did not pass, steps only you can take — the oldest first. **Ready to review** next: work done or held, the riskiest evidence first, each row's reasons as chips (*3 regression-only*, *1 attested*, *below strength target*, *stale*, *outside scope*, *by an agent*; strong work says *verified*). The kind ("Waiting for Approval", "Rule on the Tests", "Yours to Do") is each row's label.
- **Working** above them: the project's run in progress, in this app or in a terminal, with **Watch**. **Idle** below: features with nothing running and nothing waiting.
- Approvals of one tool can be ticked and decided together: **Approve 3** or **Reject 3…** (one reason, told to each); each is still its own decision on its own exact object.
- A quick change or bug fix that grew is a *Worth a Spec* row naming what was measured: **Start a spec from it** opens the New feature sheet with its requirement and the conversations that suggested it ([promotion](@/docs/running.md#promotion)); **Not now** holds until another signal holds. The task's inspector shows the same offer.
- A task outside a story that failed on its own test names it and offers **These tests are wrong** with a field for why; at a story's checkpoint, one per red scenario. The next run writes them again, your words told to their author. The inspector shows the same offer (*Its own test failed*).
- **Agent Files to Trust**: the checkout's [agent files](@/docs/security.md#agent-files) that are new or changed. **Review…** shows each with its diff; **Trust N Files** trusts exactly what is shown.
- Each row decides in place; **Open** shows it with its evidence (a bug's row opens the [Bug sheet](#bug-sheet)). A disabled button says why on hover.
- The sidebar and Dock badges count only *Blocked on you*; a desktop notification comes when something new lands there. **Quick Change** (`q`) opens a sheet for a [quick change](@/docs/running.md#quick-changes). The terminal's equivalent is `speccoder inbox`.

| Row | Why it waits |
|---|---|
| **Could Not Be Read** | Another speccoder holds the journal — calls may be waiting for you that cannot be listed now. |
| **Waiting for Approval** | A run is paused until you decide. |
| **Confirm a Bug's Reproduction** | It fails on the untouched code by an assertion — does it show the bug? Nothing is fixed before you say so. |
| **Could Not Reproduce** | No test of every expected behaviour failed on an assertion; nothing was fixed. Bring a test, reword, or try again. |
| **Unchanged Does Not Hold** | A statement of what must keep working is not true today. |
| **Reproduction Too Weak** | A fix that only recognises the reproduction's input passes it. |
| **Already Fixed** | Every reproduction passes: keep one as a regression test, or drop it. |
| **Calls Waiting Together** | The run used its approval budget: further calls wait here, decided together — each once. |
| **Rule on the Tests** | The tests reject an alternative the spec may allow. |
| **Suspected Shortcuts** | The monitor saw what looks like gaming the tests. |
| **Little Was Verified** | Most ticks rest on the regression checks alone — why, by reason, and what changes it. |
| **The Spec Changed** | Evidence proves an earlier wording. |
| **Read Two Ways** | Two test authors read a requirement differently — say which reading is meant, or reword it. Approve and Run waits. |
| **Open Questions** | The spec leaves these undecided — answer before it is built on. |
| **Review the Spec** | The result will be judged against these words. |
| **Change Requests** | Revise the spec as you asked, then review it again. |
| **Yours to Do** | A step only you can take — do it, give the agent a hint, or skip it. |
| **Someone Else's Story** | The next task belongs to a story another person [claimed](@/docs/claims.md). Talk to them, or **Take It Over** (after a confirmation: they are not told). |
| **Refused on Autopilot** | Calls the autopilot run would have asked you about were refused, not asked: look at each, and allow one when you run again. |
| **Blocked by a Gate** | Your gate did not let the tick through — its own words say why. Fix that, then run again. |
| **Gates to Trust** | A gate runs only after you trusted exactly what it runs; until then it blocks every tick. |
| **Extensions to Trust** | Nothing of an extension runs before you trusted one digest over every file it holds. |
| **Agent Files to Trust** | What a checkout tells agents can steer them; agents read only the agent files you trusted, as you saw them. |
| **Did Not Pass** | Decide: run again, leave a note, skip or accept. |
| **Changes Set Aside** | Found in the worktree when a run started — keep them on the branch, or let them go. |
| **Plans to Commit** | A run reads committed files only. |
| **Worth a Spec** | Measured, not guessed: it touched more than one requirement's worth. Start a spec from it — its tick is inherited, not verified — or not now. |
| **Asked of This Project** | Another project you depend on is asked for something — take it up, record it as a bug, or decline it. |
| **Feedback Answered** | An upstream proposed a fix or declined your request. |
| **Ready to Hand Off** | Every task is done — review the branch. |

### Projects

<figure class="shot"><img class="shot-light" src="../../screenshots/projects-light.webp" alt="Projects: what waits across three projects, each with Decide in, and every project by where it stands" width="1440" height="900" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/projects-dark.webp" alt="Projects: what waits across three projects, each with Decide in, and every project by where it stands" width="1440" height="900" loading="lazy" decoding="async"></figure>

The project's name at the top of the sidebar opens the **switcher**: your projects with what waits in each (`?` when it could not be read), **All Projects…** (⇧⌘P) and **Open Project…**. **All Projects** groups them by where they stand and merges their Needs You into one list. **Decide in ‹project› ▸** opens that project in its own window or tab, with its own key, at the item; only names, counts and speccoder's own titles cross between projects. Needs You names the other projects where something waits (*Also waiting: api 2*). The terminal's equivalent is `speccoder projects`.

**Feedback between projects**, below them, shows incoming and outgoing requests. Open a conversation to see who owes an answer, ask a question or reply. For an attached frozen consumer test, **Check in app** previews the proposed fix and its execution budget. Both projects can read the resulting receipt. [Feedback guide](@/docs/feedback.md#check-a-proposed-dependency-fix).

A task that stopped because of another project offers **Report to…**: pick the project, say in one line what should happen instead, and the bug is recorded there with this stop as its symptom — one commit of its spec files, nothing run. **Edit There First** opens its bug sheet instead. A project that is running a task is not written to.

### Overview

<figure class="shot"><img class="shot-light" src="../../screenshots/overview-light.webp" alt="Overview: every feature with its progress and next step" width="1440" height="900" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/overview-dark.webp" alt="Overview: every feature with its progress and next step" width="1440" height="900" loading="lazy" decoding="async"></figure>

Per feature: its ring of verdicts, stage, tasks done, requirements proven, spend and calls waiting, *Conflicts with N branches* from its last [merge forecast](@/docs/forecast.md), and *Dana has US2* for each story another person [claimed](@/docs/claims.md); a card opens its board. Below, the open [GitHub issues](@/docs/github.md#a-feature-from-an-issue), each with **Start Feature** (and **Fix as Bug** when labelled `bug`); an issue a spec already names shows that feature and **Comment**. Not signed in, the card offers **Sign In**.

### Board

<figure class="shot"><img class="shot-light" src="../../screenshots/board-light.webp" alt="The board: tasks by verdict, the next step above them" width="1440" height="900" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/board-dark.webp" alt="The board: tasks by verdict, the next step above them" width="1440" height="900" loading="lazy" decoding="async"></figure>

- Lanes: Waiting for You, Running, Ready, Blocked, Verified, Regression Only, Attested, No Evidence, Skipped. A lane folds after five cards.
- A card badges a planning task **📐 Planning** and one that is yours **🙋 Yours** ([who does a task](@/docs/running.md#who-does-a-task)); a ready card has **Run** (not one that is yours); the running card shows its stage; a stale tick says *Spec changed: FR-001*; a task whose test file never ran says *Tests never ran*. A regression-only card says why on hover and to a screen reader. Right-click a card for its actions.
- **Before you run** lists what `speccoder doctor` would warn about, the plan checks included: each with its tasks as buttons and its fix; and, as information, **Who does what**.
- **Extensions**, below the lanes: each trusted [extension](@/docs/extensions.md)'s views of the feature (findings, a table, metrics, a document with its diagrams), when each ran, and **Run again**.

Click a card to open the **inspector**:

- For a task that is yours, the same card as in Needs You: the reason, **I Did It**, **Hint & Retry**, **Skip…**.
- The verdict; for a stale tick, the requirement then and now, word by word.
- **Evidence**: a row per source (acceptance, held-out, checks, diff audit, gaming monitor, mutation, strength, approvals, attestation, attempts), read from the commit's attestation.
- **Tour**: the task's [evidence tour](@/docs/verifier.md#the-evidence-tour); disabled until a commit carries the task's evidence.
- **Changes**: the commit that ticked the task, or the code of a failed or held attempt (**Last Attempt**, never merged).
- **Changes set aside**: **Show Changes**, **Keep on the Branch**, **Discard…** ([changes set aside](@/docs/running.md#changes-set-aside)).
- **Thread**: the attempt as one column, live while it runs and the same after a reload ([the thread](@/docs/running.md#the-thread)). The model's thoughts (their conclusion first) and words are muted — its claims; each call is one line (*Edited src/csv.rs +12 −3*, *Ran cargo test ✓ contained*, *you approved*), its output or diff opening in place; consecutive reads fold into one line (*Read 3 files · searched 1*); the evidence — red → green, the held-out result, the tick or the stop — are the only bold rows. Scrolled up, new rows gather behind **↓ N new**. A call waiting for you sits in place with **Explain**; earlier attempts are one pick away (*attempt 1 · failed*); the box at the foot sends a **Nudge** the next attempt reads (never the running model).
- The task's actions: **Run**, **Nudge**, **Skip**, **Accept**, as they apply.

### Code

<figure class="shot"><img class="shot-light" src="../../screenshots/code-light.webp" alt="Code: the feature branch's commits and diff" width="1440" height="900" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/code-dark.webp" alt="Code: the feature branch's commits and diff" width="1440" height="900" loading="lazy" decoding="async"></figure>

- **Changes**: every commit on the feature's branch since it forked, with its verdict, the files and the diff.
- **Files**: the branch as a folder tree, changed files marked, with a filter. Markdown opens as a preview (Mermaid drawn; raw HTML shown as text), **Source** beside it.
- **Worktree on disk** adds untracked (**U**), modified (**M**) and ignored (dimmed) files. When such a file would stop a run, **Commit …** (or **Fix the Setup**) commits exactly those setup files in your checkout.
- Keys: ↑ ↓ → ← in the tree, typing jumps to a name; ⌘P (Ctrl+P) goes to a file; ⌘F (Ctrl+F) finds in it. A line number links to the line.
- On a task's diff, `+` beside a line adds a comment; **Send N Comments as a Nudge** sends them as one nudge for the task's next attempt.

Select a task commit and choose **Show recorded evidence** to see its requirement, frozen tests and results. The evidence stays bound to that commit when the branch advances.

#### Resume a review

In **Code → Changes → Review checkpoint**, choose **Save current candidate**. After a revision, **Refresh** shows the net edits since that commit, including reversions. **Move checkpoint here** saves your new place. **All changes** shows the whole feature.

The checkpoint belongs to this project, feature and browser tab. It survives a reload. If the branch history or fork point changes, inspect **All changes** before saving a new checkpoint.

#### Replay a frozen test

In **Code → Changes → All changes → Replay a frozen test**, select an approved test and choose **Compare test results**. Code shows the assertion, revisions, execution counts and any failure location.

Both revisions need the same approved top-level `tests/*.rs` file and a committed `Cargo.lock`. The root package must own the standard integration target. Its approved command must run one test. Each build runs offline with dependencies from its own staged tree. Build scripts, procedural macros and Cargo or toolchain overrides yield **Inconclusive**.

#### Try an example

In **Code → Changes → All changes → Try an example**, enter a scenario and a public input. Speccoder runs each revision’s committed `examples/behavior.sh` twice in fresh offline sandboxes. Only the script is staged. It receives the input as `$1`. Compare its exit status and masked output. A timeout, unstable result or unavailable sandbox yields **Inconclusive**.

Choose **Pin this example**, then **Replay pinned example** after a revision to compare the previous and current candidates. The tab keeps one pin until reload. If the scenario changes, review its wording and pin the example again.

### Spec & Plan

<figure class="shot"><img class="shot-light" src="../../screenshots/review-light.webp" alt="Reviewing the spec: an open question and approved requirements" width="1440" height="900" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/review-dark.webp" alt="Reviewing the spec: an open question and approved requirements" width="1440" height="900" loading="lazy" decoding="async"></figure>

- The documents rendered from Markdown (raw HTML never), requirement IDs marked cited or uncited; the side nav holds the outline, a dot per requirement (green: cited; orange: not) and each phase's progress. `[` and `]` step through sections.
- The spec is **alive**: each user story a card with its priority and its oracle's dots (*2 of 3 green*, *proven*, *holds — never seen red*; a story ticked before its oracle offers **Check This Story**); each acceptance scenario its Given / When / Then steps, its ID and its state — the task that turned it green, *open*, *untested* or *no test yet* (hover: what it must hold). MUST, SHOULD and MAY stand out.
- **Review**: [review the spec](@/docs/planning.md#review-the-spec) in place: answer questions (**Write In**), **Approve**, **Edit**, **Request Changes**, **Clear**, **Revise the Spec**; *Since the last commit* with **Commit**.
- **Tests**: [review the tests](@/docs/planning.md#review-the-tests): **Write Tests**, then per test its scenarios, red result, **Reject…**, **Ask Again…**, **Edit**; `Held out: N` (the count only), the strength target, uncovered scenarios. For a requirement read two ways, compare the proposed outcomes and select **Choose A**, **Choose B** or **Reword…**.
- **Approve and Run** opens a sheet: what approving freezes, then **Ask on Risky Calls**, **Autopilot** (the grants it may hold, none ticked) or **Keep Refining** (keys 1–3). It says why it refuses; Autopilot is disabled without the OS sandbox. **▾** approves without a run.

#### Comments

Anchor a comment to a passage (select it, press `c`), a test line (`+`), an open question (**Add to Comments**) or a changed requirement (`+`). The **comment tray** collects them; **Send N Comments** runs one revision limited to those sections, shows each changed section word by word, and offers **Keep** and **Undo Revision** (⌘Z). Semantics: [comments](@/docs/planning.md#comments).

### Report

<figure class="shot"><img class="shot-light" src="../../screenshots/report-light.webp" alt="The report: verdicts, the waiting call and every requirement with the task that proves it" width="1440" height="900" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/report-dark.webp" alt="The report: verdicts, the waiting call and every requirement with the task that proves it" width="1440" height="900" loading="lazy" decoding="async"></figure>

- The verdicts; calls waiting, with **Approve** and **Reject…**; stale ticks with **Re-check Against the Spec** ([when the spec changes](@/docs/evidence.md#when-the-spec-changes)).
- Every requirement with the tasks that prove it, and those no task cites; when tasks.md cites none, **Find the gaps** runs the analysis skill.
- **Pull Request**: its state on GitHub, [the definition of done](@/docs/done.md#at-a-pull-request) on the branch (*2 of 3*, each open line with its fix), and **Open Draft PR** or **Update** after a confirmation of what is pushed where ([its pull request](@/docs/github.md#its-pull-request)). After a stop at the definition of done, **Open Anyway**. Then the [merge forecast](@/docs/forecast.md#in-the-web-app): **Check Open Branches** pairs the branch with every other open branch and runs your oracle on each merge; conflicts and broken scenarios come first, each with **Open in Editor** and how to see it.
- **Spend**: tokens, the cached share, attempts and, with prices set, money.

### The live capsule and the status bar

A running job floats at the bottom of the page (task, stage, time; orange when it needs you). Click it for the stages, tool calls with their decisions, the model's words, tokens and money. Its latest thought opens the task's thread. **Stop** (⌘.) stops the attempt at its next call — the call in flight completes, nothing more is asked of the model — saves it as stopped by you, and starts no further task. A run from a terminal is stopped there (Ctrl-C). When an [external agent](@/docs/integrations.md#external-agents) makes the attempt, it shows the agent, its plan as a checklist and what speccoder decided (*asked · allowed · waited for you · refused* — each count filters the calls), with one warning line when the agent *decides alone*; a failed task ends with **Try with** the next agent. The **status bar** shows the feature, branch, verdicts, approvals, stale ticks, the running task, spend, model, sandbox and decisions waiting.

A run that stops on uncommitted setup shows a card with the fix, its command and undo, and **Commit and Run Again**. A `speccoder run` from a terminal shows as a pill in the status bar (*interrupted*, with **Resume**, when that process died); a run started here meanwhile is refused.

### Ask

**Ask** (⌘L, the toolbar's speech bubble, or a question typed in the palette or the composer) opens a conversation beside the view. It answers from what it reads — files, history, a run's account, a task's evidence, Needs You, the codes — and changes nothing. Its sources are numbered only where speccoder checked the model read them in that turn; a citation to anything else is marked *not read*. Click a source to open it: a file in the code viewer with the lines it cites marked — and *Changed since Ask read it* when the file no longer says what was read — a task's evidence in its inspector, a run's account in place.

The view's subject (the selected task, else the feature) rides along as a chip. **Add to Ask** adds more: select words anywhere and click the **Ask** pill above them, or press ⌘⇧L on a task card, an evidence row, a requirement, an open question, a Needs You item, a trace row or a file in a diff; a task card's menu and the code viewer's **Ask** do the same. Selected words remember where they were selected.

While it answers, **Send** becomes **Stop** (Esc): the answer ends where it is, keeps the words shown and is billed only that far.

A suggested change — a quick change, a bug fix, a nudge, an answer, a new spec — is a card: **Review…** opens a sheet with every word editable and the command it records; only **Confirm** performs it, and what it records names the conversation as its origin. When a quick change or bug fix in context grew, its [promotion](@/docs/running.md#promotion) offer shows above the question field; *Start a spec* carries the conversation along.

Conversations are kept per project: the three most recent in the empty panel, all of them in the list (↑ ↓, ⏎). A stopped, idle or long one goes on in a fresh run carrying its earlier turns word for word — Ask never summarises. Its budget is [`[ask]`](@/docs/configuration.md#ask)'s; Spend shows it on its own line.

### Your editor

Every file, hunk, line number and finding opens in your own editor at its line: the ↗ beside a diff's file or hunk, a line number in a diff, **Open in Editor** in Code, the path of a definition-of-done or extension finding, a file the thread read or edited. A file of the feature opens from its worktree, the branch's version you were looking at; anything else from your checkout. The first time, **Choose Your Editor** lists the editors found on this machine — VS Code, Cursor, Zed, Windsurf, Sublime Text, the JetBrains IDEs — with the one `VISUAL` or `EDITOR` names first; the choice is saved as `[ui] editor` in your settings, and **Settings › Your Editor** changes it. speccoder runs the editor's own launcher with the path and line as arguments, never a shell, and only for a file inside the project. The control is hidden on a phone. In the terminal, `speccoder open src/lib.rs:42` does the same, and a terminal editor (vim, Neovim, Helix) runs there.

### Bug sheet

Opened by **Report a Bug…** (⇧⌘B, `⇧B`), a bug's row in Needs You, or **Fix as Bug** on an issue. It takes the [triad](@/docs/bugs.md#the-triad) (one line per expected behaviour; **Record** needs one) and optionally the issue, your own failing test or a fix to judge; then **Record** or **Record and Reproduce**. The stage strip (Record → Reproduce → Confirm → Unchanged → Fix → Ship) follows the host's state, so a reload resumes; reproductions are confirmed with **Confirm and Fix** or **Reject with Reason**.

## Welcome

`speccoder ui` started outside a project — in a folder that is neither a spec project nor a git repository — shows **Welcome to speccoder**: **New Project** (`N`; ⌘N in the window), **Open Project…** (⌘O), **Clone from GitHub…**, **Try the Sample** (in a build that has it) and the recent projects. A recent project whose folder is gone shows *Folder not found* and **Forget**; one speccoder created in the last day offers **Undo** while nothing else happened there.

The host serves one project, bound once: to the folder you open, or the project you create, clone or try; the page then reloads into it. In a tab, **Open Project…** takes a path with folder suggestions under your home; in the window, File ▸ Open Project… opens the system's folder picker, and the path never passes through the page. A host already serving a project opens another in a window of its own (`speccoder ui -C <path>`). **Clone** lists your repositories through your GitHub sign-in and clones with your git — and your git's credentials, so a private repository needs a credential helper — after one confirmation naming github.com, into an absolute path outside any repository.

### New Project

The sheet asks *What are you building?* first and fills in the rest: where (beside the last project speccoder created, else `~/Workspaces`, else your home; editable), the stack (suggested from the idea and the toolchains installed — one whose tool is missing is disabled with its install hint), the spec format and Spec Kit's preset and extensions. Below, *This will run* lists every command of the plan in order, each *local* or *full network* with the hosts it is expected to reach (not enforced), and whether the commands run sandboxed — the same plan `speccoder new --dry-run` prints ([start a project](@/docs/quickstart.md#start-a-project)). A refusal replaces the list with its code and fix, and **Create** stays disabled.

**Create** (⌘⏎) runs exactly the plan shown; a plan that changed meanwhile is shown again instead. Network steps are confirmed once, inline, naming the hosts they are expected to reach; they get full network access. As the steps run each row shows its state as a glyph and a word and its duration; a failed one shows its exit status and last lines, with **Retry**, **Copy command** and **Undo**. Done, the card shows the checks on the untouched code and the commit, and **Write the first feature**: the New Feature sheet with your idea. A host that was started outside a project switches to the new one, whose first view opens that sheet once.

### Try the sample

A small project and a run of it recorded with a real model, copied into speccoder's state directory and replayed strictly: no model is called, no key or network is needed. A banner names the recording (its date and model); **Take the tour** (`Space`) walks five stops of the run — the board, a task's tests red then green, its attestation, its evidence tour, the report — each lighting one part of the screen with a caption; it plays at a reading pace, ← → step, `Esc` ends it, `End` skips to the end, and a click elsewhere pauses it ([the tour](@/docs/tour.md)). A recording this build cannot reproduce is said so in the banner, and nothing is played. At the end: **Start your own**, **Run the checks yourself** (the sample's own checks, offline in its copy; disabled with the install hint when cargo is missing), **Close the sample**. The sample is not added to your recent projects.

## New… and New Feature

**New…** (⌘N in the window, `N` in a tab, the toolbar's **+**) opens the composer: one field — *Describe a change, a bug, a feature, or a question* — and the rungs beside it: **Bug fix**, **Quick change**, **Feature**, **Explore**, **Just ask**. The host suggests one from the words alone — words that weigh approaches (*should we*, *which is better*, *options for*) suggest Explore; a wrong result of existing behaviour, a question, two or more capabilities or a long description, else a quick change — and says why; ⏎ takes it, ↑ ↓ move, ⌃⏎ bug fix, ⌥⏎ quick change, ⇧⏎ feature, ⌘⏎ ask. Taking a rung opens its own sheet with your text; the footer shows the command (`speccoder bug "…"`, `speccoder do "…"`, `speccoder spec specify "…"`). *Just ask* opens the [Ask panel](#ask) with your question.

The **New Feature** sheet opens from the composer, the sidebar's **+**, the Overview, the palette, File ▸ New Feature…, **Start Feature** on a GitHub issue (its origin recorded) and the setup assistant. It shows the description, *Plan it* (*spec only*, *spec → plan → tasks*, *… → analyze* where the format has a check), the skills that will run, the folder they write, what they cost in your earlier runs, and the exact command. **Start** (⌘⏎) runs [plan through](@/docs/planning.md#plan-through); without a model key or while a job runs it is disabled and says so.

A requirement of another feature close to the description offers **Extend 003 instead**: that feature becomes current and your description a comment on its requirement. *Not sure yet? Explore first* opens [Explore](@/docs/planning.md#explore-an-idea-first); a brief started from it shows read-only. Under every description you write, the writing check shows what cannot be tested yet, and **✦ Shape** offers [help with the words](@/docs/planning.md#shape-help-with-the-words).

Spec & Plan then follows the new unit as its skill writes it. Above the document a **readiness strip** counts what its oracle will be made of — requirements, scenarios, open questions, requirements no scenario covers (*can't be tested*) — each a link; changes are announced politely. Where plan through stopped, a card says what you decide: **Approve and plan** (⌘⏎; the requirements shown are approved on that wording — changed meanwhile, the card says *The spec changed — review again*), **Retry this step**, or **Commit the planning files** and **Review the tests** when done.

## Settings

The gear (`,`) opens `speccoder.toml` as a page: each key with its default and meaning, checks and MCP servers as tables. **Save** writes the file only when it parses, keeping its comments, then offers **Commit** for `speccoder.toml` alone. Prefix lists are saved separately, from their coverage preview (**Preview…**, **Save Prefix**, **Coverage**; see [prefix lists](@/docs/configuration.md#prefix-lists)). **Executor** shows each agent with *installed*, *signed in* and *asks first* and the one step a missing tick needs; **Use** writes `[executor] agent`. The Run button's **▾** picks an agent for the runs started here (remembered in this browser), without changing the file. **Extensions** lists each [extension](@/docs/extensions.md): what it contributes and can reach, its trust, and for a changed one what widened first; **Trust…** shows exactly that before you decide. **Hooks** lists your hooks and the checkout's agent files, each with its trust.

## When a run needs you

A call that needs a person opens as a sheet with what the [inline prompt](@/docs/approvals.md#inline) shows and the same keys: **Allow Once** `y`, **Allow for Task** `t`, **Allow for Run** `r`, **Always Allow…** `a` (when offered; commit the change in Settings), **Don't Allow…** `n` (with a reason), **Stop Task** `s`, **Explain** `e` or `?`. Explain — also on Needs You's approval card and the thread's waiting row — shows the facts speccoder holds, without asking a model: the program and its path, the hosts and outside paths its arguments name, the network it would get, the rule that asks, where its arguments came from, the model's last words before it asked (marked as its own), and the task and its story's scenarios. **Ask About This Call** opens [Ask](#ask) with the call attached; Ask explains, cites what it read and never recommends a decision. The call keeps waiting. A choice not offered for this call is disabled and says why. Questions from planning skills are answered in the same sheet. The decision is recorded with your name and `via web`. In another tab the title turns to *● Needs you*; with **Notify me** allowed, a desktop notification calls you back.

## Keys

| Key | Does |
|---|---|
| `1` … `6` (⌘1 … ⌘6 in the window) | The views |
| `n` | The next step |
| `N` (⌘N in the window) | New…: the composer (in the welcome: New Project) |
| `q` / `⇧B` | A quick change / report a bug |
| ⌘⏎ | A sheet's primary button: Start, Create, Approve and plan |
| `?` | Every key |
| `,` | Settings |
| ⌘K / Ctrl+K | The palette: every action, filtered as you type |
| ⌘L / ⇧⌘L | Ask / add the selection, the focused row or the selected task to Ask |
| ⇧⌘T / ⇧⌘↵ | Write Tests / send the comments |
| `Esc` | Close the task |

In `speccoder ui --window`, the menus (speccoder, File, Edit, View, Run, Review, Window, Help) offer the same actions as the buttons — File has New…, New Feature…, Quick Change…, Report a Bug…, Start from a GitHub Issue…, New Project…, Open Project… and Try the Sample — saying why when one cannot run now, with these shortcuts: New… ⌘N, Open Project… ⌘O, Quick Change ⇧⌘N, Report a Bug ⇧⌘B, Settings ⌘,, Toggle Sidebar ⌥⌘S, Toggle Status Bar ⌥⌘B, Actions ⌘K, Ask ⌘L, New Ask Conversation ⌥⌘N, Add to Ask ⇧⌘L, Run the Feature ⌘R, Run the Selected Task ⇧⌘R, Show the Selected Task's Evidence ⌘I, Stop ⌘., Needs You ⇧⌘I, Review the Spec ⌥⌘R, Write Tests ⇧⌘T, Send Comments ⇧⌘↵. **Help** opens the documentation, the quickstart, the app's page, the error codes and a new issue in your browser.

An action that leaves your machine (a push, a pull request, an issue comment) first shows what it would do and waits for your yes. The page follows the system's light or dark, increased-contrast and reduced-motion settings. The address follows what you look at (`?view=code&mode=files&file=src/lib.rs&line=42`, `?task=T003`), so reload, Back and bookmarks work while the host runs.

## Fixes and what went wrong

A fix line or next step that is a speccoder command runs here or opens its view: `doctor` and `explain CODE` in a sheet, `report`, the waiting calls, Settings. Nothing speccoder can do is only copied.

A fix that is your own command (`npm install`, `uv sync`, `git add … && git commit …`) opens a card: what runs, the folder, and how — as you, sandboxed with the network on, writing only to the project and the package caches; or unsandboxed, saying why. **Run** (Enter copies) streams its output, links and sign-in codes clickable; **Cancel** stops it and everything it started; ten minutes at most. Afterwards the stop that offered it is checked again. One of speccoder's own commands runs as speccoder, shown like any run.

A command that asks questions as it runs (`copilot login`, `gh auth login`, `aws sso login`) gets **Open Terminal Here** in the window and **Copy** in a tab. `export NAME=…` cannot run here — it must be set where speccoder starts — so the card says so and links Settings › Model.

Every error — a toast, a stop or remedy card, a doctor row, a failed command — has **Copy**: one plain-text block (`error[CODE]: message`, each fix, the docs link, version · OS · run), masked values kept masked. **Copy Bug Report** (the doctor sheet, the palette) copies `speccoder doctor --bug-report`.

## Safety

- The host listens on 127.0.0.1 only, with a random key per start.
- The key reaches the page once, in the address's fragment (which a browser never sends); the page removes it from the address bar. API requests carry it in a header, never in a URL.
- Requests naming another host are refused (DNS rebinding), and so are changes from another origin.
- The page loads from and sends to this host only, cannot be framed, and is never cached.
- The host runs only commands it issued as fixes — built as exact argvs, or one of speccoder's constant fix lines — signed for this project with a key the page never sees; it refuses any other (changed, composed in the page, taken from a model's words, or a sign-in that needs a terminal).
- Opening a file in [your editor](#your-editor) runs only your chosen window editor's launcher, with a project-relative path the host checks inside the project and passes as one argument, never through a shell; the page never sees an absolute path.
- The interface is built into the binary; nothing is fetched from the network. The window navigates nowhere else.

Do not share the printed address: it holds the key.

## Options

| Flag | Does |
|---|---|
| `--port N` | Listen on `N` (default: a free port) |
| `--no-open` | Print the address, open nothing |
| `--window` | A desktop window instead of the browser |

`speccoder --json ui --no-open` prints one result once the host listens (payload `ui`: `url`, `port`, `root`) and keeps serving. `ctrl-c` stops the host and any job in it; the interrupted attempt resumes with the next `speccoder run`.
