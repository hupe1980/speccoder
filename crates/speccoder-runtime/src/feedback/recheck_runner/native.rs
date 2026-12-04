//! An exploratory replay of one locally approved test on the Code revision pair.

use super::{Budget, Job, approved_set, canonical, cargo, component, stage};
use crate::integrity::sha256_hex;
use crate::oracle::FrozenTest;
use crate::sandbox::Runner;
use serde::{Deserialize, Serialize};
use speccoder_core::acceptance::PreFrozenAcceptance;
use speccoder_core::feedback::RecheckObservation;
use std::fs;
use std::path::{Path, PathBuf};

/// A selection made from the workbench's frozen visible tests.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Feature whose review approved the test.
    pub feature: String,
    /// Requirement whose approval owns the test.
    pub requirement: String,
    /// Approved visible-set digest displayed by Code.
    pub manifest: String,
    /// Visible integration test selected from the approved set.
    pub path: String,
    /// Fork point displayed by Code.
    pub base: String,
    /// Full candidate commit.
    pub tip: String,
}

#[derive(Serialize)]
struct Arm {
    commit: String,
    executed: u8,
    outcome: RecheckObservation,
    position: Option<String>,
}

/// Observations, independent of the task judge.
#[derive(Serialize)]
pub struct Comparison {
    assertion: String,
    test_sha256: String,
    base: Arm,
    candidate: Arm,
}

fn selection(
    root: &Path,
    plane: &Path,
    r: &Request,
) -> Result<(FrozenTest, PreFrozenAcceptance), String> {
    let adapter = crate::format::at(root);
    let snap = adapter
        .inspect(root, Some(&r.feature))
        .ok_or("Feature unavailable.")?;
    let unit = snap
        .feature
        .as_ref()
        .filter(|f| f.feature.name == r.feature)
        .ok_or("Feature changed.")?;
    let req = adapter
        .oracle_requirements(&snap)
        .into_iter()
        .find(|q| q.key == r.requirement)
        .ok_or("Requirement no longer exists.")?;
    let (set, approval) = approved_set(plane, root, &unit.feature.dir, &r.feature, &req)?;
    if set.manifest_sha256 != r.manifest {
        return Err("Approval changed. Refresh Code.".into());
    }
    let mut matching = set.tests.into_iter().filter(|t| t.path == r.path);
    let test = matching
        .next()
        .ok_or("This test is outside the approved visible set.")?;
    if matching.next().is_some() {
        return Err("Ambiguous approved test path.".into());
    }
    let (record, _) = crate::pre_frozen::load(plane, &r.feature, &r.requirement)
        .map_err(|_| "The local visible test record changed.")?
        .ok_or("The approved visible test record is unavailable here.")?;
    if record.unit != r.feature
        || record.requirement != r.requirement
        || record.producer != speccoder_core::acceptance::Producer::Review
        || approval.as_deref() != Some(record.approval_digest.as_str())
        || !record.is_current(&req.digest())
        || !record
            .visible
            .iter()
            .any(|v| v.path == test.path && v.sha256 == test.sha256 && v.cites == test.scenarios)
    {
        return Err("This test no longer matches the review decision.".into());
    }
    Ok((test, record))
}

struct Target<'a> {
    name: &'a str,
    filter: Option<&'a str>,
}

fn target(argv: &[String]) -> Result<Target<'_>, String> {
    let args: Vec<_> = argv.iter().map(String::as_str).collect();
    let mut args = args
        .strip_prefix(&["cargo", "test"])
        .ok_or("Only Cargo integration tests are supported.")?;
    let mut name = None;
    let mut filter = None;
    while let Some((arg, rest)) = args.split_first() {
        match (*arg, rest) {
            ("--locked" | "--offline" | "--frozen", _) => args = rest,
            ("--test", [t, remaining @ ..]) if name.is_none() && component(t) => {
                name = Some(*t);
                args = remaining;
            }
            ("--", ["--exact", f] | [f, "--exact"]) if valid_name(f) => {
                filter = Some(*f);
                break;
            }
            (f, ["--", "--exact"]) if valid_name(f) => {
                filter = Some(f);
                break;
            }
            _ => return Err("The approved Cargo command is unsupported.".into()),
        }
    }
    Ok(Target {
        name: name.ok_or("The approved command must select one integration target.")?,
        filter,
    })
}

fn valid_name(name: &str) -> bool {
    name.len() <= 240
        && name
            .split("::")
            .all(|part| !part.is_empty() && part.chars().all(|c| c == '_' || c.is_alphanumeric()))
}

struct Prepared {
    runner: Runner,
    env: Vec<(String, String)>,
    app: PathBuf,
    assertion: String,
}

impl Prepared {
    fn new(
        job: &Job,
        tools: &cargo::Tools,
        target: &Target<'_>,
        app: PathBuf,
        path: &str,
        work: &Path,
    ) -> Result<Self, String> {
        let (runner, env) = cargo::graph_for(job, tools, (path, target.name), &app, None, work)?;
        let mut args = vec![
            "cargo",
            "test",
            "--locked",
            "--offline",
            "--test",
            target.name,
            "--",
            "--list",
        ];
        if let Some(name) = target.filter {
            args.extend(["--exact", name]);
        }
        let listing = job.invoke(&runner, &app, &args, &env)?;
        if listing.exit_code != Some(0) {
            return Err("The selected Cargo test could not build or list its assertions.".into());
        }
        let text =
            std::str::from_utf8(&listing.stdout.kept).map_err(|_| "Invalid Cargo test listing.")?;
        let mut names = text.lines().filter_map(|line| line.strip_suffix(": test"));
        let assertion = names
            .next()
            .filter(|n| valid_name(n))
            .ok_or("No matching libtest assertion.")?;
        if names.next().is_some() || target.filter.is_some_and(|f| f != assertion) {
            return Err("The approved target must select exactly one named assertion.".into());
        }
        Ok(Self {
            runner,
            env,
            app,
            assertion: assertion.to_owned(),
        })
    }

    fn observe(
        &self,
        job: &Job,
        commit: &str,
        target: &Target<'_>,
        path: &str,
    ) -> Result<Arm, String> {
        let args = [
            "cargo",
            "test",
            "--locked",
            "--offline",
            "--test",
            target.name,
            "--",
            "--exact",
            &self.assertion,
            "--test-threads=1",
        ];
        let result = job.invoke(&self.runner, &self.app, &args, &self.env)?;
        let stdout = String::from_utf8_lossy(&result.stdout.kept).into_owned();
        let argv = args.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let (outcome, position) =
            cargo::classify_named(&self.assertion, path, &stdout, &argv, result)?;
        Ok(Arm {
            commit: commit.to_owned(),
            executed: 1,
            outcome,
            position,
        })
    }
}

/// Compare the selected frozen test in private offline builds.
///
/// # Errors
/// Returns an inconclusive reason for stale, unsupported or unavailable inputs.
pub fn compare(root: &Path, state: &Path, r: &Request) -> Result<Comparison, String> {
    if !component(&r.feature)
        || !component(&r.requirement)
        || !r
            .path
            .strip_prefix("tests/")
            .and_then(|s| s.strip_suffix(".rs"))
            .is_some_and(component)
    {
        return Err("Choose a visible top-level Rust integration test.".into());
    }
    let branch = format!("speccoder/{}", r.feature);
    let git = crate::git::Git::at(root);
    let current =
        || crate::code::pins(&git, &branch).is_some_and(|(b, t)| b == r.base && t == r.tip);
    if !current() {
        return Err("Comparison revisions changed. Refresh Code.".into());
    }
    let plane = crate::worktree::project_state_dir(state, root);
    let selected = selection(root, &plane, r)?;
    let test = &selected.0;
    let target = target(&test.argv)?;
    let mut j = Job::new(Budget::new(None))?;
    j.protected = vec![canonical(state)?, canonical(root)?, j.common(root)?];
    let scratch = canonical(j.tmp.path())?;
    if j.protected.iter().any(|p| scratch.starts_with(p)) {
        return Err("Private scratch overlaps the project or state.".into());
    }
    let checkout = |id: &str, dir: &str| -> Result<PathBuf, String> {
        let app = scratch.join(dir);
        stage(&j, root, id, &app)?;
        if !app.join("Cargo.lock").is_file() {
            return Err("A committed Cargo.lock is required.".into());
        }
        let bytes =
            fs::read(app.join(&test.path)).map_err(|_| "Frozen test missing on this revision.")?;
        if format!("sha256:{}", sha256_hex(&bytes)) != test.sha256 {
            return Err("Test contents differ from the approved freeze.".into());
        }
        Ok(app)
    };
    let base = checkout(&r.base, "base").map_err(|e| format!("Base: {e}"))?;
    let tip = checkout(&r.tip, "candidate").map_err(|e| format!("Candidate: {e}"))?;
    let tools = cargo::Tools::new(&j)?;
    let left = Prepared::new(
        &j,
        &tools,
        &target,
        base,
        &test.path,
        &scratch.join("base-build"),
    )
    .map_err(|e| format!("Base: {e}"))?;
    let right = Prepared::new(
        &j,
        &tools,
        &target,
        tip,
        &test.path,
        &scratch.join("candidate-build"),
    )
    .map_err(|e| format!("Candidate: {e}"))?;
    if left.assertion != right.assertion {
        return Err("The two targets list different assertions.".into());
    }
    let base = left
        .observe(&j, &r.base, &target, &test.path)
        .map_err(|e| format!("Base: {e}"))?;
    let candidate = right
        .observe(&j, &r.tip, &target, &test.path)
        .map_err(|e| format!("Candidate: {e}"))?;
    if !current() || selection(root, &plane, r)? != selected {
        return Err("Revisions or approval changed during replay.".into());
    }
    Ok(Comparison {
        assertion: left.assertion,
        test_sha256: selected.0.sha256,
        base,
        candidate,
    })
}

#[cfg(test)]
mod tests {
    use super::target;

    #[test]
    fn exact_cargo_filters_on_either_side_of_the_separator_select_one_name() {
        let selection = |suffix: &[&str]| {
            let args = ["cargo", "test", "--test", "renamed"]
                .into_iter()
                .chain(suffix.iter().copied())
                .map(str::to_owned)
                .collect::<Vec<_>>();
            target(&args).map(|t| (t.name.to_owned(), t.filter.map(str::to_owned)))
        };
        let name = "parser::日本語";
        for suffix in [
            [name, "--", "--exact"],
            ["--", name, "--exact"],
            ["--", "--exact", name],
        ] {
            assert_eq!(
                selection(&suffix),
                Ok(("renamed".into(), Some(name.into())))
            );
        }
        assert!(selection(&[name]).is_err());
        assert!(selection(&["--", "--exact", "--ignored"]).is_err());
    }
}
