//! The web host's one way into the runtime: every entry point it uses,
//! re-exported or delegated without changing a result. A write the host
//! serves goes through [`actions::perform`], like every interface's; a
//! later feature adds read views here as delegates, never a second write
//! path. The layering test holds the host to this module.

use std::path::Path;

pub use crate::RunOptions;

/// The action list and the one dispatcher.
pub mod actions {
    pub use crate::actions::{Dispatch, Interface, Offer, available, list, offered, perform};
}

/// The person's own commands, run for them (a fix speccoder printed), and
/// a terminal at the project.
pub mod person {
    pub use crate::person::{Stream, TIMEOUT, open_terminal, run, sandboxed, shown, speccoder};
}

/// What went wrong, as a block to copy; the setup as a bug report.
pub mod copy {
    pub use crate::copy::block;
    pub use crate::doctor::bug_report;
}

/// Calls waiting for a person, and who answers them.
pub mod approvals {
    pub use crate::approvals::{Answer, Approver, Presentation, Who, list};
}

/// A run's progress, as it happens and as another process left it.
pub mod progress {
    pub use crate::progress::{Event, Progress, read_live};
}

/// Masking secrets in what any process shows or writes.
pub mod secrets {
    pub use crate::secrets::{mask, mask_json, mask_json_out, mask_out, register_project};
}

/// A checkout's agent files and a person's trust in them.
pub mod agent_files {
    pub use crate::agent_files::{Refused, command, report, trust_as_person};
}

/// The person's editor.
pub mod editor {
    pub use crate::editor::{choose, open, report};
}

/// The merge forecast.
pub mod forecast {
    pub use crate::forecast::{Options, last, run};
}

/// Story claims.
pub mod claims {
    pub use crate::claims::{Options, claim, local};
}

/// The definition of done.
pub mod done {
    pub use crate::done::{for_feature, report};
}

/// Feedback between projects.
pub mod feedback {
    pub use crate::feedback::{
        Declared, Prepared, ReplyInput, asked, bind, decide, file_issue, items, ledger, prepared,
        recheck, reply, report, report_item, report_with_check, requests, resolve, thread,
        upstreams, withdraw, word,
    };
}

/// Several projects, one view (spec 097).
pub mod projects {
    pub use crate::projects::{
        MAX_REPORT, Opened, absent, file_report, forget, open, presence_of, present, report_text,
    };

    /// The recent projects rolled up, as `speccoder projects` gives them.
    #[must_use]
    pub fn list(
        state: &std::path::Path,
        here: Option<&std::path::Path>,
    ) -> speccoder_core::CommandResult {
        crate::projects::report(state, here)
    }
}

/// An attempt's thread, and a waiting call's facts.
pub mod thread {
    use speccoder_core::{CommandData, CommandResult, CommandStatus};

    /// The thread of `task`'s attempt `run` (the newest when `None`);
    /// `all`: every row, else the last 200.
    #[must_use]
    pub fn of(
        root: &std::path::Path,
        feature: &str,
        task: &str,
        run: Option<&str>,
        all: bool,
    ) -> CommandResult {
        let Some(state) = crate::worktree::state_dir() else {
            return CommandResult::new("thread", CommandStatus::ConfigError, "no state directory");
        };
        match crate::thread::of(root, &state, feature, task, run, all) {
            Ok(t) => CommandResult::new("thread", CommandStatus::Ok, "")
                .with_data(CommandData::Thread(Box::new(t))),
            Err(e) => CommandResult::new("thread", CommandStatus::NotFound, &e),
        }
    }

    /// The facts of the waiting call `call` of `task` (`feature/task`).
    #[must_use]
    pub fn explain(root: &std::path::Path, task: &str, call: Option<&str>) -> CommandResult {
        let Some(state) = crate::worktree::state_dir() else {
            return CommandResult::new("explain", CommandStatus::ConfigError, "no state directory");
        };
        match crate::thread::explain(root, &state, task, call) {
            Ok(x) => CommandResult::new("explain", CommandStatus::Ok, "")
                .with_data(CommandData::Explanation(Box::new(x))),
            Err(e) => CommandResult::new("explain", CommandStatus::NotFound, &e),
        }
    }

    /// Asks the attempts this process runs to stop before their next call.
    #[must_use]
    pub fn stop(root: &std::path::Path, via: &str) -> Vec<String> {
        crate::substrate::stop_live(None, &crate::approvals::who_in(root), via)
    }
}

/// The project's extensions: what each contributes, and its views.
pub mod extensions {
    use speccoder_core::{CommandData, CommandResult, CommandStatus};

    fn no_state() -> CommandResult {
        CommandResult::new(
            "extensions",
            CommandStatus::ConfigError,
            "no state directory",
        )
    }

    /// Every extension of the project at `root`: what it contributes and
    /// can reach, and its trust.
    #[must_use]
    pub fn list(root: &std::path::Path) -> CommandResult {
        crate::worktree::state_dir().map_or_else(no_state, |state| {
            crate::extensions::report::list_cmd(root, &state)
        })
    }

    /// The views on `feature` (or, with none, on the project), each with its
    /// result for the current inputs.
    #[must_use]
    pub fn views(root: &std::path::Path, feature: Option<&str>) -> CommandResult {
        crate::worktree::state_dir().map_or_else(no_state, |state| {
            let shown = crate::extensions::views::views(root, &state, feature, None);
            CommandResult::new("extensions", CommandStatus::Ok, "")
                .with_data(CommandData::ExtensionViews(Box::new(shown)))
        })
    }
}

/// The project's hooks: the list (trust and test go through actions).
pub mod hooks {
    /// Every hook of the project at `root`, its trust and its recent runs.
    #[must_use]
    pub fn list(root: &std::path::Path) -> speccoder_core::CommandResult {
        match crate::worktree::state_dir() {
            Some(state) => crate::hooks::report::list(root, &state),
            None => speccoder_core::CommandResult::new(
                "hooks",
                speccoder_core::CommandStatus::ConfigError,
                "no state directory",
            ),
        }
    }
}

/// Read views.
pub mod status {
    pub use crate::status::report;
}

/// Shape: a person's words made into a requirement, judged by code; the
/// writing check. Writes nothing.
pub mod shape {
    pub use crate::shape::{FIELDS, findings, judge, shape};
}

/// Ask: a read-only conversation; a turn writes only the Ask plane's
/// journal and the conversation's thread.
pub mod ask {
    pub use crate::ask::chips::{ChipRef, resolve as chip};
    pub use crate::ask::proposal::revalidate as proposal;
    pub use crate::ask::{Request, changed_since, conversations, new_id, stop, thread, turn};
}

/// Explore: an idea's sessions, read; writes are actions.
pub mod explore {
    pub use crate::explore::{list, session};
}

/// The next steps a result names.
pub mod next {
    pub use crate::next::attach;
}

/// The person's review of the spec.
pub mod review {
    /// The comment tray and the last revision turn.
    pub use crate::comments::list as comments;
    pub use crate::review::{readiness, report};
}

/// Planning a new feature: the rung a description suggests, the
/// requirements it is close to (read-only, no model).
pub mod planning {
    pub use crate::planning_chain::{similar_command, similar_to, suggest};
}

/// A new project: its plan (read-only), the idea offered once.
pub mod new_project {
    pub use crate::new_project::{Creation, creation, first_feature, plan, undo_offer};
    pub use speccoder_core::new_project::{NewChoices, Stack, slug};
}

/// What a host outside a project shows.
pub mod welcome {
    pub use crate::welcome::{
        Recent, RecentView, default_parent, folders, forget, is_project, remember, tilde, views,
    };
}

/// The bundled sample.
pub mod sample {
    pub use crate::sample::{available, copy, home, missing_tool};
}

/// Needs You.
pub mod inbox {
    pub use crate::inbox::inbox;
}

/// A bug as speccoder keeps it (read-only; a bug's actions are kinds).
pub mod bug {
    pub use crate::bug::show;
}

/// A task's evidence.
pub mod evidence {
    pub use crate::evidence::{account_of, banner, rows, statements};
}

/// A task's evidence tour (`evidence_tour`), read as recorded.
pub mod tour {
    use std::path::Path;

    use speccoder_core::{CommandData, CommandResult, CommandStatus};

    /// Recorded evidence for one commit displayed in the feature's Code view.
    #[must_use]
    pub fn at_commit(root: &Path, feature: &str, task: &str, commit: &str) -> CommandResult {
        let missing = || {
            CommandResult::new(
                "tour",
                CommandStatus::NotFound,
                "No matching task evidence for this commit.",
            )
        };
        if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return missing();
        }
        let Some(branch) = crate::code::branch_of(root, Some(feature)) else {
            return missing();
        };
        if branch != format!("speccoder/{feature}") {
            return missing();
        }
        let git = crate::git::Git::at(root);
        let Some((base, tip)) = crate::code::pins(&git, &branch) else {
            return missing();
        };
        // Same range as Code. A task may have a newer tick on the same branch.
        if git
            .local_objects(&["merge-base", "--is-ancestor", commit, &tip])
            .is_err()
            || !git
                .local_objects(&["rev-list", "-1", commit, "--not", &base])
                .is_ok_and(|id| id.strip_suffix(b"\n") == Some(commit.as_bytes()))
        {
            return missing();
        }
        let result = read(root, feature, task, commit.to_owned());
        if matches!(result.data(), Some(CommandData::EvidenceTour(t))
            if t.commit.as_deref() == Some(commit) && t.feature == feature && t.task == task)
        {
            result
        } else {
            missing()
        }
    }

    /// The tour of `task` of `feature` (default: the selected feature) on
    /// its `speccoder/<feature>` branch, else at `HEAD`: [`crate::tour::command`] without trust, so it shows what the
    /// statements and the commit say.
    #[must_use]
    pub fn of_task(root: &Path, feature: Option<&str>, task: &str) -> CommandResult {
        let selected = || match crate::inspect(root, None).data() {
            Some(CommandData::Inspect(snap)) => {
                snap.feature.as_ref().map(|f| f.feature.name.clone())
            }
            _ => None,
        };
        let Some(feature) = feature.map(str::to_owned).or_else(selected) else {
            return CommandResult::new(
                "tour",
                CommandStatus::SelectionNeeded,
                "no feature selected",
            );
        };
        // The ticks are on the feature's speccoder branch until it merges.
        let branch = format!("speccoder/{feature}");
        let head = if crate::git::Git::at(root)
            .line(&[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("refs/heads/{branch}"),
            ])
            .is_ok_and(|l| !l.trim().is_empty())
        {
            branch
        } else {
            "HEAD".to_owned()
        };
        read(root, &feature, task, head)
    }

    fn read(root: &Path, feature: &str, task: &str, head: String) -> CommandResult {
        crate::tour::command(
            root,
            feature,
            task,
            &crate::attest::branch::Options {
                head,
                ..crate::attest::branch::Options::default()
            },
            "tour",
        )
    }
}

/// The feature's documents.
pub mod documents {
    pub use crate::documents::{of_feature, render};
}

/// The machine and the project, checked.
pub mod doctor {
    pub use crate::doctor::{agents, run};
}

/// `speccoder.toml`.
pub mod settings {
    /// What a prefix entry would newly allow (`config coverage`).
    pub use crate::approvals::coverage::show as coverage;
    pub use crate::settings::{apply, commit, show};
}

/// Tokens and money.
pub mod controls {
    pub use crate::controls::{SkillCost, cost, skill_cost};
}

/// The code view: the branch's change, its files.
pub mod code {
    pub use crate::behavior::{Request as BehaviorRequest, compare as compare_behavior};
    pub use crate::code::{changes, file, review_delta, tree, worktree_file, worktree_view};
    pub use crate::feedback::recheck_runner::native::{
        Request as NativeRequest, compare as compare_native,
    };
}

/// Setting up a project.
pub mod init {
    pub use crate::init::{commit_written, finish, prepare, preview, root_of};
}

/// The features.
pub mod current {
    pub use crate::current::list;
}

/// The pull request, previewed.
pub mod handoff {
    pub use crate::handoff::{PrOptions, pr};
}

/// Where speccoder keeps its state.
pub mod worktree {
    pub use crate::worktree::state_dir;
}

/// GitHub: sign-in, issues, the branch's pull request.
pub mod github {
    pub use crate::github::{
        Ctx, RepoEntry, description, issue, issues, login_with_token, pr_for, reach, refused, repo,
        repositories, started, status, valid_slug,
    };

    /// Signing in on a device.
    pub mod auth {
        pub use crate::github::auth::{Pending, client_id, start, wait};
    }

    /// GitHub's addresses.
    pub mod http {
        pub use crate::github::http::oauth;
    }
}

/// How the project's format words things, for the page's header.
#[derive(Debug, Clone, Copy)]
pub struct FormatWords {
    /// The format (`Spec Kit`).
    pub name: &'static str,
    /// What it calls a unit of work (`feature`, `change`).
    pub unit: &'static str,
}

/// The words of the format of the project at `root`.
#[must_use]
pub fn format_words(root: &Path) -> FormatWords {
    let format = crate::format::at(root);
    FormatWords {
        name: format.wording().name,
        unit: format.messages().unit,
    }
}

/// The format's planning chain, by installed skill name, for the New
/// Feature sheet: what creates a unit, what leads to the task list, what
/// checks it and what revises a written spec.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PlanningWords {
    /// The creating skill (`speckit-specify`).
    pub creates: Option<String>,
    /// The skills toward the task list after it (`speckit-plan`, `speckit-tasks`).
    pub toward: Vec<String>,
    /// The checking skill (`speckit-analyze`).
    pub checks: Option<String>,
    /// The revising skill (`speckit-clarify`).
    pub revises: Option<String>,
}

/// [`PlanningWords`] of the project at `root`.
#[must_use]
pub fn planning_words(root: &Path) -> PlanningWords {
    let p = crate::format::at(root).planning();
    let full = |s: &str| format!("{}{s}", p.prefix);
    let creates = p.creates.first().map(|c| full(c));
    PlanningWords {
        toward: (p.toward_tasks)(false)
            .iter()
            .map(|s| full(s))
            .filter(|s| Some(s) != creates.as_ref())
            .collect(),
        creates,
        checks: p.checks.map(full),
        revises: p.revises.map(full),
    }
}

/// The installed name of the format's skill that creates a unit, if it has one.
#[must_use]
pub fn create_skill(root: &Path) -> Option<String> {
    let planning = crate::format::at(root).planning();
    planning
        .creates
        .first()
        .map(|c| format!("{}{c}", planning.prefix))
}

/// One commit's patch, if `commit` names a commit (a blob or a tree id
/// from elsewhere in the repository is never shown); empty otherwise.
#[must_use]
pub fn commit_patch(root: &Path, commit: &str) -> String {
    commit_patch_of(root, commit)
}

/// Whether `id` is reached from `HEAD`, a branch or a saved attempt.
fn reachable(git: &crate::git::Git, id: &str) -> bool {
    if git
        .succeeds(&["merge-base", "--is-ancestor", id, "HEAD"])
        .unwrap_or(false)
    {
        return true;
    }
    git.line(&[
        "for-each-ref",
        "--count=1",
        "--format=%(refname)",
        "--contains",
        id,
        "refs/heads",
        "refs/speccoder/attempts",
    ])
    .is_ok_and(|l| !l.trim().is_empty())
}

fn commit_patch_of(root: &Path, commit: &str) -> String {
    let git = crate::git::Git::at(root);
    // `^{commit}` peels or fails.
    let Ok(id) = git.line(&[
        "rev-parse",
        "--verify",
        "-q",
        &format!("{commit}^{{commit}}"),
    ]) else {
        return String::new();
    };
    // Only what a branch, `HEAD` or a saved attempt reaches: a commit the
    // page could only name by its id (a sealed or unreachable object) shows
    // nothing.
    if !reachable(&git, &id) {
        return String::new();
    }
    git.run(&["show", "--no-color", "--patch", "--format=%h %s%n%n%b", &id])
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}
