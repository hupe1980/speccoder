//! One local frozen Cargo integration assertion, checked against two immutable
//! dependency trees. Git plumbing and Cargo run through a required offline cage.

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use speccoder_core::feedback::{RecheckObservation, RecheckSelection};

use crate::integrity::sha256_hex;
use crate::oracle::{FrozenTest, load_frozen};
use crate::sandbox::{self, Config, Mode, Network, Runner};
use crate::verify::process::{Invocation, Outcome as Process};
use tempfile::TempDir;

mod cargo;
pub(crate) mod native;
use cargo::{Tools, graph, observe};

const BUDGET: Duration = Duration::from_secs(120);
const CAP: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Origin {
    pub selection: RecheckSelection,
    pub source_commit: String,
    pub source_tree: String,
    pub baseline_commit: String,
    pub baseline_tree: String,
    pub package: String,
    pub consumed_path: PathBuf,
    pub producer_common: PathBuf,
    pub oracle_digest: String,
    pub test_path: String,
    pub argv: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Fingerprint {
    pub candidate: String,
    pub candidate_tree: String,
    pub identity: String,
}

pub(super) struct Outcome {
    pub observations: Vec<RecheckObservation>,
    pub reason: Option<String>,
}

fn canonical(path: &Path) -> Result<PathBuf, String> {
    path.canonicalize()
        .map_err(|_| "local project path is unavailable".into())
}

fn key(parts: &impl Serialize) -> Result<String, String> {
    serde_json::to_vec(parts)
        .map(|v| sha256_hex(&v))
        .map_err(|_| "trial input fingerprint could not be encoded".into())
}

fn component(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name.len() <= 200
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
}

fn oid(id: &str) -> bool {
    matches!(id.len(), 40 | 64) && id.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Clone, Copy)]
pub(super) struct Budget<'a> {
    start: Instant,
    cancel: Option<&'a AtomicBool>,
}

impl<'a> Budget<'a> {
    pub(super) fn new(cancel: Option<&'a AtomicBool>) -> Self {
        Self {
            start: Instant::now(),
            cancel,
        }
    }
}

struct Job<'a> {
    protected: Vec<PathBuf>,
    cancel: Option<&'a AtomicBool>,
    start: Instant,
    tmp: TempDir,
    runner: Runner,
    env: Vec<(String, String)>,
}

impl<'a> Job<'a> {
    fn new(budget: Budget<'a>) -> Result<Self, String> {
        let Budget { start, cancel } = budget;
        let tmp = tempfile::tempdir().map_err(|_| "private trial directory unavailable")?;
        let root = canonical(tmp.path())?;
        let (mut runner, _) = sandbox::runner(
            &root,
            &Config {
                mode: Mode::Required,
                network: Network::Off,
                ..Config::default()
            },
        )
        .map_err(|_| "required offline OS sandbox is unavailable")?;
        let Runner::Sandboxed(s) = &mut runner else {
            return Err("required OS sandbox is unavailable".into());
        };
        s.profile.tmp = root.join("tmp");
        let mut env = vec![
            (
                "PATH".into(),
                std::env::var("PATH")
                    .unwrap_or_default()
                    .split(':')
                    .filter(|p| Path::new(p).is_absolute())
                    .collect::<Vec<_>>()
                    .join(":"),
            ),
            ("HOME".into(), root.display().to_string()),
            ("LC_ALL".into(), "C".into()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
            ("GIT_OPTIONAL_LOCKS".into(), "0".into()),
            ("GIT_NO_REPLACE_OBJECTS".into(), "1".into()),
            ("GIT_NO_LAZY_FETCH".into(), "1".into()),
            ("GIT_TERMINAL_PROMPT".into(), "0".into()),
        ];
        if let Some(home) = std::env::var_os("RUSTUP_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".rustup")))
        {
            env.push(("RUSTUP_HOME".into(), home.display().to_string()));
        }
        Ok(Self {
            protected: Vec::new(),
            cancel,
            start,
            tmp,
            runner,
            env,
        })
    }
    fn invoke(
        &self,
        runner: &Runner,
        cwd: &Path,
        args: &[&str],
        env: &[(String, String)],
    ) -> Result<Process, String> {
        let timeout = BUDGET
            .checked_sub(self.start.elapsed())
            .filter(|d| !d.is_zero())
            .ok_or("recheck deadline exhausted")?;
        let inv = Invocation {
            argv: args.iter().map(|s| (*s).into()).collect(),
            cwd: cwd.into(),
            env: env.to_vec(),
            timeout,
            output_cap: CAP,
        };
        if self.cancel.is_some_and(|c| c.load(Ordering::Acquire)) {
            return Err("recheck cancelled".into());
        }
        let Runner::Sandboxed(s) = runner else {
            return Err("required OS sandbox is unavailable".into());
        };
        let o = s.run_cancellable(&inv, Network::Off, self.cancel);
        if self.cancel.is_some_and(|c| c.load(Ordering::Acquire)) {
            return Err("recheck cancelled".into());
        }
        if o.timed_out {
            return Err("recheck deadline exhausted".into());
        }
        if o.spawn_error.is_some() {
            return Err("sandbox could not launch the local tool".into());
        }
        if o.stdout.truncated() || o.stderr.truncated() {
            return Err("subprocess output exceeded the trial bound".into());
        }
        Ok(o)
    }
    fn git(&self, root: &Path, args: &[&str]) -> Result<String, String> {
        let mut cmd = vec![
            "git",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.hooksPath=/dev/null",
        ];
        cmd.extend(args);
        let o = self.invoke(&self.runner, root, &cmd, &self.env)?;
        if o.exit_code != Some(0) {
            return Err(format!(
                "local git {} could not verify the selected revision or checkout",
                args[0]
            ));
        }
        String::from_utf8(o.stdout.kept)
            .map_err(|_| "unsupported non-UTF-8 Git path or output".into())
    }
    fn git_line(&self, root: &Path, args: &[&str]) -> Result<String, String> {
        Ok(self
            .git(root, args)?
            .trim_end_matches(['\n', '\r'])
            .to_owned())
    }
    fn common(&self, p: &Path) -> Result<PathBuf, String> {
        let top = self.git_line(p, &["rev-parse", "--show-toplevel"])?;
        if canonical(Path::new(&top))? != canonical(p)? {
            return Err("only a Cargo package at the repository root is supported".into());
        }
        canonical(Path::new(&self.git_line(
            p,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )?))
    }
    fn rev(&self, p: &Path, refname: &str, t: &str) -> Result<String, String> {
        let id = self.git_line(
            p,
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{refname}^{{{t}}}"),
            ],
        )?;
        if oid(&id) {
            Ok(id)
        } else {
            Err("invalid immutable git identity".into())
        }
    }
    fn clean(&self, p: &Path, except: &[String]) -> Result<(), String> {
        let mut args = vec![
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=none",
            "--",
            ".",
        ];
        args.extend(except.iter().map(String::as_str));
        if !self.git(p, &args)?.is_empty() {
            return Err("checkout has uncommitted changes outside its feedback outbox".into());
        }
        Ok(())
    }
}

fn binding(source: &Path, selection: &RecheckSelection) -> Result<(String, PathBuf), String> {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    let paths = source.ancestors().map(|p| p.join(".cargo")).chain(home);
    if paths
        .into_iter()
        .any(|d| ["config.toml", "config"].iter().any(|f| d.join(f).exists()))
    {
        return Err("ambient Cargo configuration is unsupported for the bound path trial".into());
    }
    if source
        .ancestors()
        .skip(1)
        .any(|p| p.join("Cargo.toml").exists())
    {
        return Err("a consumer nested in another Cargo workspace is unsupported".into());
    }
    let s = fs::read_to_string(source.join("Cargo.toml"))
        .map_err(|_| "consumer needs a root Cargo.toml")?;
    let t: toml::Table = toml::from_str(&s).map_err(|_| "consumer Cargo.toml is invalid")?;
    let dep = t
        .get("dependencies")
        .and_then(|d| d.get(&selection.dependency))
        .and_then(|d| d.as_table())
        .ok_or("requires one direct Cargo path dependency")?;
    let relative = dep
        .get("path")
        .and_then(|p| p.as_str())
        .ok_or("only a sibling Cargo path dependency is supported")?;
    let parts: Vec<_> = Path::new(relative).components().collect();
    let [Component::ParentDir, Component::Normal(folder)] = parts.as_slice() else {
        return Err("dependency must resolve to one direct sibling folder".into());
    };
    let parent = canonical(source)?
        .parent()
        .ok_or("source has no parent")?
        .to_owned();
    let path = parent.join(folder);
    if canonical(&path)? != path {
        return Err("dependency sibling may not be a symbolic link".into());
    }
    let package = dep
        .get("package")
        .and_then(|s| s.as_str())
        .unwrap_or(&selection.dependency);
    Ok((package.to_owned(), path))
}

fn approved_set(
    plane: &Path,
    source: &Path,
    feature_dir: &str,
    unit: &str,
    req: &crate::format::OracleRequirement,
) -> Result<(crate::oracle::Frozen, Option<String>), String> {
    let f = load_frozen(plane, unit, &req.key).ok_or("missing frozen consumer oracle")?;
    let (review, approval) = crate::review::oracle_entries(source, feature_dir)
        .map_err(|_| "consumer review record is unreadable")?;
    let entry = review
        .get(&req.key)
        .ok_or("scenario has no reviewed frozen oracle")?;
    let manifest = f.manifest();
    if f.requirement_sha256 != req.digest()
        || entry.requirement_sha256 != f.requirement_sha256
        || entry.manifest_sha256 != manifest
        || manifest != f.manifest_sha256
    {
        return Err("frozen oracle changed or no longer matches approved requirement".into());
    }
    Ok((f, approval))
}

fn frozen(
    state: &Path,
    source: &Path,
    common: &Path,
    s: &RecheckSelection,
) -> Result<(FrozenTest, String), String> {
    if ![&s.unit, &s.task, &s.requirement, &s.scenario, &s.dependency]
        .iter()
        .all(|p| component(p))
        || s.assertion.len() > 240
        || !s.assertion.split("::").all(component)
    {
        return Err(
            "invalid unit, task, requirement, scenario, assertion or dependency selector".into(),
        );
    }
    let adapter = crate::format::at(source);
    let snap = adapter
        .inspect(source, Some(&s.unit))
        .ok_or("consumer feature unavailable")?;
    let feature = snap
        .feature
        .as_ref()
        .filter(|f| f.feature.name == s.unit)
        .ok_or("unknown consumer unit")?;
    let task = feature
        .tasks
        .as_ref()
        .and_then(|t| t.tasks.iter().find(|t| t.id == s.task))
        .ok_or("unknown consumer task")?;
    let req = adapter
        .oracle_requirements(&snap)
        .into_iter()
        .find(|r| r.key == s.requirement && r.scenarios.iter().any(|sc| sc.id == s.scenario))
        .ok_or("unknown or stale consumer scenario")?;
    if !(task.scenarios.contains(&s.scenario)
        || (task.scenarios.is_empty() && task.story.as_ref() == Some(&s.requirement)))
    {
        return Err("task does not belong to selected scenario".into());
    }
    let plane = state.join(&sha256_hex(common.to_string_lossy().as_bytes())[..16]);
    let (f, _) = approved_set(&plane, source, &feature.feature.dir, &s.unit, &req)?;
    let mut found = f.tests.iter().filter(|t| t.scenarios.contains(&s.scenario));
    let test = found.next().ok_or("scenario has no frozen test")?;
    if found.next().is_some() {
        return Err("scenario has more than one frozen test target".into());
    }
    let target = test
        .path
        .strip_prefix("tests/")
        .and_then(|s| s.strip_suffix(".rs"))
        .filter(|s| component(s))
        .ok_or("requires a frozen tests/<target>.rs integration test")?;
    let args: Vec<_> = test.argv.iter().map(String::as_str).collect();
    let mut flags = args
        .as_slice()
        .strip_prefix(&["cargo", "test"])
        .ok_or("frozen command must select a Cargo integration test")?;
    let mut selected = false;
    while let Some((arg, rest)) = flags.split_first() {
        match *arg {
            "--locked" | "--offline" | "--frozen" => flags = rest,
            "--test" if !selected && rest.first() == Some(&target) => {
                selected = true;
                flags = &rest[1..];
            }
            "--" if rest == ["--exact", &s.assertion] || rest == [&s.assertion, "--exact"] => break,
            _ => return Err("unsupported frozen Cargo arguments".into()),
        }
    }
    if !selected {
        return Err("frozen Cargo command does not select its test file".into());
    }
    let bytes = fs::read(source.join(&test.path)).map_err(|_| "frozen test is absent in app")?;
    if format!("sha256:{}", sha256_hex(&bytes)) != test.sha256 {
        return Err("frozen test bytes changed".into());
    }
    Ok((
        test.clone(),
        key(&(
            f.manifest_sha256,
            req.digest(),
            &test.sha256,
            &s.scenario,
            &s.assertion,
        ))?,
    ))
}

pub(super) fn capture(
    state: &Path,
    source: &Path,
    producer: &Path,
    selection: &RecheckSelection,
) -> Result<Origin, String> {
    let j = Job::new(Budget::new(None))?;
    let common = j.common(source)?;
    let producer_common = j.common(producer)?;
    let (package, consumed_path) = binding(source, selection)?;
    if j.common(&consumed_path)? != producer_common || common == producer_common {
        return Err(
            "consumed dependency is not a sibling checkout of the addressed producer repository"
                .into(),
        );
    }
    for path in [source, producer, &consumed_path] {
        j.clean(path, &[])?;
    }
    let (t, oracle_digest) = frozen(state, source, &common, selection)?;
    let source_commit = j.rev(source, "HEAD", "commit")?;
    for p in [&t.path, "Cargo.toml", "Cargo.lock"] {
        j.git(source, &["cat-file", "-e", &format!("{source_commit}:{p}")])?;
    }
    let baseline_commit = j.rev(&consumed_path, "HEAD", "commit")?;
    let origin = Origin {
        selection: selection.clone(),
        source_tree: j.rev(source, &source_commit, "tree")?,
        source_commit,
        baseline_tree: j.rev(&consumed_path, &baseline_commit, "tree")?,
        baseline_commit,
        package,
        consumed_path,
        producer_common,
        oracle_digest,
        test_path: t.path,
        argv: t.argv,
    };
    graph(
        &j,
        &Tools::new(&j)?,
        &origin,
        &canonical(source)?,
        &origin.consumed_path,
        &j.tmp.path().join("capture-graph"),
    )?;
    Ok(origin)
}

fn actual(
    j: &Job,
    state: &Path,
    source: &Path,
    producer: &Path,
    o: &Origin,
) -> Result<String, String> {
    let (package, consumed) = binding(source, &o.selection)?;
    if package != o.package
        || consumed != o.consumed_path
        || j.common(&consumed)? != o.producer_common
        || j.common(producer)? != o.producer_common
    {
        return Err("dependency binding changed".into());
    }
    let except: Vec<_> = super::upstreams(source)
        .map_err(|_| "consumer feedback configuration is invalid")?
        .into_iter()
        .map(|u| format!(":(exclude,literal){}", u.outbox))
        .collect();
    j.clean(source, &except)?;
    for p in [producer, &consumed] {
        j.clean(p, &[])?;
    }
    let mut args = vec![
        "diff",
        "--no-ext-diff",
        "--no-textconv",
        "--name-only",
        "-z",
        &o.source_commit,
        "HEAD",
        "--",
        ".",
    ];
    args.extend(except.iter().map(String::as_str));
    if !j.git(source, &args)?.is_empty() {
        return Err("consumer source revision changed outside its feedback outbox".into());
    }
    let (test, digest) = frozen(state, source, &j.common(source)?, &o.selection)?;
    if test.path != o.test_path || test.argv != o.argv || digest != o.oracle_digest {
        return Err("consumer oracle changed".into());
    }
    j.rev(&consumed, "HEAD", "commit")
}

pub(super) fn current(
    state: &Path,
    source: &Path,
    producer: &Path,
    origin: &Origin,
    budget: Budget,
) -> Result<String, String> {
    let j = Job::new(budget)?;
    let commit = actual(&j, state, source, producer, origin)?;
    graph(
        &j,
        &Tools::new(&j)?,
        origin,
        &canonical(source)?,
        &origin.consumed_path,
        &j.tmp.path().join("live-graph"),
    )?;
    Ok(commit)
}

fn fingerprint(
    j: &Job,
    state: &Path,
    source: &Path,
    producer: &Path,
    o: &Origin,
    candidate: &str,
    tools: &Tools,
) -> Result<Fingerprint, String> {
    actual(j, state, source, producer, o)?;
    if !oid(candidate) {
        return Err("candidate must be a full producer commit ID".into());
    }
    let candidate = j.rev(producer, candidate, "commit")?;
    j.git(
        producer,
        &["merge-base", "--is-ancestor", &candidate, "HEAD"],
    )?;
    let candidate_tree = j.rev(producer, &candidate, "tree")?;
    let identity = key(&(o, &candidate, &candidate_tree, &tools.id))?;
    Ok(Fingerprint {
        identity,
        candidate,
        candidate_tree,
    })
}

pub(super) fn preflight(
    state: &Path,
    source: &Path,
    producer: &Path,
    o: &Origin,
    candidate: &str,
    budget: Budget,
) -> Result<Fingerprint, String> {
    let j = Job::new(budget)?;
    fingerprint(&j, state, source, producer, o, candidate, &Tools::new(&j)?)
}

// Materialize regular Git blobs directly. Git filters, worktree hooks, archive
// attributes, links and submodule checkouts cannot supply substitute contents.
fn stage(j: &Job, repo: &Path, commit: &str, dest: &Path) -> Result<(), String> {
    let tree = j.git(repo, &["ls-tree", "-r", "-l", "-z", "--full-tree", commit])?;
    fs::create_dir(dest).map_err(|_| "could not materialize private trial inputs")?;
    let mut blobs = Vec::new();
    let mut total = 0usize;
    for entry in tree.split_terminator('\0') {
        let (header, name) = entry.split_once('\t').ok_or("malformed Git tree")?;
        let fields: Vec<_> = header.split_whitespace().collect();
        let [mode, "blob", id, size] = fields.as_slice() else {
            return Err("unsupported symlink or submodule in staged tree".into());
        };
        let size: usize = size.parse().map_err(|_| "invalid Git blob size")?;
        total = total
            .checked_add(size)
            .ok_or("Git tree exceeds staging budget")?;
        if !matches!(*mode, "100644" | "100755")
            || !oid(id)
            || size > CAP
            || total > 64 * 1024 * 1024
            || blobs.len() >= 2048
        {
            return Err("unsupported Git entry or staging size limit exceeded".into());
        }
        let path = Path::new(name);
        if path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
            || path
                .components()
                .any(|c| c.as_os_str().eq_ignore_ascii_case(".git"))
        {
            return Err("unsafe path in Git tree".into());
        }
        if path
            .components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".cargo"))
            || path.file_name().is_some_and(|f| {
                f.eq_ignore_ascii_case("rust-toolchain")
                    || f.eq_ignore_ascii_case("rust-toolchain.toml")
            })
        {
            return Err("project Cargo configuration or toolchain override is unsupported".into());
        }
        let output = dest.join(path);
        fs::create_dir_all(output.parent().ok_or("invalid staged path")?)
            .map_err(|_| "could not materialize private trial inputs")?;
        let blob = j.invoke(&j.runner, repo, &["git", "cat-file", "blob", id], &j.env)?;
        if blob.exit_code != Some(0) || blob.stdout.kept.len() != size {
            return Err("Git blob incomplete or masked".into());
        }
        let mut file = fs::File::create_new(&output)
            .map_err(|_| "staged paths collide or cannot be materialized")?;
        file.write_all(&blob.stdout.kept)
            .map_err(|_| "could not materialize private trial inputs")?;
        #[cfg(unix)]
        if *mode == "100755" {
            use std::os::unix::fs::PermissionsExt as _;
            file.set_permissions(fs::Permissions::from_mode(0o755))
                .map_err(|_| "could not preserve the staged executable bit")?;
        }
        blobs.push((id.to_string(), output));
    }
    // Process capture masks secrets on every path. Reject masked or otherwise
    // altered bytes instead of running an assay that differs from the Git tree.
    for chunk in blobs.chunks(64) {
        let mut args = vec!["hash-object", "--no-filters", "--"];
        for (_, path) in chunk {
            args.push(path.to_str().ok_or("non-UTF-8 scratch path")?);
        }
        let ids = j.git(repo, &args)?;
        if !ids.lines().eq(chunk.iter().map(|(id, _)| id.as_str())) {
            return Err("staged input digest differs from its Git tree".into());
        }
    }
    Ok(())
}

fn record_observation(
    observations: &mut Vec<RecheckObservation>,
    expected_position: &mut Option<String>,
    outcome: RecheckObservation,
    position: Option<String>,
) -> Result<(), String> {
    if let Some(position) = position {
        if expected_position.as_ref().is_some_and(|p| p != &position) {
            observations.push(RecheckObservation::Inconclusive);
            return Err("failure occurred at a different assertion in the frozen file".into());
        }
        *expected_position = Some(position);
    }
    observations.push(outcome);
    Ok(())
}

pub(super) fn run(
    state: &Path,
    source: &Path,
    producer: &Path,
    origin: &Origin,
    preview: &Fingerprint,
    evidence_dir: &Path,
    budget: Budget,
) -> Result<Outcome, String> {
    let cancel = budget.cancel;
    let mut j = Job::new(budget)?;
    j.protected = vec![
        canonical(state)?,
        canonical(source)?,
        canonical(producer)?,
        origin.consumed_path.clone(),
        origin.producer_common.clone(),
        j.common(source)?,
    ];
    let tools = Tools::new(&j)?;
    let f = fingerprint(
        &j,
        state,
        source,
        producer,
        origin,
        &preview.candidate,
        &tools,
    )?;
    if f.identity != preview.identity {
        return Err("recheck preview inputs changed".into());
    }
    let mut observations = Vec::new();
    let mut reason = None;
    let mut expected_position = None;
    let result = (|| -> Result<(), String> {
        for (arm, commit) in [
            ("baseline", &origin.baseline_commit),
            ("candidate", &f.candidate),
        ] {
            let pair = j.tmp.path().join(arm);
            fs::create_dir(&pair).map_err(|_| "could not materialize private trial inputs")?;
            let dep = pair.join(
                origin
                    .consumed_path
                    .file_name()
                    .ok_or("invalid sibling folder")?,
            );
            let app = pair.join(source.file_name().ok_or("invalid consumer folder")?);
            stage(&j, source, &origin.source_commit, &app)?;
            stage(&j, producer, commit, &dep)?;
            let app = canonical(&app)?;
            let dep = canonical(&dep)?;
            for rep in 0..2 {
                let (v, at) = observe(
                    &j,
                    &tools,
                    origin,
                    &app,
                    &dep,
                    &j.tmp.path().join(format!("{arm}-outputs-{rep}")),
                    &evidence_dir.join(format!("{arm}-{rep}.log")),
                )?;
                record_observation(&mut observations, &mut expected_position, v, at)?;
            }
            if arm == "baseline"
                && observations
                    .iter()
                    .any(|o| *o != RecheckObservation::AssertionFailed)
            {
                return Err("baseline did not reproduce the frozen assertion twice".into());
            }
        }
        if observations.get(2) != observations.get(3) {
            return Err("candidate repetitions disagree".into());
        }
        Ok(())
    })();
    if cancel.is_some_and(|c| c.load(Ordering::Acquire)) {
        return Err("recheck cancelled".into());
    }
    if let Err(why) = result {
        reason = Some(why);
    }
    Ok(Outcome {
        observations,
        reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_different_frozen_assertion_cannot_reproduce_the_baseline_failure() {
        let mut messages = Vec::new();
        let mut expected = None;
        for _ in 0..2 {
            assert!(
                record_observation(
                    &mut messages,
                    &mut expected,
                    RecheckObservation::AssertionFailed,
                    Some("8:3".into())
                )
                .is_ok()
            );
        }
        assert!(
            record_observation(
                &mut messages,
                &mut expected,
                RecheckObservation::AssertionFailed,
                Some("6:5".into())
            )
            .is_err()
        );
        assert_eq!(messages.last(), Some(&RecheckObservation::Inconclusive));
    }
}
