//! Resolve Cargo's staged graph and collect the exact frozen libtest assertion.
use super::{BUDGET, Job, Origin, canonical, key};
use crate::sandbox::{self, Config, Mode, Network, Runner};
use serde_json::Value;
use speccoder_core::feedback::RecheckObservation;
use speccoder_core::verify::{RedClass, classify_red, collected_count};
use std::fs;
use std::path::{Path, PathBuf};

pub(super) struct Tools {
    bin: PathBuf,
    linker: PathBuf,
    sdk: Option<PathBuf>,
    pub(super) id: String,
}

impl Tools {
    pub(super) fn new(j: &Job) -> Result<Self, String> {
        let cwd = j.tmp.path();
        // Locate once outside either project. Do not let a peer's rust-toolchain
        // override select a different compiler or trigger an installation.
        let locate = |name: &str| -> Result<PathBuf, String> {
            let path = if sandbox::resolve_executable("rustup", cwd, &j.env).is_some() {
                let o = j.invoke(&j.runner, cwd, &["rustup", "which", name], &j.env)?;
                if o.exit_code != Some(0) {
                    return Err("offline Rust toolchain is unavailable".into());
                }
                PathBuf::from(String::from_utf8_lossy(&o.stdout.kept).trim())
            } else {
                sandbox::resolve_executable(name, cwd, &j.env)
                    .ok_or("Cargo and rustc are required")?
            };
            canonical(&path)
        };
        let cargo = locate("cargo")?;
        let rustc = locate("rustc")?;
        let bin = cargo
            .parent()
            .ok_or("missing toolchain directory")?
            .to_owned();
        if rustc.parent() != Some(&bin) {
            return Err("Cargo and rustc must belong to one installed toolchain".into());
        }
        let apple_tool = |args: &[&str]| -> Result<PathBuf, String> {
            let out = j.invoke(&j.runner, cwd, args, &j.env)?;
            if out.exit_code != Some(0) {
                return Err("active macOS developer tools unavailable".into());
            }
            canonical(Path::new(String::from_utf8_lossy(&out.stdout.kept).trim()))
        };
        let (linker, sdk) = if cfg!(target_os = "macos") {
            (
                apple_tool(&["/usr/bin/xcrun", "--find", "clang"])?,
                Some(apple_tool(&[
                    "/usr/bin/xcrun",
                    "--sdk",
                    "macosx",
                    "--show-sdk-path",
                ])?),
            )
        } else {
            (canonical(Path::new("/usr/bin/cc"))?, None)
        };
        let mut versions = Vec::new();
        for (p, flag) in [(&cargo, "-vV"), (&rustc, "-vV"), (&linker, "--version")] {
            let out = j.invoke(
                &j.runner,
                cwd,
                &[p.to_str().ok_or("non-UTF-8 toolchain path")?, flag],
                &j.env,
            )?;
            if out.exit_code != Some(0) {
                return Err("toolchain version unavailable".into());
            }
            let version = fs::metadata(p)
                .and_then(|m| m.modified())
                .map_err(|_| "toolchain fingerprint unavailable")?;
            versions.push((p, out.stdout.kept, version));
        }
        let Runner::Sandboxed(s) = &j.runner else {
            return Err("required OS sandbox is unavailable".into());
        };
        let identity = key(&(
            versions,
            &sdk,
            s.backend.mechanism(),
            s.profile.unenforced,
            std::env::consts::OS,
            std::env::consts::ARCH,
            env!("CARGO_PKG_VERSION"),
            "recheck-cargo-2:isolated-home:network-off:read-only-sources",
            BUDGET.as_secs(),
        ))?;
        Ok(Self {
            bin,
            linker,
            sdk,
            id: identity,
        })
    }
}

fn validate_graph(
    data: &[u8],
    app: &Path,
    path_and_target: (&str, &str),
    peer: Option<(&Path, &Origin)>,
) -> Result<(), String> {
    let v: Value =
        serde_json::from_slice(data).map_err(|_| "Cargo did not return valid offline metadata")?;
    let list = |v: &Value| {
        v.as_array()
            .cloned()
            .ok_or("incomplete Cargo dependency graph")
    };
    let packages = list(&v["packages"])?;
    let mut root_id = None;
    let mut dep_id = None;
    for p in &packages {
        let manifest = p["manifest_path"]
            .as_str()
            .ok_or("missing resolved package manifest")?;
        let path = canonical(Path::new(manifest))?;
        if !p["source"].is_null()
            || !(path.starts_with(app) || peer.is_some_and(|(dep, _)| path.starts_with(dep)))
        {
            return Err("dependency resolves outside the staged trees".into());
        }
        let text =
            fs::read_to_string(&path).map_err(|_| "staged package manifest is unavailable")?;
        let manifest: toml::Table =
            toml::from_str(&text).map_err(|_| "invalid staged package manifest")?;
        if manifest
            .get("test")
            .and_then(|v| v.as_array())
            .is_some_and(|ts| {
                ts.iter()
                    .any(|t| t.get("harness").and_then(|h| h.as_bool()) == Some(false))
            })
        {
            return Err("custom test harnesses are unsupported".into());
        }
        let ts = list(&p["targets"])?;
        for t in &ts {
            if list(&t["kind"])?
                .iter()
                .any(|k| k == "custom-build" || k == "proc-macro")
            {
                return Err("custom build scripts and procedural macros are unsupported".into());
            }
            let src = canonical(Path::new(
                t["src_path"]
                    .as_str()
                    .ok_or("missing Cargo target source")?,
            ))?;
            if !src.starts_with(path.parent().ok_or("invalid staged package")?) {
                return Err("Cargo target resolves outside its staged package".into());
            }
        }
        let id = p["id"].as_str().ok_or("missing Cargo package ID")?;
        if path == app.join("Cargo.toml") {
            let (test_path, target) = path_and_target;
            if !ts.iter().any(|t| {
                t["src_path"]
                    .as_str()
                    .is_some_and(|p| Path::new(p) == app.join(test_path))
                    && t["name"].as_str() == Some(target)
                    && t["kind"]
                        .as_array()
                        .is_some_and(|k| k.iter().any(|s| s == "test"))
            }) {
                return Err("frozen test is not a Cargo integration test target".into());
            }
            root_id = Some(id);
        }
        if peer.is_some_and(|(dep, o)| path == dep.join("Cargo.toml") && p["name"] == o.package) {
            dep_id = Some(id);
        }
    }
    let a = root_id.ok_or("Cargo did not resolve the staged consumer package")?;
    if v["workspace_default_members"]
        .as_array()
        .is_none_or(|members| members.len() != 1 || members[0] != a)
    {
        return Err("Cargo must select the staged root package alone".into());
    }
    let Some((_, o)) = peer else {
        return Ok(());
    };
    let b = dep_id.ok_or("Cargo did not resolve the selected staged producer package")?;
    let name = o.selection.dependency.replace('-', "_");
    let node = v["resolve"]["nodes"]
        .as_array()
        .and_then(|nodes| nodes.iter().find(|n| n["id"] == a))
        .ok_or("Cargo produced no resolved consumer graph")?;
    let linked = list(&node["deps"])?
        .iter()
        .filter(|d| d["name"] == name && d["pkg"] == b)
        .count();
    if linked != 1 {
        return Err("direct dependency does not resolve uniquely to the staged producer".into());
    }
    Ok(())
}

pub(super) fn graph(
    j: &Job,
    tools: &Tools,
    o: &Origin,
    app: &Path,
    dep: &Path,
    work: &Path,
) -> Result<(Runner, Vec<(String, String)>), String> {
    let target = Path::new(&o.test_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid frozen target")?;
    graph_for(j, tools, (&o.test_path, target), app, Some((dep, o)), work)
}

pub(super) fn graph_for(
    j: &Job,
    tools: &Tools,
    path_and_target: (&str, &str),
    app: &Path,
    peer: Option<(&Path, &Origin)>,
    work: &Path,
) -> Result<(Runner, Vec<(String, String)>), String> {
    fs::create_dir(work).map_err(|_| "private build output is unavailable")?;
    let (mut cage, _) = sandbox::runner(
        work,
        &Config {
            mode: Mode::Required,
            network: Network::Off,
            ..Config::default()
        },
    )
    .map_err(|_| "required offline OS sandbox is unavailable")?;
    let Runner::Sandboxed(s) = &mut cage else {
        return Err("required OS sandbox is unavailable".into());
    };
    s.profile.tmp = work.join("tmp");
    let mut readable: Vec<PathBuf> = [
        "/usr",
        "/bin",
        "/sbin",
        "/lib",
        "/lib64",
        "/dev/null",
        "/dev/urandom",
        "/dev/random",
        "/etc/ld.so.cache",
        "/etc/localtime",
        "/System",
        "/Library/Developer",
        "/Applications/Xcode.app",
    ]
    .into_iter()
    .filter_map(|s| fs::canonicalize(s).ok())
    .collect();
    readable.extend([
        app.to_owned(),
        canonical(work)?,
        tools
            .bin
            .parent()
            .ok_or("toolchain root missing")?
            .to_owned(),
    ]);
    if let Some((dep, _)) = peer {
        readable.push(dep.to_owned());
    }
    if let Some(sdk) = &tools.sdk {
        readable.push(sdk.clone());
    }
    let linker_bin = tools
        .linker
        .parent()
        .ok_or("missing native linker directory")?;
    readable.push(linker_bin.to_owned());
    if j.protected.iter().any(|private| {
        readable
            .iter()
            .any(|allowed| private.starts_with(allowed) || allowed.starts_with(private))
    }) {
        return Err(
            "live project or state overlaps a required toolchain or scratch read root".into(),
        );
    }
    s.profile.readable = Some(readable);
    s.profile.writable = vec![canonical(work)?];
    s.profile.caches.clear();
    s.profile.hidden.clear(); // All user trees already denied by the read allowlist.
    let (fitted, _) =
        sandbox::fit(&s.profile).map_err(|_| "sandbox could not enforce private trial inputs")?;
    if fitted.unenforced.carve || fitted.unenforced.signal_scope {
        return Err("sandbox could not enforce read isolation".into());
    }
    s.profile = fitted;
    let mut env = vec![
        (
            "PATH".into(),
            format!(
                "{}:{}:/usr/bin:/bin:/usr/sbin:/sbin",
                tools.bin.display(),
                linker_bin.display()
            ),
        ),
        ("HOME".into(), work.display().to_string()),
        ("LC_ALL".into(), "C".into()),
        (
            "CARGO_HOME".into(),
            work.join("cargo").display().to_string(),
        ),
        (
            "CARGO_TARGET_DIR".into(),
            work.join("target").display().to_string(),
        ),
        ("CARGO_TERM_COLOR".into(), "never".into()),
        ("CARGO_NET_OFFLINE".into(), "true".into()),
        ("CARGO_INCREMENTAL".into(), "0".into()),
        ("CARGO_BUILD_JOBS".into(), "1".into()),
    ];
    env.push((
        "CARGO_ENCODED_RUSTFLAGS".into(),
        format!("-Clinker={}", tools.linker.display()),
    ));
    if let Some(sdk) = &tools.sdk {
        env.push(("SDKROOT".into(), sdk.display().to_string()));
    }
    let meta = j.invoke(
        &cage,
        app,
        &[
            "cargo",
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--offline",
        ],
        &env,
    )?;
    if meta.exit_code != Some(0) {
        return Err("locked dependency graph could not resolve offline".into());
    }
    validate_graph(&meta.stdout.kept, app, path_and_target, peer)?;
    Ok((cage, env))
}

pub(super) fn observe(
    j: &Job,
    tools: &Tools,
    o: &Origin,
    app: &Path,
    dep: &Path,
    work: &Path,
    log: &Path,
) -> Result<(RecheckObservation, Option<String>), String> {
    let (cage, env) = graph(j, tools, o, app, dep, work)?;
    let target = Path::new(&o.test_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid frozen target")?;
    let args = [
        "cargo",
        "test",
        "--locked",
        "--offline",
        "--test",
        target,
        "--",
        &o.selection.assertion,
        "--exact",
        "--test-threads=1",
    ];
    let result = j.invoke(&cage, app, &args, &env)?;
    let stdout = String::from_utf8_lossy(&result.stdout.kept).into_owned();
    let masked = crate::secrets::mask_out(&format!(
        "{stdout}\n{}",
        String::from_utf8_lossy(&result.stderr.kept)
    ));
    let mut at = masked.len().saturating_sub(8192);
    while !masked.is_char_boundary(at) {
        at += 1;
    }
    crate::feedback::conversation::publish(log, &masked.as_bytes()[at..])
        .map_err(|_| "could not store the private trial log")?;
    let argv: Vec<_> = args.into_iter().map(str::to_owned).collect();
    classify_named(&o.selection.assertion, &o.test_path, &stdout, &argv, result)
}

pub(super) fn classify_named(
    name: &str,
    path: &str,
    stdout: &str,
    argv: &[String],
    result: crate::verify::process::Outcome,
) -> Result<(RecheckObservation, Option<String>), String> {
    let (r, summary) = crate::pipeline::acceptance::classify_outcome(argv, result);
    let class = classify_red(&r, summary.as_ref());
    if collected_count(&r, summary.as_ref()) != Some(1) {
        return Err(match class {
            RedClass::BuildError | RedClass::Absent => "the selected Cargo target did not build",
            RedClass::Timeout => "recheck deadline exhausted",
            _ => "selected assertion was not collected exactly once",
        }
        .into());
    }
    let matches = |suffix: &str| {
        stdout
            .lines()
            .filter(|l| *l == format!("test {name} ... {suffix}"))
            .count()
            == 1
    };
    if class == RedClass::Passed && matches("ok") {
        return Ok((RecheckObservation::Passed, None));
    }
    if class == RedClass::Assertion && matches("FAILED") {
        let mut lines = stdout.lines();
        while let Some(line) = lines.next() {
            if line.starts_with(&format!("thread '{name}'"))
                && let Some((_, at)) = line.split_once(" panicked at ")
                && let Some(position) = at
                    .strip_prefix(&format!("{path}:"))
                    .and_then(|pos| pos.strip_suffix(':'))
                && position
                    .split_once(':')
                    .is_some_and(|(l, c)| l.parse::<u32>().is_ok() && c.parse::<u32>().is_ok())
                && lines.next().is_some_and(|l| l.starts_with("assertion "))
            {
                return Ok((
                    RecheckObservation::AssertionFailed,
                    Some(position.to_owned()),
                ));
            }
        }
    }
    Err("selected frozen assertion did not produce its expected libtest outcome".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verify::process::{Captured, Outcome};
    use std::time::{Duration, SystemTime};
    fn classify(stdout: &str, status: i32) -> Result<(RecheckObservation, Option<String>), String> {
        let result = Outcome {
            exit_code: Some(status),
            timed_out: false,
            spawn_error: None,
            started: SystemTime::now(),
            duration: Duration::ZERO,
            stdout: Captured {
                kept: stdout.as_bytes().into(),
                total: stdout.len(),
            },
            stderr: Default::default(),
            sandbox: Default::default(),
        };
        classify_named("empty_input", "tests/contract.rs", stdout, &[], result)
    }
    #[test]
    fn only_a_collected_frozen_assertion_counts_and_its_location_survives() {
        let fail = |path: &str, msg: &str| {
            format!(
                "test empty_input ... FAILED\nthread 'empty_input' (42) panicked at {path}:\n{msg}\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n"
            )
        };
        assert_eq!(
            classify(
                &fail("tests/contract.rs:8:3", "assertion `left == right` failed"),
                101
            ),
            Ok((RecheckObservation::AssertionFailed, Some("8:3".into())))
        );
        assert_eq!(
            classify(
                &fail("tests/contract.rs:6:5", "assertion `left != right` failed"),
                101
            ),
            Ok((RecheckObservation::AssertionFailed, Some("6:5".into())))
        );
        assert!(classify(&fail("src/lib.rs:8:3", "assertion failed: x"), 101).is_err());
        assert!(
            classify(
                &fail("tests/contract.rs:8:3", "called Option::unwrap on None"),
                101
            )
            .is_err()
        );
        for out in [
            "test result: ok. 0 passed; 0 failed; 1 ignored",
            "test result: ok. 0 passed; 0 failed; 0 ignored; 1 filtered out",
            "test another ... ok\ntest result: ok. 1 passed; 0 failed",
        ] {
            assert!(classify(out, 0).is_err());
        }
    }
}
