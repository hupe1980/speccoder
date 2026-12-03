//! OpenSpec's own CLI as a second opinion: when `openspec` is
//! on PATH, `validate --strict --json` and `instructions apply --json` run
//! read-only, sandboxed, telemetry off, and speccoder's parse is compared
//! with theirs. Absent or unusable, the cross-check is skipped and says why.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use speccoder_core::snapshot::{Diagnostic, ProjectSnapshot};
use speccoder_openspec::crosscheck;

use crate::verify::process::{CommandRunner, Invocation, scrubbed_env};

/// `openspec` on `PATH`, if any.
#[must_use]
pub fn find() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join("openspec"))
        .find(|p| p.is_file())
}

/// Runs `openspec <args>` in `cwd`; its stdout, or why not.
pub fn run(
    runner: &dyn CommandRunner,
    program: &Path,
    cwd: &Path,
    args: &[&str],
) -> Result<String, String> {
    output(runner, program, cwd, args).map(|(_, text)| text)
}

// Archive responses may contain useful refusal details on a nonzero exit.
fn output(
    runner: &dyn CommandRunner,
    program: &Path,
    cwd: &Path,
    args: &[&str],
) -> Result<(Option<i32>, String), String> {
    let mut env = scrubbed_env(std::env::vars());
    for (k, v) in super::RULES.env {
        env.retain(|(name, _)| name != k);
        env.push(((*k).to_owned(), (*v).to_owned()));
    }
    let mut argv = vec![program.display().to_string()];
    argv.extend(args.iter().map(|a| (*a).to_owned()));
    let out = runner.run(&Invocation {
        argv,
        cwd: cwd.to_path_buf(),
        env,
        timeout: Duration::from_secs(60),
        output_cap: 4 * 1024 * 1024,
    });
    if let Some(e) = out.spawn_error {
        return Err(e);
    }
    if out.timed_out {
        return Err("timed out after 60 s".to_owned());
    }
    if out.stdout.truncated() {
        return Err("OpenSpec output exceeded 4 MiB".to_owned());
    }
    Ok((
        out.exit_code,
        String::from_utf8_lossy(&out.stdout.kept).into_owned(),
    ))
}

/// The first JSON object in `text` (OpenSpec may print a notice first).
fn json(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    serde_json::from_str(&text[start..]).ok()
}

/// Cross-check diagnostics for the selected change of `snapshot`.
#[must_use]
pub fn crosscheck(snapshot: &ProjectSnapshot, runner: &dyn CommandRunner) -> Vec<Diagnostic> {
    crosscheck_with(snapshot, runner, find())
}

/// [`crosscheck()`] with the `openspec` program given (`None`: not installed).
#[must_use]
pub fn crosscheck_with(
    snapshot: &ProjectSnapshot,
    runner: &dyn CommandRunner,
    program: Option<PathBuf>,
) -> Vec<Diagnostic> {
    let Some(f) = snapshot.feature.as_ref() else {
        return Vec::new();
    };
    let Some(program) = program else {
        return vec![crosscheck::skipped("`openspec` is not on PATH")];
    };
    let root = Path::new(&snapshot.root);
    match output(runner, &program, root, &["--version"]) {
        Ok((Some(0), v))
            if v.trim()
                .split('.')
                .next()
                .and_then(|m| m.trim().parse::<u32>().ok())
                .is_some_and(|m| m >= 1) => {}
        Ok((_, v)) => {
            return vec![crosscheck::skipped(&format!(
                "`openspec --version` said `{}`; 1.0 or newer is needed",
                v.trim()
            ))];
        }
        Err(e) => return vec![crosscheck::skipped(&format!("`openspec --version`: {e}"))],
    }
    let id = f.feature.name.as_str();
    let mut diagnostics = Vec::new();
    let mut reference = |name: &str, args: &[&str]| {
        let error = |why: String| {
            Diagnostic::new(
                speccoder_core::snapshot::Severity::Error,
                "crosscheck_error",
                format!("openspec {name}: {why}"),
            )
            .at(&f.feature.dir)
        };
        match output(runner, &program, root, args) {
            Ok((code, text)) => {
                if code != Some(0) {
                    let why = code.map_or_else(
                        || "terminated without an exit code".to_owned(),
                        |c| format!("exited with status {c}"),
                    );
                    diagnostics.push(error(why));
                }
                let value = json(&text);
                if value.is_none() {
                    diagnostics.push(error("returned no valid JSON".to_owned()));
                }
                value
            }
            Err(reason) => {
                diagnostics.push(error(reason));
                None
            }
        }
    };
    let validate = reference("validate", &["validate", id, "--strict", "--json"]);
    let apply = reference(
        "instructions apply",
        &["instructions", "apply", "--change", id, "--json"],
    );
    diagnostics.extend(crosscheck::compare(
        &f.feature.dir,
        f.tasks.as_ref(),
        validate.as_ref(),
        apply.as_ref(),
    ));
    diagnostics
}
