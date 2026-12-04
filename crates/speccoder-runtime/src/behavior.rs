//! An exploratory observation of one public input on two pinned standalone commands.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::git::Git;
use crate::sandbox::{self, Config, Mode, Network, Runner};
use crate::verify::process::Invocation;

const SCRIPT: &str = "examples/behavior.sh";
const FILE_CAP: usize = 64 * 1024;
const OUTPUT_CAP: usize = 8 * 1024;

/// Expected Code revisions and the reviewer's public example.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Feature name selected in Code.
    pub feature: Option<String>,
    /// Expected merge base.
    pub base: String,
    /// Expected feature tip.
    pub tip: String,
    /// Public scenario label.
    pub scenario: String,
    /// Literal first argument, which may be empty.
    pub input: String,
}

/// Observable process behavior, after the usual output masking.
#[derive(Debug, PartialEq, Eq, Serialize)]
struct Output {
    status: i32,
    stdout: String,
    stderr: String,
}

#[derive(Serialize)]
struct Arm {
    commit: String,
    blob: String,
    output: Output,
}

/// Two stable observations. Equality is scoped to the supplied input.
#[derive(Serialize)]
pub struct Comparison {
    same: bool,
    stale: bool,
    base: Arm,
    candidate: Arm,
}

/// What Code can learn from the fixed Git entries before running an example.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Readiness {
    /// Both revisions have a supported program.
    Ready {
        /// The exact program bytes are identical on both revisions.
        same_script: bool,
    },
    /// At least one revision has no usable program.
    Unavailable {
        /// Names the affected revision and required change.
        reason: String,
    },
}

fn program_id(git: &Git, commit: &str) -> Result<String, String> {
    let entry = git
        .local_objects(&["ls-tree", "-l", "-z", commit, "--", SCRIPT])
        .map_err(|_| format!("Could not inspect {SCRIPT}."))?;
    if entry.is_empty() {
        return Err(format!("{SCRIPT} is missing."));
    }
    let header = entry.split(|c| *c == b'\t').next().unwrap_or_default();
    let mut fields = std::str::from_utf8(header)
        .unwrap_or_default()
        .split_whitespace();
    let (Some("100644" | "100755"), Some("blob"), Some(id), Some(size)) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err(format!("{SCRIPT} must be a regular file."));
    };
    let size = size
        .parse::<usize>()
        .map_err(|_| format!("Could not read the size of {SCRIPT}."))?;
    if size > FILE_CAP {
        return Err(format!("{SCRIPT} exceeds 64 KiB."));
    }
    Ok(id.to_owned())
}

fn programs(git: &Git, base: &str, tip: &str) -> Result<(String, String), String> {
    match (program_id(git, base), program_id(git, tip)) {
        (Ok(left), Ok(right)) => Ok((left, right)),
        (Err(left), Err(right)) if left == right => Err(format!("Both revisions: {left}")),
        (Err(left), Err(right)) => Err(format!("Base: {left} Candidate: {right}")),
        (Err(reason), _) => Err(format!("Base: {reason}")),
        (_, Err(reason)) => Err(format!("Candidate: {reason}")),
    }
}

pub(crate) fn readiness(git: &Git, base: &str, tip: &str) -> Readiness {
    match programs(git, base, tip) {
        Ok((left, right)) => Readiness::Ready {
            same_script: left == right,
        },
        Err(reason) => Readiness::Unavailable { reason },
    }
}

fn observe(
    script: &[u8],
    input: &str,
    deadline: Instant,
    private: &[PathBuf],
    scratch: &Path,
) -> Result<Output, String> {
    let temp =
        tempfile::tempdir_in(scratch).map_err(|_| "Could not create private scratch space.")?;
    let cwd = temp
        .path()
        .canonicalize()
        .map_err(|_| "Scratch directory unavailable.")?;
    fs::write(cwd.join("program.sh"), script).map_err(|_| "Could not stage program.")?;
    let (runner, _) = sandbox::runner(
        &cwd,
        &Config {
            mode: Mode::Required,
            network: Network::Off,
            ..Config::default()
        },
    )
    .map_err(|_| "Required offline OS sandbox unavailable.")?;
    let Runner::Sandboxed(mut cage) = runner else {
        return Err("Required OS sandbox unavailable.".into());
    };
    let mut readable: Vec<PathBuf> = [
        "/bin",
        "/usr/bin",
        "/usr/lib",
        "/lib",
        "/lib64",
        "/System/Library",
        "/etc/ld.so.cache",
        "/dev/null",
    ]
    .iter()
    .filter_map(|s| fs::canonicalize(s).ok())
    .collect();
    readable.push(cwd.clone());
    if private.iter().any(|p| {
        readable
            .iter()
            .any(|r| p.starts_with(r) || r.starts_with(p))
    }) {
        return Err(
            "Project or private state overlaps the system runtime or scratch directory.".into(),
        );
    }
    cage.profile.readable = Some(readable);
    cage.profile.writable = vec![cwd.clone()];
    cage.profile.caches.clear();
    cage.profile.hidden.clear();
    cage.profile.tmp = cwd.join("tmp");
    cage.profile.unenforced = Default::default();
    let (profile, _) =
        sandbox::fit(&cage.profile).map_err(|_| "Required read isolation unavailable.")?;
    if profile.unenforced.carve || profile.unenforced.signal_scope {
        return Err("Required process or read isolation unavailable.".into());
    }
    cage.profile = profile;
    let timeout = deadline
        .checked_duration_since(Instant::now())
        .ok_or("Comparison timed out.")?;
    let outcome = cage.run_with_network(
        &Invocation {
            argv: vec!["/bin/sh".into(), "./program.sh".into(), input.into()],
            cwd: cwd.clone(),
            env: vec![
                ("HOME".into(), cwd.display().to_string()),
                ("LC_ALL".into(), "C".into()),
                ("PATH".into(), "/usr/bin:/bin".into()),
            ],
            timeout,
            output_cap: OUTPUT_CAP,
        },
        Network::Off,
    );
    if outcome.timed_out {
        return Err("Comparison timed out.".into());
    }
    if outcome.spawn_error.is_some() || !outcome.sandbox.denied.is_empty() {
        return Err("The offline sandbox could not complete the command.".into());
    }
    if outcome.stdout.truncated() || outcome.stderr.truncated() {
        return Err("Output exceeded 8 KiB per stream.".into());
    }
    let text = |b| String::from_utf8(b).map_err(|_| "Command output must be UTF-8 text.");
    Ok(Output {
        status: outcome
            .exit_code
            .ok_or("Command ended without an exit status.")?,
        stdout: text(outcome.stdout.kept)?,
        stderr: text(outcome.stderr.kept)?,
    })
}

/// Run a bounded comparison. Never writes to the project or the task judge.
///
/// # Errors
/// Returns an actionable inconclusive reason for unavailable or unstable evidence.
pub fn compare(root: &Path, req: &Request) -> Result<Comparison, String> {
    if req.scenario.trim().is_empty()
        || req.scenario.len() > 160
        || req.input.len() > 4096
        || req.input.contains('\0')
    {
        return Err("Enter a scenario (up to 160 bytes) and a public input (up to 4096 bytes, without NUL).".into());
    }
    let git = Git::at(root);
    let branch = crate::code::branch_of(root, req.feature.as_deref())
        .ok_or("Feature branch unavailable.")?;
    let (base, tip) =
        crate::code::pins(&git, &branch).ok_or("Comparison revisions unavailable.")?;
    if base != req.base || tip != req.tip {
        return Err("The base or candidate changed. Refresh Code and try again.".into());
    }
    let (left, right) = programs(&git, &base, &tip)?;
    let mut private = vec![
        root.canonicalize()
            .map_err(|_| "Project directory unavailable.")?,
    ];
    if let Some(state) = crate::worktree::state_dir().and_then(|p| p.canonicalize().ok()) {
        private.push(state);
    }
    let scratch = std::env::temp_dir()
        .canonicalize()
        .map_err(|_| "Scratch directory unavailable.")?;
    if private.iter().any(|p| scratch.starts_with(p)) {
        return Err(
            "The temporary directory must be outside the project and private state.".into(),
        );
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    let arm = |commit, blob: String| {
        let script = git
            .local_objects(&["cat-file", "blob", &blob])
            .map_err(|_| format!("Could not read the committed {SCRIPT}."))?;
        let first = observe(&script, &req.input, deadline, &private, &scratch)?;
        if first != observe(&script, &req.input, deadline, &private, &scratch)? {
            return Err(format!(
                "Output or exit status varied between runs at {commit}."
            ));
        }
        Ok(Arm {
            commit,
            blob,
            output: first,
        })
    };
    let base = arm(base, left).map_err(|e: String| format!("Base: {e}"))?;
    let candidate = arm(tip, right).map_err(|e: String| format!("Candidate: {e}"))?;
    Ok(Comparison {
        same: base.output == candidate.output,
        stale: !crate::code::pins(&git, &branch)
            .is_some_and(|(b, t)| b == base.commit && t == candidate.commit),
        base,
        candidate,
    })
}
