//! Exercise the real sandboxed Cargo runner through the feedback entry points.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "fixtures/recheck.rs"]
mod fixture;

use speccoder_core::feedback::{RecheckMode, RecheckVerdict};
use speccoder_runtime::feedback;
use std::fs;

#[test]
fn offline_two_repository_trials_check_the_original_assertion_and_leave_both_projects_untouched() {
    let tmp = tempfile::tempdir().unwrap();
    let f = fixture::seed(tmp.path());
    feedback::report_with_check(
        &f.state,
        &f.app,
        "codec",
        "Empty input",
        "Fails the original frozen check",
        &f.selection,
    )
    .unwrap();
    let row = feedback::requests(&f.state, &f.producer).pop().unwrap();
    let h = &row.thread.unwrap().handle;
    let head = fixture::git(&f.app, &["rev-parse", "HEAD"]);
    let outbox = fs::read(f.app.join("FEEDBACK.md")).unwrap();
    for (candidate, verdict) in [
        (&f.candidate, RecheckVerdict::Confirmed),
        (&f.unrelated, RecheckVerdict::StillFailing),
        (&f.broken, RecheckVerdict::Inconclusive),
    ] {
        feedback::resolve(
            &f.state,
            &f.producer,
            f.app.to_str().unwrap(),
            &row.item.id,
            candidate,
        )
        .unwrap();
        let pre = feedback::recheck(&f.state, &f.app, h, RecheckMode::Preview, None).unwrap();
        let run =
            feedback::recheck(&f.state, &f.app, h, RecheckMode::Run, Some(&pre.input_key)).unwrap();
        let receipt = run.receipt.unwrap();
        if receipt.verdict != verdict {
            let plane = speccoder_runtime::worktree::project_state_dir(&f.state, &f.app);
            for dir in fs::read_dir(plane.join("feedback-recheck-evidence"))
                .into_iter()
                .flatten()
                .flatten()
            {
                for file in fs::read_dir(dir.path()).unwrap().flatten() {
                    eprintln!("{}", fs::read_to_string(file.path()).unwrap());
                }
            }
        }
        assert_eq!(receipt.verdict, verdict, "{receipt:?}");
    }
    assert_eq!(fixture::git(&f.app, &["rev-parse", "HEAD"]), head);
    assert_eq!(fixture::git(&f.codec, &["rev-parse", "HEAD"]), f.baseline);
    assert_eq!(fixture::git(&f.producer, &["rev-parse", "HEAD"]), f.broken);
    for p in [&f.codec, &f.producer] {
        assert!(fixture::git(p, &["status", "--porcelain"]).is_empty());
    }
    assert_eq!(fs::read(f.app.join("FEEDBACK.md")).unwrap(), outbox);
}

#[test]
fn report_refuses_an_unresolvable_offline_graph_before_writing_an_outbox() {
    let dir = tempfile::tempdir().unwrap();
    let f = fixture::seed(dir.path());
    let manifest = f.app.join("Cargo.toml");
    let mut body = fs::read_to_string(&manifest).unwrap();
    body.push_str("unavailable={ version='=0.0.0' }\n");
    fs::write(manifest, body).unwrap();
    fixture::git(&f.app, &["add", "Cargo.toml"]);
    fixture::git(&f.app, &["commit", "-qm", "missing offline dependency"]);
    let why = feedback::report_with_check(
        &f.state,
        &f.app,
        "codec",
        "Missing cache",
        "private fixture",
        &f.selection,
    )
    .unwrap_err();
    assert!(why.contains("offline"), "{why}");
    assert!(!f.app.join("FEEDBACK.md").exists());
}

#[test]
fn an_already_green_baseline_refuses_confirmation_and_skips_the_candidate() {
    let dir = tempfile::tempdir().unwrap();
    let f = fixture::seed(dir.path());
    fixture::git(&f.codec, &["checkout", "--detach", "-q", &f.candidate]);
    feedback::report_with_check(
        &f.state,
        &f.app,
        "codec",
        "Already green",
        "Repeat the original check",
        &f.selection,
    )
    .unwrap();
    let row = feedback::requests(&f.state, &f.producer).pop().unwrap();
    let h = &row.thread.unwrap().handle;
    feedback::resolve(
        &f.state,
        &f.producer,
        f.app.to_str().unwrap(),
        &row.item.id,
        &f.candidate,
    )
    .unwrap();
    let pre = feedback::recheck(&f.state, &f.app, h, RecheckMode::Preview, None).unwrap();
    let run =
        feedback::recheck(&f.state, &f.app, h, RecheckMode::Run, Some(&pre.input_key)).unwrap();
    let receipt = run.receipt.unwrap();
    use speccoder_core::feedback::RecheckObservation::Passed;
    assert_eq!(receipt.observations, [Passed, Passed]);
    assert_eq!(receipt.verdict, RecheckVerdict::Inconclusive);
    assert!(receipt.reason.unwrap().contains("baseline"));
}
