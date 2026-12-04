//! Exercise the Code service with an approved local assertion and two real commits.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "fixtures/recheck.rs"]
mod fixture;

use speccoder_core::acceptance::{Decided, PreFrozenAcceptance, Producer, VisibleTest};
use speccoder_core::actions::Via;
use speccoder_runtime::service::code::{NativeRequest, compare_native};
use speccoder_runtime::{oracle, pre_frozen, worktree};
use std::fs;

#[test]
fn approved_assertion_runs_on_both_pinned_implementations() {
    // 139-native-replay/SR-001 139-native-replay/SR-002 139-native-replay/SR-003
    let tmp = tempfile::tempdir().unwrap();
    let f = fixture::seed(tmp.path());
    let app = &f.app;
    let git = |args: &[&str]| fixture::git(app, args);
    let unit = &f.selection.unit;
    let req = &f.selection.requirement;
    let plane = worktree::project_state_dir(&f.state, app);
    let frozen = oracle::load_frozen(&plane, unit, req).unwrap();
    let t = &frozen.tests[0];
    let approval = "sha256:example";
    let record = PreFrozenAcceptance {
        unit: unit.clone(),
        requirement: req.clone(),
        wording_digest: frozen.requirement_sha256.clone(),
        approval_digest: approval.into(),
        visible: vec![VisibleTest {
            path: t.path.clone(),
            sha256: t.sha256.clone(),
            cites: t.scenarios.clone(),
        }],
        held_out_sealed: None,
        producer: Producer::Review,
        decided: Decided {
            by: "tester".into(),
            via: Via::Terminal,
            at: 1,
        },
    };
    pre_frozen::store(
        &plane,
        &record,
        &[(
            t.path.clone(),
            fs::read_to_string(app.join(&t.path)).unwrap(),
        )],
    )
    .unwrap();
    let review = app.join("specs/001-parser/review.json");
    let mut entry: serde_json::Value = serde_json::from_slice(&fs::read(&review).unwrap()).unwrap();
    entry["approval"] = serde_json::json!({"sha256":approval,"mode":"autopilot","by":"tester","via":"terminal","at":1});
    fs::write(&review, serde_json::to_vec(&entry).unwrap()).unwrap();
    fs::write(
        app.join("Cargo.toml"),
        "[package]\nname='app'\nversion='0.1.0'\nedition='2021'\n",
    )
    .unwrap();
    fs::write(
        app.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        app.join("src/lib.rs"),
        "pub fn parse(_: &str) -> Option<&str> { None }",
    )
    .unwrap();
    fs::write(app.join("fixture-helper"), "#!/bin/sh\nexit 0\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(
            app.join("fixture-helper"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    git(&["add", "fixture-helper"]);
    git(&["commit", "-qam", "base"]);
    let base = git(&["rev-parse", "HEAD"]);
    let original = git(&["branch", "--show-current"]);
    let branch = format!("speccoder/{unit}");
    git(&["switch", "-qc", &branch]);
    fs::write(
        app.join("src/lib.rs"),
        r#"pub fn parse(s: &str) -> Option<&str> {
    std::process::Command::new("./fixture-helper").status().ok()?.success().then_some(s)
}"#,
    )
    .unwrap();
    git(&["commit", "-qam", "candidate"]);
    let tip = git(&["rev-parse", "HEAD"]);
    git(&["switch", "-q", &original]);
    let mut request = NativeRequest {
        feature: unit.clone(),
        requirement: req.clone(),
        manifest: frozen.manifest_sha256,
        path: t.path.clone(),
        base,
        tip,
    };
    let run = |r: &NativeRequest| {
        compare_native(app, &f.state, r).map(|c| serde_json::to_value(c).unwrap())
    };
    let observation = run(&request).unwrap();
    assert_eq!(observation["assertion"], "empty_input");
    assert_eq!(observation["base"]["outcome"], "assertion_failed");
    assert_eq!(observation["base"]["executed"], 1);
    assert!(observation["base"]["position"].is_string());
    assert_eq!(observation["candidate"]["outcome"], "passed");
    assert_eq!(observation["candidate"]["executed"], 1);
    assert_eq!(observation["test_sha256"], t.sha256);
    assert_eq!(git(&["status", "--porcelain"]), "");
    request.base.push('0');
    assert!(run(&request).unwrap_err().contains("revisions changed"));
    request.base.pop();
    git(&["switch", "-q", &branch]);
    let manifest = fs::read_to_string(app.join("Cargo.toml")).unwrap();
    fs::write(
        app.join("Cargo.toml"),
        format!("{manifest}autotests=false\n[[test]]\nname='renamed'\npath='tests/contract.rs'\n"),
    )
    .unwrap();
    git(&["commit", "-qam", "rename the Cargo target"]);
    request.tip = git(&["rev-parse", "HEAD"]);
    git(&["switch", "-q", &original]);
    assert!(
        run(&request)
            .unwrap_err()
            .contains("not a Cargo integration test target")
    );
    git(&["switch", "-q", &branch]);
    fs::write(app.join("Cargo.toml"), manifest).unwrap();
    fs::write(app.join(&t.path), "#[test] fn replacement() {}").unwrap();
    git(&["commit", "-qam", "change the assertion"]);
    request.tip = git(&["rev-parse", "HEAD"]);
    git(&["switch", "-q", &original]);
    assert!(run(&request).unwrap_err().contains("contents differ"));
    pre_frozen::remove(&plane, unit, req);
    assert!(run(&request).unwrap_err().contains("unavailable here"));
}
