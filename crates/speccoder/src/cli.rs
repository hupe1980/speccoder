//! Command-line arguments.

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

/// A spec format (`--format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SpecFormat {
    /// GitHub Spec Kit.
    Speckit,
    /// OpenSpec.
    Openspec,
    /// Kiro and cc-sdd.
    Kiro,
}

impl From<SpecFormat> for speccoder_core::spec::FormatKind {
    fn from(f: SpecFormat) -> Self {
        match f {
            SpecFormat::Speckit => Self::Speckit,
            SpecFormat::Openspec => Self::Openspec,
            SpecFormat::Kiro => Self::Kiro,
        }
    }
}

/// `--stack` of `speccoder new`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StackArg {
    /// Rust with cargo.
    Rust,
    /// Python with uv and pytest.
    Python,
    /// TypeScript with npm and vitest.
    Node,
    /// Go modules.
    Go,
    /// No scaffold: you add code.
    None,
}

impl From<StackArg> for speccoder_core::new_project::Stack {
    fn from(s: StackArg) -> Self {
        match s {
            StackArg::Rust => Self::Rust,
            StackArg::Python => Self::Python,
            StackArg::Node => Self::Node,
            StackArg::Go => Self::Go,
            StackArg::None => Self::None,
        }
    }
}

/// `--through`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ThroughArg {
    /// The spec only.
    Spec,
    /// The spec and the plan.
    Plan,
    /// The spec, the plan and the tasks.
    Tasks,
    /// Then the format's check of the planning files.
    Analyze,
}

impl From<ThroughArg> for speccoder_core::actions::Through {
    fn from(t: ThroughArg) -> Self {
        match t {
            ThroughArg::Spec => Self::Spec,
            ThroughArg::Plan => Self::Plan,
            ThroughArg::Tasks => Self::Tasks,
            ThroughArg::Analyze => Self::Analyze,
        }
    }
}

/// `--color`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorArg {
    /// A terminal gets colour, unless NO_COLOR says otherwise.
    Auto,
    /// Always, even piped.
    Always,
    /// Never.
    Never,
}

/// Spec-driven coding agent for GitHub Spec Kit, OpenSpec and Kiro projects.
#[derive(Debug, Parser)]
#[command(
    name = "speccoder",
    version,
    about = "Spec-driven coding, decided by evidence",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// The project: a path inside it (default: the current directory).
    #[arg(
        short = 'C',
        long = "project",
        global = true,
        default_value = ".",
        value_name = "PATH"
    )]
    pub project: PathBuf,

    /// The feature: directory name or numeric prefix (an OpenSpec change: its id).
    #[arg(long, visible_alias = "change", global = true, value_name = "NAME")]
    pub feature: Option<String>,

    /// Print each command result as one JSON object on stdout.
    #[arg(long, global = true)]
    pub json: bool,

    /// Stream JSON Lines events on stdout, ending in the result object.
    #[arg(long, global = true, conflicts_with = "json")]
    pub events: bool,

    /// Colour: auto (a terminal, unless NO_COLOR), always or never.
    #[arg(long, global = true, value_enum, default_value_t = ColorArg::Auto, value_name = "WHEN")]
    pub color: ColorArg,

    /// ASCII marks and borders instead of Unicode symbols.
    #[arg(long, global = true)]
    pub ascii: bool,

    /// Labelled plain lines for screen readers: no symbols, no dashboard.
    #[arg(long, global = true)]
    pub screen_reader: bool,

    /// Lines instead of the dashboard: `run` prints its progress, bare
    /// `speccoder` prints the report.
    #[arg(long, global = true)]
    pub plain: bool,

    /// When the command fails, put what went wrong on the clipboard: the
    /// code, the message, the fixes, the docs link, the version (secrets masked).
    #[arg(long, global = true, hide_short_help = true)]
    pub copy: bool,

    /// Print only stops, finishes, resumes and what needs you.
    #[arg(short, long, global = true, conflicts_with = "verbose")]
    pub quiet: bool,

    /// Also print durations, skipped stages and the tails of what failed.
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// The spec format (speckit, openspec, kiro), instead of `[spec] format` or detection.
    /// Rarely needed (the format is detected), so only `--help` lists it.
    #[arg(
        long,
        global = true,
        hide_short_help = true,
        value_enum,
        env = "SPECCODER_FORMAT",
        value_name = "FORMAT"
    )]
    pub format: Option<SpecFormat>,

    /// Trust a hook for this command when its digest is this one (CI):
    /// `name=sha256:…`, as `speccoder hooks` prints it. Repeatable.
    #[arg(
        long,
        global = true,
        hide_short_help = true,
        value_name = "NAME=DIGEST"
    )]
    pub trust_hook: Vec<String>,

    /// Trust an extension for this command when its digest is this one
    /// (CI): `name=sha256:…`, as `speccoder extensions` prints it. Repeatable.
    #[arg(
        long,
        global = true,
        hide_short_help = true,
        value_name = "NAME=DIGEST"
    )]
    pub trust_extension: Vec<String>,

    /// Without a command: the dashboard at a terminal, else the report.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// The subcommands. The daily ones are grouped in the top-level help;
/// the advanced ones are hidden there and listed by `help advanced`.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Set up speccoder here: detect the checks, run them, offer to commit the config.
    Init {
        /// `anthropic`, `openai` or `bedrock` (default: the one whose API key variable is set, else Bedrock when AWS credentials are found).
        #[arg(long)]
        provider: Option<String>,
        /// The model (default: the provider's speccoder default).
        #[arg(long)]
        model: Option<String>,
        /// Bedrock's AWS region (default: AWS_REGION, AWS_DEFAULT_REGION, else the profile's).
        #[arg(long)]
        region: Option<String>,
        /// Replace an existing `speccoder.toml`.
        #[arg(long)]
        force: bool,
        /// Do not run the checks on the untouched code.
        #[arg(long)]
        no_verify: bool,
        /// Ask nothing (and so commit nothing: the fix line says what to commit).
        #[arg(long)]
        yes: bool,
    },
    /// Start a project from one line of intent: the stack's and the spec format's own tools, then `init`, one commit.
    New {
        /// The folder (default: a folder named after the idea, else here).
        path: Option<PathBuf>,
        /// What you are building, in a line (also the first feature's description).
        #[arg(long)]
        idea: Option<String>,
        /// The stack's scaffold (default: the one the idea names, else asked).
        #[arg(long, value_enum)]
        stack: Option<StackArg>,
        /// A Spec Kit extension: a bundled name, a local path or a URL (repeatable).
        #[arg(long, value_name = "NAME|PATH|URL")]
        extension: Vec<String>,
        /// Leave out the speccoder Spec Kit preset (tasks that plan for evidence).
        #[arg(long)]
        no_preset: bool,
        /// Print the plan and its digest; change nothing.
        #[arg(long, conflicts_with = "undo")]
        dry_run: bool,
        /// Run the plan without asking.
        #[arg(long)]
        yes: bool,
        /// Never ask: without --yes, print the plan and stop.
        #[arg(long)]
        no_prompt: bool,
        /// Undo the project speccoder created here: to the Trash, or revert its commit.
        #[arg(long)]
        undo: bool,
    },
    /// Try the sample: a recorded run, replayed strictly — no model, no key, no network.
    Sample {
        /// Replace an existing copy of the sample (your changes to it are discarded).
        #[arg(long)]
        fresh: bool,
        /// With --fresh: replace it without asking.
        #[arg(long)]
        yes: bool,
    },
    /// Which rung a description suggests — bug fix, quick change, feature or a question — and why.
    #[command(hide = true)]
    Suggest {
        /// The description.
        #[arg(required = true)]
        text: Vec<String>,
    },
    /// Fix what in the project's setup stops a run: commit it in your checkout.
    #[command(hide = true)]
    Fix {
        /// Show what it would do, and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Check git, the sandbox, the model key, the spec tools and the config; changes nothing.
    Doctor {
        /// A redacted Markdown bundle to paste into an issue.
        #[arg(long)]
        bug_report: bool,
        /// Every agent that can make attempts: installed, signed in, asks first (installed ones are asked for a session, never a prompt).
        #[arg(long, conflicts_with = "bug_report")]
        agents: bool,
    },
    /// The web interface: the project in your browser (or a window), on 127.0.0.1 only.
    Ui {
        /// The port (default: a free one).
        #[arg(long, default_value_t = 0)]
        port: u16,
        /// Print the address instead of opening the browser.
        #[arg(long)]
        no_open: bool,
        /// Open it in speccoder's own window (on Linux, a build with `--features app`).
        #[arg(long)]
        window: bool,
        /// Open it at a place: `inbox`, `inbox:FEATURE`, `inbox:FEATURE/TASK`.
        #[arg(long, value_name = "PLACE")]
        at: Option<String>,
        /// Open its bug sheet with this text (a stop reported from another project).
        #[arg(long, value_name = "TEXT")]
        bug_from: Option<String>,
    },
    /// Ask about the project — specs, code, runs, evidence: an answer whose sources speccoder checks. Changes nothing.
    Ask {
        /// Your question (default: read from stdin).
        question: Option<String>,
        /// Continue a conversation: its id, or the newest when none is given.
        #[arg(long = "continue", value_name = "ID", num_args = 0..=1, default_missing_value = "")]
        resume: Option<String>,
        /// Give a task as context (`T004`); repeatable.
        #[arg(long, value_name = "TASK")]
        task: Vec<String>,
        /// Give a file, or lines of it, as context (`src/x.rs:10-40`); repeatable.
        #[arg(long, value_name = "PATH[:A-B]")]
        file: Vec<String>,
        /// List the conversations instead.
        #[arg(long, conflicts_with_all = ["question", "resume"])]
        list: bool,
    },
    /// A small change, judged like any other: `do "make the login button blue"` records and runs it.
    Do {
        /// The change, in your words.
        request: String,
        /// When it is done (repeatable): the acceptance scenarios its tests are written from.
        #[arg(long = "check", value_name = "WHEN")]
        checks: Vec<String>,
        /// Record it (a story, a requirement, a task — committed) without running it.
        #[arg(long)]
        no_run: bool,
        /// Never ask inline: approvals stop the run.
        #[arg(long)]
        no_prompt: bool,
    },
    /// A bug, fixed on evidence: `bug "<what happens>" --expected "<what should>"` reproduces it, asks you once, fixes it.
    #[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
    Bug {
        #[command(subcommand)]
        action: Option<BugAction>,
        /// What happens (the symptom), in your words; a symptom that reads
        /// `confirm` or `run` follows `--`.
        symptom: Option<String>,
        /// What should happen instead (repeatable: one per behaviour).
        #[arg(long, value_name = "WORDS")]
        expected: Vec<String>,
        /// What must keep working as it does (repeatable).
        #[arg(long, value_name = "WORDS")]
        unchanged: Vec<String>,
        /// The GitHub issue it comes from (its text is context, never the triad).
        #[arg(long, value_name = "N")]
        issue: Option<u64>,
        /// Your own failing test, one per --expected, in order (naming it confirms it).
        #[arg(long = "test", value_name = "PATH::NAME")]
        tests: Vec<String>,
        /// Someone else's fix to judge: a patch file or `pr:N` (no retries).
        #[arg(long, value_name = "PATCH|pr:N")]
        candidate: Option<String>,
        /// Continue a bug Spec Kit's `bug` extension created (`.specify/bugs/<slug>/`).
        #[arg(long, value_name = "SLUG")]
        slug: Option<String>,
        /// Record it (and commit exactly that) without reproducing it.
        #[arg(long)]
        no_run: bool,
        /// Never ask inline: the reproductions wait for `bug confirm`.
        #[arg(long)]
        no_prompt: bool,
    },
    /// What waits for your decision in every feature, the most urgent first, with the command for each.
    Inbox,
    /// What you can do now in the project: every action the interfaces offer, with its command.
    #[command(hide = true)]
    Actions {
        /// Also the actions of this task (as when an interface has it selected).
        #[arg(long)]
        task: Option<String>,
    },
    /// GitHub: sign in with a short code in your browser, see who speccoder is there, sign out.
    #[command(hide = true)]
    Auth {
        #[command(subcommand)]
        action: Option<AuthAction>,
    },
    /// Review the spec requirement by requirement: approve each wording, or request changes with a comment.
    Review {
        #[command(subcommand)]
        action: Option<ReviewAction>,
    },
    /// Shape rough words into a requirement (or a bug line, a quick change, a note): the proposal, what it added, assumed and dropped, and the writing check. Writes nothing.
    #[command(hide = true)]
    Shape {
        /// Your words (default: read from stdin).
        text: Option<String>,
        /// What it is for.
        #[arg(long, value_enum, default_value_t = ShapeField::Requirement)]
        field: ShapeField,
        /// Read the words from this file.
        #[arg(long, value_name = "FILE", conflicts_with = "text")]
        from: Option<std::path::PathBuf>,
        /// Only the writing check (no model).
        #[arg(long)]
        check: bool,
    },
    /// Can this ship? The definition of done line by line: changelog, docs links and tone, screenshots, versions, CI — each with its fix.
    #[command(hide = true)]
    Done {
        /// Compare with this branch, tag or commit (default: the remote's default branch, else the last release tag).
        #[arg(long)]
        base: Option<String>,
    },
    /// Open a file in your editor at a line (`src/lib.rs:42`); without one, the editors found here and yours.
    #[command(hide = true)]
    Open {
        /// `PATH[:LINE[:COLUMN]]`, relative to the project; with `--feature`, the branch's version from its worktree.
        location: Option<String>,
        /// Make this editor yours (`code`, `cursor`, `zed`, `idea`, …), saved in your settings.
        #[arg(long, conflicts_with = "location")]
        choose: Option<String>,
    },
    /// Will this branch still work when it meets the others? Pairs the feature's branch with each other open branch: conflicting files, and the frozen oracles run on the merged tree.
    #[command(hide = true)]
    Forecast {
        /// Check only these branches (default: every other open branch, newest first, at most 20).
        branches: Vec<String>,
        /// Use the branches as last fetched.
        #[arg(long)]
        no_fetch: bool,
    },
    /// Who works on which story: claims kept on the shared remote. Lists the feature's claims, or claims stories so nobody else starts them.
    #[command(hide = true)]
    Claim {
        /// Stories to claim (`US2`); none lists the claims.
        stories: Vec<String>,
        /// Release them instead.
        #[arg(long)]
        release: bool,
        /// Take over (or with --release, remove) another person's claim.
        #[arg(long)]
        force: bool,
    },
    /// What this project asks of the projects it depends on (`[upstream.<name>]`), where each item stands, and what others ask of it.
    #[command(hide = true)]
    Feedback {
        /// Read the conversation identified in the feedback listing.
        #[arg(long, value_name = "HANDLE")]
        thread: Option<String>,
        /// Read the next page of a conversation.
        #[arg(long, requires = "thread", value_name = "CURSOR")]
        cursor: Option<String>,
        /// Preview a proposed upstream commit against this project's captured check.
        #[arg(long, conflicts_with = "thread", value_name = "HANDLE")]
        recheck: Option<String>,
        /// Run the comparison shown by the preview bearing this input key.
        #[arg(
            long,
            requires = "recheck",
            conflicts_with = "retry",
            value_name = "INPUT_KEY"
        )]
        run: Option<String>,
        /// Retry an interrupted comparison after reviewing the preview.
        #[arg(long, requires = "recheck", value_name = "INPUT_KEY")]
        retry: Option<String>,
    },
    /// The checkout's agent files (instructions, skills, an executor's settings) and your trust in each; agents read only what you trusted.
    #[command(hide = true)]
    Trust {
        /// Trust every waiting file as it is now.
        #[arg(long, conflicts_with = "paths")]
        all: bool,
        /// Trust these files as they are now (repository-relative).
        paths: Vec<String>,
    },
    /// Serve the feedback tools to your coding agent over stdio (MCP), including local cross-project questions and answers.
    #[command(hide = true)]
    Mcp,
    /// Every project you used speccoder in: what waits in each, what runs, what it cost; `forget` one.
    #[command(hide = true)]
    Projects {
        #[command(subcommand)]
        action: Option<ProjectsAction>,
    },
    /// Your hooks: gates that can stop a tick or a pull request, observers that hear ticks and stops; trust and test them.
    #[command(hide = true)]
    Hooks {
        #[command(subcommand)]
        action: Option<HooksAction>,
    },
    /// Extensions: gates, views, skills and MCP servers in a folder you trust by one digest; add, trust and remove them.
    #[command(hide = true)]
    Extensions {
        #[command(subcommand)]
        action: Option<ExtensionsAction>,
    },
    /// GitHub issues: list the open ones; `start 42` specifies a feature from one.
    Issue {
        #[command(subcommand)]
        action: Option<IssueAction>,
    },
    /// Calls waiting for a person, and the decisions made; `batch` decides a run's waiting calls together.
    #[command(hide = true)]
    Approvals {
        #[command(subcommand)]
        action: Option<ApprovalsAction>,
    },
    /// The project's configuration: every key of speccoder.toml, its value and default; set, unset, commit.
    Config {
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
    /// Which feature commands work on: list them, or make one current (`feature 2`, `feature greet`).
    Feature {
        /// A name, a number (`2` is `002-…`), or a part of the name only one feature has;
        /// `similar "…"`: the requirements close to a description.
        query: Option<String>,
        /// With `similar`: the description.
        #[arg(hide = true)]
        text: Vec<String>,
        /// Forget the current feature.
        #[arg(long, conflicts_with = "query")]
        clear: bool,
    },
    /// The format's planning skills: `spec specify "…"`, `spec plan`, … (OpenSpec: propose, explore, archive).
    Spec {
        /// The skill, or `archive`; without it, list the installed skills.
        name: Option<String>,
        /// What the skill is asked ($ARGUMENTS); for `archive`, the change. Flags may
        /// follow it; a description that starts with `-` goes after `--`.
        arguments: Vec<String>,
        /// Never ask inline: questions are left as [NEEDS CLARIFICATION]; approvals stop the run.
        #[arg(long)]
        no_prompt: bool,
        /// archive: confirmed in advance (OpenSpec's checks still run first).
        #[arg(long)]
        yes: bool,
        /// archive: a task ticked without a speccoder verdict that you accept, by ID.
        #[arg(long, value_name = "TASK")]
        allow_unverified: Vec<String>,
        /// Plan on through the format's own skills (spec, plan, tasks, analyze), stopping where you decide.
        #[arg(long, value_enum, value_name = "STEP")]
        through: Option<ThroughArg>,
        /// promote: not now — offered again only when another signal holds.
        #[arg(long)]
        decline: bool,
        /// promote: a conversation to carry (repeatable; default: the ones that suggested it).
        #[arg(long, value_name = "ID")]
        conversation: Vec<String>,
        /// promote: carry no conversation.
        #[arg(long)]
        no_conversation: bool,
        /// explore: host this skill instead of the format's own.
        #[arg(long, value_name = "NAME")]
        skill: Option<String>,
        /// explore: choose approach N right away.
        #[arg(long, value_name = "N")]
        choose: Option<usize>,
        /// explore: a constraint to add when choosing (repeatable).
        #[arg(long, value_name = "TEXT")]
        constraint: Vec<String>,
        /// explore: an open question to add when choosing (repeatable).
        #[arg(long, value_name = "TEXT")]
        question: Vec<String>,
    },
    /// Work through the feature's ready tasks, or one (`--task T005`); resumes where it stopped.
    Run {
        /// One task, e.g. T005; without it, ready tasks run in order until the feature is done.
        #[arg(long)]
        task: Option<String>,
        /// At most this many tasks in a feature run.
        #[arg(long, value_name = "N")]
        max_tasks: Option<usize>,
        /// What this run may spend: tokens (2M, 500k) or dollars ($5, at the `[model]` prices); over `[budget] cap`.
        #[arg(long, value_name = "CAP", value_parser = speccoder_runtime::substrate::run_config::Cap::parse)]
        cap: Option<speccoder_runtime::substrate::run_config::Cap>,
        /// After the last task, converge and work through what it appends, until converged.
        #[arg(long, conflicts_with = "task")]
        converge: bool,
        /// Never ask inline: a call that needs approval stops the attempt (`task approve`).
        #[arg(long)]
        no_prompt: bool,
        /// Run up to N ready `[P]` tasks at once, each in its own worktree, then merge and re-verify.
        #[arg(long, value_name = "N", default_value_t = 1, conflicts_with = "task", value_parser = clap::value_parser!(u8).range(1..=8))]
        parallel: u8,
        /// Run although the feature's checklists have unchecked items (recorded on every commit).
        #[arg(long)]
        ignore_checklists: bool,
        /// With --task: set the task's held attempt aside and write its acceptance tests anew.
        #[arg(long, requires = "task")]
        fresh_acceptance: bool,
        /// Attempt although a check cannot run on the untouched code (it can never judge the task).
        #[arg(long)]
        allow_failing_baseline: bool,
        /// Work in this checkout on branch `speccoder/<feature>` instead of a
        /// worktree (intent may be git-ignored); switches back at the end.
        #[arg(long)]
        in_place: bool,
        /// Let this agent make this run's attempts (copilot, opencode, claude, codex, gemini; native: speccoder's own); speccoder.toml is unchanged.
        #[arg(long, value_name = "AGENT", value_parser = ["native", "copilot", "opencode", "claude", "codex", "gemini"])]
        agent: Option<String>,
        /// With --in-place: leave an interrupted in-place run — save its work
        /// under an attempt ref and switch back to the original branch.
        #[arg(long = "return", requires = "in_place", conflicts_with_all = ["task", "converge", "max_tasks"])]
        return_: bool,
    },
    /// Act on one story: check it — its acceptance tests written (when it has
    /// none) and run on the feature's branch.
    #[command(hide = true)]
    Story {
        #[command(subcommand)]
        action: StoryAction,
    },
    /// Act on one task: approve, reject, accept, skip, nudge, rule or show it.
    Task {
        #[command(subcommand)]
        action: TaskAction,
    },
    /// Every task and the evidence behind its tick (--live, --cost, --approvals, --markdown).
    #[command(group(clap::ArgGroup::new("view").args(["live", "cost", "approvals", "markdown"]).multiple(false)))]
    Report {
        /// What the current (or last) run is doing, from another terminal.
        #[arg(long)]
        live: bool,
        /// Tokens (and money, if `[model]` has prices) per task.
        #[arg(long)]
        cost: bool,
        /// Calls waiting for a person, and the decisions made.
        #[arg(long)]
        approvals: bool,
        /// GitHub-flavoured Markdown (pull requests, CI summaries).
        #[arg(long)]
        markdown: bool,
    },
    /// The speccoder Spec Kit preset: a tasks template that plans for evidence.
    #[command(hide = true)]
    Preset {
        #[command(subcommand)]
        action: PresetAction,
    },
    /// Push `speccoder/<feature>` and open a draft pull request with every task's evidence (asks first).
    Pr {
        /// The git remote to push to.
        #[arg(long, default_value = "origin")]
        remote: String,
        /// The branch the pull request targets (default: the checkout's branch).
        #[arg(long)]
        base: Option<String>,
        /// Push and open without asking.
        #[arg(long, conflicts_with = "dry_run")]
        yes: bool,
        /// Only show the body and the commands; push nothing.
        #[arg(long)]
        dry_run: bool,
        /// Hand off although the full-tier checks failed on the branch (said in the body).
        #[arg(long)]
        force: bool,
    },
    /// Verify signed evidence (the feature's ticks, or a branch's), tour it, badge it, or sign it.
    #[command(hide = true)]
    Attest {
        #[command(subcommand)]
        action: AttestAction,
    },
    /// Help: `help advanced` for the rest, `help <command>` for one.
    Help {
        /// `advanced`, or a command.
        topic: Vec<String>,
    },
    // ── advanced (hidden from the top-level help) ─────────────────────
    /// Run the checks declared in speccoder.toml and report the evidence.
    #[command(hide = true)]
    Verify {
        /// Only checks of this tier.
        #[arg(long, value_enum)]
        tier: Option<TierArg>,
        /// Compare with a result saved from `speccoder --json verify`.
        #[arg(long, value_name = "FILE")]
        against: Option<PathBuf>,
    },
    /// Assess a finished feature against its spec, plan and tasks and append what remains.
    #[command(hide = true)]
    Converge {
        /// In this checkout on `speccoder/<feature>`, as `run --in-place`.
        #[arg(long)]
        in_place: bool,
    },
    /// The project's artifacts and tasks as speccoder reads them (read-only).
    #[command(hide = true)]
    Inspect,
    /// Strictly replay a recorded run from the journal (calls no model).
    #[command(hide = true)]
    Replay {
        /// A run id, as shown in run reports and commit trailers.
        run: String,
    },
    /// Create or reuse the git worktree speccoder works in for a feature.
    #[command(hide = true)]
    Worktree,
    /// Serve the Agent Client Protocol on stdio, for editors (Zed, JetBrains, …).
    #[command(hide = true)]
    Acp,
    /// Install speccoder as a Spec Kit workflow step type, with a workflow that uses it.
    #[command(hide = true)]
    Workflow {
        #[command(subcommand)]
        action: WorkflowAction,
    },
    /// Run the evaluation suite and judge each case with its hidden oracle.
    #[command(hide = true)]
    Eval {
        /// Suite directory (default: ./evals).
        #[arg(default_value = "evals")]
        dir: PathBuf,
        /// Only this case.
        #[arg(long)]
        case: Option<String>,
        /// Keep each case's repository and journal under this directory (for replay).
        #[arg(long, value_name = "DIR")]
        keep: Option<PathBuf>,
        /// Run the suite this many times (results vary between runs).
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u16).range(1..=100))]
        repeat: u16,
        /// Let another agent make the attempts (copilot, opencode, claude, codex, gemini; default: native).
        #[arg(long, value_name = "AGENT", value_parser = ["native", "copilot", "opencode", "claude", "codex", "gemini"])]
        executor: Option<String>,
    },
    /// Public benchmarks as evaluation cases.
    #[command(hide = true)]
    Bench {
        #[command(subcommand)]
        action: BenchAction,
    },
    /// Ask the configured model how it would implement one task (nothing is executed).
    #[command(hide = true)]
    Propose {
        /// Task ID, e.g. T005.
        task: String,
    },
    /// Explain a code speccoder prints (`error[CODE]`, `stopped[CODE]`), offline.
    #[command(hide = true)]
    Explain {
        /// The code, e.g. NEEDS-APPROVAL.
        code: Option<String>,
        /// List every code.
        #[arg(long)]
        list: bool,
    },
    /// The JSON Schema of an output: `result`, `event`, or a payload; without a name, the list.
    #[command(hide = true)]
    Schema {
        /// The schema's name.
        name: Option<String>,
    },
    /// Print a shell completion script.
    #[command(hide = true)]
    Completion {
        /// The shell.
        shell: clap_complete::Shell,
    },
    /// The dashboard: tasks with evidence, the live attempt, the approval queue.
    #[command(hide = true)]
    Tui,
}

/// `speccoder story` verbs.
#[derive(Debug, Subcommand)]
pub enum StoryAction {
    /// Write the story's oracle when it has none, run it once on the
    /// feature's branch, and say which scenarios the code holds.
    Check {
        /// The story, e.g. US3.
        story: String,
    },
    /// Accept a scenario its test author called untestable: the story's
    /// last task no longer waits for it; your reason is committed on the
    /// feature's branch.
    Accept {
        /// The scenario, e.g. US2-2.
        scenario: String,
        /// Why it cannot be tested.
        #[arg(long)]
        reason: String,
    },
}

/// `speccoder task` verbs; the task comes first after the verb.
#[derive(Debug, Subcommand)]
pub enum TaskAction {
    /// Write a story's acceptance tests at this Setup or Foundational task (a decision, not a spec edit).
    AcceptanceAt {
        /// The task, e.g. T003.
        task: String,
        /// The story whose acceptance tests it writes, e.g. US1.
        #[arg(long)]
        story: String,
        /// Take the decision back.
        #[arg(long)]
        revoke: bool,
    },
    /// Approve the call the task stopped for (that object for the rest of the task, by default).
    Approve {
        /// The task, e.g. T005; several decide each one's waiting call on its own.
        #[arg(required_unless_present = "all")]
        tasks: Vec<String>,
        /// One waiting call (of one task), by its id or a prefix of it (`report --approvals`).
        #[arg(long)]
        call: Option<String>,
        /// Every waiting call (of the task, or of the feature), each recorded on its own.
        #[arg(long)]
        all: bool,
        /// How far the approval reaches: this call, the task, or the run.
        #[arg(long, value_enum, default_value_t = ScopeArg::Task)]
        scope: ScopeArg,
        /// A note the attempt is told with the approval.
        #[arg(long)]
        note: Option<String>,
    },
    /// Reject the call the task stopped for; the model is told the reason.
    Reject {
        /// The task, e.g. T005; several decide each one's waiting call on its own.
        #[arg(required_unless_present = "all")]
        tasks: Vec<String>,
        /// One waiting call (of one task), by its id or a prefix of it.
        #[arg(long)]
        call: Option<String>,
        /// Every waiting call (of the task, or of the feature), each recorded on its own.
        #[arg(long)]
        all: bool,
        /// Why — the model reads this.
        #[arg(long)]
        reason: String,
    },
    /// Tick the task on your word (`attested`, never shown as verified).
    Accept {
        /// The task, e.g. T005.
        task: String,
        /// Why it is done.
        #[arg(long)]
        reason: String,
        /// In this checkout on `speccoder/<feature>`, as `run --in-place`.
        #[arg(long)]
        in_place: bool,
    },
    /// I did it: tick a step you took yourself on your word (`attested`).
    Done {
        /// The task, e.g. T019.
        task: String,
        /// Why it is done (default: "I did it").
        #[arg(long)]
        reason: Option<String>,
        /// In this checkout on `speccoder/<feature>`, as `run --in-place`.
        #[arg(long)]
        in_place: bool,
    },
    /// Hint & retry: a note for the task, then a new attempt of it now.
    Hint {
        /// The task, e.g. T019.
        task: String,
        /// The hint (the model reads it).
        note: String,
        /// Never ask; a call needing approval stops the attempt.
        #[arg(long)]
        no_prompt: bool,
        /// In this checkout on `speccoder/<feature>`, as `run --in-place`.
        #[arg(long)]
        in_place: bool,
    },
    /// Skip the task: runs pass it by, and what depends on it stays blocked.
    Skip {
        /// The task, e.g. T005.
        task: String,
        /// Why it is skipped.
        #[arg(long, required_unless_present = "undo")]
        reason: Option<String>,
        /// Take a skip back.
        #[arg(long, conflicts_with = "reason")]
        undo: bool,
    },
    /// Leave a note for the task's next attempts (the model reads it).
    Nudge {
        /// The task, e.g. T005.
        task: String,
        /// The note.
        #[arg(long, required_unless_present = "clear")]
        note: Option<String>,
        /// Remove the task's notes.
        #[arg(long, conflicts_with = "note")]
        clear: bool,
    },
    /// Rule on a task's tests: right (a held alternative is not allowed) or wrong (one scenario of the oracle).
    Rule {
        /// The task, e.g. T005.
        task: String,
        /// The tests are right: the flagged alternative is not what the spec allows.
        #[arg(
            long,
            required_unless_present = "tests_wrong",
            conflicts_with = "tests_wrong"
        )]
        tests_right: bool,
        /// The tests are wrong: the next run writes them again, your reason told to their author.
        #[arg(long)]
        tests_wrong: bool,
        /// The scenario whose oracle tests are wrong, e.g. US3-2 (story tasks only).
        #[arg(long, value_name = "ID", requires = "tests_wrong")]
        scenario: Option<String>,
        /// Why (recorded with the tick).
        #[arg(long)]
        reason: String,
        /// One finding by its id (`permitted-1`); default: every finding held.
        #[arg(long, value_name = "ID")]
        variant: Option<String>,
    },
    /// Keep the changes set aside before the task's run: committed onto the feature's branch as yours.
    Restore {
        /// The task, e.g. T005.
        task: String,
    },
    /// Discard the changes set aside before the task's run.
    Drop {
        /// The task, e.g. T005.
        task: String,
    },
    /// The task's state and the evidence behind it.
    Show {
        /// The task, e.g. T005.
        task: String,
        /// Also the last attempt as one thread: the model's words (claims), its calls, the evidence.
        #[arg(long)]
        thread: bool,
    },
}

/// `speccoder attest` actions.
#[derive(Debug, Subcommand)]
pub enum AttestAction {
    /// Re-check every task's attestation against its commit, signatures
    /// against your trust (exit 26 when one does not hold).
    #[command(
        after_help = "With --branch: exit 0 every tick verifies, 26 one does not, 15 nothing to check (neutral), 1 the branch could not be read."
    )]
    Verify {
        /// A commit or a range (`main..speccoder/001-x`); default: the
        /// feature's task commits. With `--branch`: the head (default `HEAD`).
        rev: Option<String>,
        /// SSH allowed-signers file (default: git's gpg.ssh.allowedSignersFile).
        #[arg(long, value_name = "FILE")]
        allowed_signers: Option<PathBuf>,
        /// The Sigstore certificate identity to expect.
        #[arg(long)]
        certificate_identity: Option<String>,
        /// The Sigstore OIDC issuer to expect.
        #[arg(long)]
        certificate_oidc_issuer: Option<String>,
        /// Fail on unsigned statements too (with `--branch` the default;
        /// `--require-signed=false` accepts them, and says so).
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", value_name = "BOOL")]
        require_signed: Option<bool>,
        /// Check every ticked task of the branch instead, from git objects
        /// only and with your trust only (what the evidence Action runs).
        #[arg(long)]
        branch: bool,
        /// With `--branch`: only the units touched since the merge base
        /// with this revision (default: every unit).
        #[arg(long, value_name = "REV", requires = "branch")]
        base: Option<String>,
        /// With `--branch`: every unit, whatever the base.
        #[arg(long, requires = "branch")]
        all: bool,
        /// With `--branch`: the allowed-signers file read from git at a
        /// revision, `<rev>:<path>` (the base's, never the head's).
        #[arg(
            long,
            value_name = "REV:PATH",
            requires = "branch",
            conflicts_with = "allowed_signers"
        )]
        allowed_signers_rev: Option<String>,
        /// With `--branch`: `regression_only` and `attested` ticks fail too.
        #[arg(long, requires = "branch")]
        require_verified: bool,
        /// With `--branch`: write the check as Markdown to this file.
        #[arg(long, value_name = "FILE", requires = "branch")]
        markdown: Option<PathBuf>,
        /// With `--branch`: write the check-run request bodies
        /// (`{create, updates}`) to this file.
        #[arg(long, value_name = "FILE", requires = "branch")]
        github_check: Option<PathBuf>,
        /// With `--branch`: the check run's name.
        #[arg(long, value_name = "NAME", requires = "branch")]
        check_name: Option<String>,
        /// With `--branch`: publish a neutral outcome as `neutral` (GitHub
        /// counts it as passing); without it, as `failure`.
        #[arg(long, requires = "branch")]
        allow_neutral: bool,
        /// With `--branch`: print workflow-command annotations and append
        /// the check to `$GITHUB_STEP_SUMMARY` (where the check cannot be
        /// published).
        #[arg(long, requires = "branch")]
        github_annotations: bool,
    },
    /// One ticked task's evidence, step by step, from git objects (payload
    /// `evidence_tour`; `--feature` names the unit).
    Tour {
        /// The task ID.
        task: String,
        /// The commit to read (default `HEAD`).
        rev: Option<String>,
        /// With trust, a tour of evidence that does not verify stops at the
        /// requirement; without, it shows what is recorded.
        #[command(flatten)]
        trust: AttestTrust,
    },
    /// The share of ticks with verifying evidence over every unit, as a
    /// badge (an SVG and a shields.io endpoint).
    Badge {
        /// The commit to read (default `HEAD`).
        rev: Option<String>,
        #[command(flatten)]
        trust: AttestTrust,
        /// Unsigned evidence is unverifiable (`--require-signed=false` accepts it).
        #[arg(long, require_equals = true, default_value_t = true, action = clap::ArgAction::Set, value_name = "BOOL")]
        require_signed: bool,
        /// Write the badge as SVG.
        #[arg(long, value_name = "FILE")]
        svg: Option<PathBuf>,
        /// Write the shields.io endpoint JSON.
        #[arg(long, value_name = "FILE")]
        endpoint: Option<PathBuf>,
    },
    /// Sign the unsigned statements of the feature's task commits (for
    /// `[attest] sign_at = "later"`, or a key that was not set up).
    Sign {
        /// A commit or a range; default: the feature's task commits.
        rev: Option<String>,
    },
}

/// The trust of `attest tour` and `attest badge`: the caller's only.
#[derive(Debug, Clone, clap::Args)]
pub struct AttestTrust {
    /// An SSH allowed-signers file on this machine.
    #[arg(long, value_name = "FILE", conflicts_with = "allowed_signers_rev")]
    pub allowed_signers: Option<PathBuf>,
    /// An allowed-signers file read from git at a revision, `<rev>:<path>`
    /// (in CI: the base branch's, never the head's).
    #[arg(long, value_name = "REV:PATH")]
    pub allowed_signers_rev: Option<String>,
    /// The Sigstore certificate identity to trust.
    #[arg(long, requires = "certificate_oidc_issuer")]
    pub certificate_identity: Option<String>,
    /// The Sigstore OIDC issuer to trust.
    #[arg(long, requires = "certificate_identity")]
    pub certificate_oidc_issuer: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum BenchAction {
    /// Turn SWE-bench-format instances into cases for `speccoder eval`.
    Import {
        /// The instances (JSON Lines or a JSON array).
        instances: PathBuf,
        /// One local clone per repository, named owner__name.
        #[arg(long, value_name = "DIR")]
        repos: PathBuf,
        /// The suite directory to write.
        #[arg(long, value_name = "DIR")]
        out: PathBuf,
        /// At most this many instances.
        #[arg(long, value_name = "N")]
        limit: Option<usize>,
        /// The test command, when the dataset has none (default: detected).
        #[arg(long, value_name = "CMD")]
        test_cmd: Option<String>,
    },
}

/// What `speccoder preset` does.
#[derive(Debug, Subcommand)]
pub enum PresetAction {
    /// Install (or update) the bundled preset with `specify preset add --dev` (asks first).
    Add {
        /// Run it without asking.
        #[arg(long)]
        yes: bool,
    },
}

/// `speccoder projects` actions; without one, the list.
#[derive(Debug, Subcommand)]
pub enum ProjectsAction {
    /// Remove a project from the list (its name or folder); nothing of it is touched.
    Forget {
        /// The project.
        project: String,
    },
}

/// `speccoder hooks` actions; without one, the list.
#[derive(Debug, Subcommand)]
pub enum HooksAction {
    /// Trust a hook (every one waiting, without a name) after seeing exactly what it runs; in CI, `--trust-hook name=digest`.
    Trust {
        /// The hook.
        name: Option<String>,
    },
    /// Run a gate alone on the checkout, or send an observer a sample event.
    Test {
        /// The hook.
        name: String,
    },
    /// Deliver what waits for the observers (CI, cron).
    Deliver,
}

/// `speccoder extensions` actions; without one, the list.
#[derive(Debug, Subcommand)]
pub enum ExtensionsAction {
    /// Copy an extension into the project from a folder, or a repository at a full commit (URL@COMMIT); nothing of it runs.
    Add {
        /// The folder, or URL@COMMIT (a full 40-character commit).
        source: String,
    },
    /// Trust an extension after seeing what it contributes and can reach; in CI, `--trust-extension name=digest`.
    Trust {
        /// The extension.
        name: String,
    },
    /// Delete an extension's folder and its trust.
    Remove {
        /// The extension.
        name: String,
    },
}

/// `speccoder auth` actions; without one, `status`.
#[derive(Debug, Subcommand)]
pub enum AuthAction {
    /// Sign in with a short code in your browser; `--with-token` reads a token from stdin.
    Login {
        /// The GitHub host (default: the repository's remote's, else github.com).
        #[arg(long)]
        host: Option<String>,
        /// Read the token from stdin.
        #[arg(long)]
        with_token: bool,
    },
    /// Who speccoder is on the host, and where its token comes from.
    Status {
        /// The GitHub host (default: the repository's remote's, else github.com).
        #[arg(long)]
        host: Option<String>,
    },
    /// Forget the host's token (the keychain's; an environment variable stays yours).
    Logout {
        /// The GitHub host (default: the repository's remote's, else github.com).
        #[arg(long)]
        host: Option<String>,
    },
}

/// `speccoder review` actions; without one, every requirement and its review.
#[derive(Debug, Subcommand)]
pub enum ReviewAction {
    /// Approve requirements on their current wording (none named: every one not yet approved).
    Approve {
        /// `FR-001`, `SC-002`, …
        ids: Vec<String>,
        /// A note kept with the approval.
        #[arg(long)]
        comment: Option<String>,
        /// Approve and Run: approve every decision line, freeze the written tests and start the run, asking (`ask`) or on autopilot.
        #[arg(long, value_enum, conflicts_with_all = ["ids", "comment"])]
        run: Option<RunModeArg>,
        /// Autopilot: a grant id (`speccoder review approve --run autopilot --list-grants`) the run may hold.
        #[arg(long, value_name = "GRANT-ID", requires = "run")]
        grant: Vec<String>,
        /// Autopilot: list the grants offered for this feature, each in full, and approve nothing.
        #[arg(long, requires = "run")]
        list_grants: bool,
    },
    /// The tests the run would use, per requirement (`US1`): write them, reject, ask again, edit, choose a reading.
    Tests {
        /// The requirement, as `speccoder review` lists it under Tests.
        req: String,
        /// Write the tests: independent author calls, compared, red-checked on HEAD, a held-out set sealed.
        #[arg(long, conflicts_with_all = ["reject", "again", "edit", "reading"])]
        write: bool,
        /// Reject a test (needs --reason).
        #[arg(long, value_name = "PATH", conflicts_with_all = ["again", "edit", "reading"])]
        reject: Option<String>,
        /// Why the test is wrong.
        #[arg(long, requires = "reject")]
        reason: Option<String>,
        /// Ask the author for one test again (with --comment).
        #[arg(long, value_name = "PATH", conflicts_with_all = ["edit", "reading"])]
        again: Option<String>,
        /// What it should check instead.
        #[arg(long, requires = "again")]
        comment: Option<String>,
        /// Replace a test's content with a file of yours (with --from), red-checked.
        #[arg(long, value_name = "PATH", requires = "from")]
        edit: Option<String>,
        /// The file with the test's new content.
        #[arg(long, value_name = "FILE", requires = "edit")]
        from: Option<std::path::PathBuf>,
        /// Which reading of an ambiguous scenario is meant: `A` or `B`, then the scenario.
        #[arg(long, num_args = 2, value_names = ["A|B", "SCENARIO"])]
        reading: Option<Vec<String>>,
    },
    /// Comments anchored to the spec, its changes, shown tests and findings; `send` revises in one turn.
    Comments {
        #[command(subcommand)]
        action: Option<CommentsAction>,
    },
    /// Request changes to requirements: the comment says what they should say.
    Request {
        /// `FR-001`, `SC-002`, …
        #[arg(required = true)]
        ids: Vec<String>,
        /// What should change (required).
        #[arg(long, short)]
        comment: String,
    },
    /// Answer an open question (`Q1`): your words replace it where it stands.
    Answer {
        /// `Q1`, `Q2`, … as `speccoder review` lists them.
        question: String,
        /// The answer.
        answer: String,
    },
    /// Reword a requirement yourself; its approval lapses (or `--approve` the new words).
    Edit {
        /// `FR-001`, `SC-002`, …
        id: String,
        /// The new wording (the line keeps its identifier).
        wording: String,
        /// Approve the new wording as you write it.
        #[arg(long)]
        approve: bool,
        /// Treat WORDING as rough words: shape them and show the proposal (nothing is written without `--accept`).
        #[arg(long)]
        shape: bool,
        /// With `--shape`: apply the proposal, if it adds nothing unexplained and drops nothing you wrote.
        #[arg(long, requires = "shape")]
        accept: bool,
    },
    /// Remove the decision on requirements.
    Clear {
        /// `FR-001`, `SC-002`, …
        #[arg(required = true)]
        ids: Vec<String>,
    },
}

/// What shaped words are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ShapeField {
    /// A requirement's wording.
    Requirement,
    /// A new feature's description.
    Feature,
    /// A quick change.
    Quick,
    /// A bug's symptom.
    BugSymptom,
    /// What a bug should do instead.
    BugExpected,
    /// What must keep working.
    BugUnchanged,
    /// An answer to an open question.
    Answer,
    /// A note or hint for the next attempt.
    Note,
}

impl ShapeField {
    /// The field's name for the runtime.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Requirement => "requirement",
            Self::Feature => "feature",
            Self::Quick => "quick",
            Self::BugSymptom => "bug_symptom",
            Self::BugExpected => "bug_expected",
            Self::BugUnchanged => "bug_unchanged",
            Self::Answer => "answer",
            Self::Note => "note",
        }
    }
}

/// How a run started from the review asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum RunModeArg {
    /// Ask on risky calls, inline.
    Ask,
    /// Nothing asks: a call that would is refused for the run and listed.
    Autopilot,
}

/// `speccoder review comments` actions; without one, the tray.
#[derive(Debug, Subcommand)]
pub enum CommentsAction {
    /// Add a comment: on a passage (`--path P --lines 40-42`), a test line (`--test US1:PATH:LINE`) or a finding (`--finding SRC:ID`).
    Add {
        /// A feature document (project-relative).
        #[arg(long, requires = "lines", conflicts_with_all = ["test", "finding"])]
        path: Option<String>,
        /// Its lines: `40` or `40-42`.
        #[arg(long)]
        lines: Option<String>,
        /// A shown test's line: `US1:tests/a.rs:3`.
        #[arg(long, conflicts_with = "finding")]
        test: Option<String>,
        /// A finding: `analyze:A1` or `review:FR-001`.
        #[arg(long)]
        finding: Option<String>,
        /// The comment.
        text: String,
    },
    /// Delete a comment.
    Delete {
        /// `c1`, …
        id: String,
    },
    /// Keep an outdated comment, or keep a revision (`t1`).
    Keep {
        /// `c1` or `t1`.
        id: String,
    },
    /// Send every comment as one revision turn.
    Send,
    /// Undo the last revision: the documents back, byte for byte.
    Undo,
}

/// `speccoder issue` actions.
#[derive(Debug, Subcommand)]
pub enum IssueAction {
    /// The repository's open issues (the default).
    List,
    /// Specify a feature from an issue: its title, text and address become the description.
    Start {
        /// The issue: `42`, `#42` or its address.
        issue: String,
        /// Never ask inline: questions are left as [NEEDS CLARIFICATION].
        #[arg(long)]
        no_prompt: bool,
        /// Comment on the issue that it is being specified (asked at a terminal otherwise).
        #[arg(long, conflicts_with = "no_comment")]
        comment: bool,
        /// Do not comment on the issue.
        #[arg(long)]
        no_comment: bool,
        /// Also assign the issue to you.
        #[arg(long)]
        assign: bool,
        /// Plan on through the format's own skills (spec, plan, tasks, analyze), stopping where you decide.
        #[arg(long, value_enum, value_name = "STEP")]
        through: Option<ThroughArg>,
    },
    /// Comment on an issue that the current feature is being specified from it (once per feature).
    Comment {
        /// The issue: `42`, `#42` or its address.
        issue: String,
        /// Also assign the issue to you.
        #[arg(long)]
        assign: bool,
    },
}

/// `speccoder approvals` actions.
#[derive(Debug, Subcommand)]
pub enum ApprovalsAction {
    /// Decide the calls waiting in a run's batch together, each once:
    /// `approvals batch run-… approve --digest D`.
    Batch {
        /// The run (`speccoder approvals` lists it).
        run: String,
        /// `approve` or `reject`.
        verdict: VerdictArg,
        /// The digest of the list you saw (`speccoder approvals`).
        #[arg(long)]
        digest: String,
        /// Only these calls (default: every listed one).
        #[arg(long = "call")]
        calls: Vec<String>,
        /// A rejection's reason, which the model is told.
        #[arg(long)]
        reason: Option<String>,
        /// Start the run's asking budget again.
        #[arg(long)]
        resume_asking: bool,
    },
}

/// A batch decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum VerdictArg {
    /// Each listed call runs once.
    Approve,
    /// Each listed call is refused, with one reason.
    Reject,
}

/// `speccoder config` actions.
#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// One key's value (or its default), e.g. `config get budget.max_turns`.
    Get {
        /// The dotted key.
        key: String,
    },
    /// Set a key: `config set budget.max_turns 40`, `config set format.argv cargo fmt`,
    /// or JSON (`config set commands.allow '[["cargo","check"]]'`); words starting
    /// with `-` after `--` (`config set checks.lint.argv -- cargo clippy -- -D warnings`).
    /// A prefix list (`commands.allow_prefix`, `sandbox.network_allow_prefix`)
    /// shows what each new prefix would newly allow and is written only once
    /// you confirm (`--yes` without a terminal).
    Set {
        /// The dotted key.
        key: String,
        /// The value: words read by the key's kind, or JSON.
        #[arg(required = true, num_args = 1..)]
        value: Vec<String>,
        /// Confirm a prefix list's preview without being asked.
        #[arg(long)]
        yes: bool,
    },
    /// What a prefix would newly allow, from the project's journal:
    /// `config coverage commands.allow_prefix npm run`.
    Coverage {
        /// `commands.allow_prefix` or `sandbox.network_allow_prefix`.
        key: String,
        /// The prefix's program and arguments.
        #[arg(required = true, num_args = 1.., allow_hyphen_values = true)]
        prefix: Vec<String>,
    },
    /// Remove a key, so its default applies.
    Unset {
        /// The dotted key.
        key: String,
    },
    /// Commit speccoder.toml (alone): speccoder reads committed configuration only.
    Commit,
}

/// `speccoder bug` actions.
#[derive(Debug, Subcommand)]
pub enum BugAction {
    /// Confirm a bug's reproductions (bound to the digest shown), or reject them with a reason.
    Confirm {
        /// The bug, as `<unit>/<task>` (e.g. `007-bugfixes/T003`, `bugs/login-timeout/bug:login-timeout`).
        task: String,
        /// The digest you were shown (asked for at a terminal when left out).
        #[arg(long)]
        digest: Option<String>,
        /// Reject them: the author tries again, told your reason.
        #[arg(long, requires = "reason")]
        reject: bool,
        /// Why (with --reject).
        #[arg(long)]
        reason: Option<String>,
        /// Record the decision without running what follows.
        #[arg(long)]
        no_run: bool,
    },
    /// Keep an already-fixed bug's reproductions as a regression test: committed, the task attested.
    Keep {
        /// The bug, as `<unit>/<task>`.
        task: String,
        /// Why it is kept (recorded with the acceptance).
        #[arg(long)]
        reason: String,
    },
    /// Continue a bug: reproduce it again, or run its confirmed fix.
    Run {
        /// A bug of Spec Kit's `bug` extension, by slug.
        #[arg(long, conflicts_with = "task")]
        slug: Option<String>,
        /// Or `<unit>/<task>`.
        #[arg(long)]
        task: Option<String>,
        /// Never ask inline.
        #[arg(long)]
        no_prompt: bool,
    },
}

/// `speccoder workflow` actions.
#[derive(Debug, Subcommand)]
pub enum WorkflowAction {
    /// Write `.specify/workflows/steps/speccoder/` and `.specify/workflows/speccoder/workflow.yml`
    /// — or, with `--overlay NAME`, an overlay of one of Spec Kit's workflows (`bugfix`).
    Install {
        /// Replace existing files.
        #[arg(long)]
        force: bool,
        /// An overlay instead: `bugfix` replaces the bug workflow's `test` step with speccoder's.
        #[arg(long, value_name = "NAME")]
        overlay: Option<String>,
    },
    /// Remove an overlay `install --overlay` wrote.
    Uninstall {
        /// The overlay (`bugfix`).
        #[arg(long, value_name = "NAME")]
        overlay: String,
    },
}

/// Check tiers.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum TierArg {
    /// Checks run for every task.
    Fast,
    /// Slower checks (linters, audits): once after a run ticks the last task, and by `verify`.
    Full,
}

/// How far an approval reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ScopeArg {
    /// This call only.
    Once,
    /// This call's object (that file, command or tool) for the rest of the task.
    Task,
    /// This call's object for every task of the run.
    Run,
}

impl From<ScopeArg> for speccoder_runtime::approvals::Scope {
    fn from(s: ScopeArg) -> Self {
        match s {
            ScopeArg::Once => Self::Once,
            ScopeArg::Task => Self::Task,
            ScopeArg::Run => Self::Run,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser as _;

    use super::{Cli, Command, ThroughArg};

    #[test]
    fn flags_after_a_description_are_flags() {
        let cli = Cli::try_parse_from([
            "speccoder",
            "spec",
            "specify",
            "count the words",
            "--through",
            "tasks",
            "--no-prompt",
            "--json",
        ])
        .unwrap_or_else(|e| panic!("{e}"));
        assert!(cli.json);
        let Some(Command::Spec {
            arguments,
            no_prompt,
            through,
            ..
        }) = cli.command
        else {
            panic!("not spec")
        };
        assert_eq!(arguments, ["count the words"]);
        assert!(no_prompt);
        assert!(matches!(through, Some(ThroughArg::Tasks)));
    }

    #[test]
    fn a_description_that_starts_with_a_dash_follows_two_dashes() {
        let cli = Cli::try_parse_from(["speccoder", "spec", "specify", "--", "-v means verbose"])
            .unwrap_or_else(|e| panic!("{e}"));
        let Some(Command::Spec { arguments, .. }) = cli.command else {
            panic!("not spec")
        };
        assert_eq!(arguments, ["-v means verbose"]);
    }
}
