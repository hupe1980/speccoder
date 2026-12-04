//! Real Git and sandbox observations through the Code service.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};
use speccoder_runtime::behavior::{Request, compare};

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.name=Example",
            "-c",
            "user.email=example@localhost",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn setup(program: &str, candidate: &str) -> (tempfile::TempDir, Request) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    for dir in ["examples", ".specify/memory", "specs/001-x"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join(".specify/memory/constitution.md"), "# Rules").unwrap();
    fs::write(
        root.join("specs/001-x/tasks.md"),
        "# Tasks\n\n- [ ] T001 Work\n",
    )
    .unwrap();
    fs::write(root.join("speccoder.toml"), "").unwrap();
    let cmd = root.join("examples/behavior.sh");
    fs::write(&cmd, program).unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["switch", "-qc", "speccoder/001-x"]);
    fs::write(cmd, candidate).unwrap();
    git(root, &["commit", "--allow-empty", "-qam", "candidate"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["switch", "-q", "main"]);
    let request = Request {
        feature: Some("001-x".into()),
        base,
        tip,
        scenario: "One public argument".into(),
        input: "a b *".into(),
    };
    (tmp, request)
}

#[test]
fn pinned_programs_run_twice_in_private_with_one_literal_argument() {
    // 136-behavior-diff/SR-001 and 136-behavior-diff/SR-002
    let (tmp, mut req) = setup(
        "printf '%s' \"$1\"",
        "printf '%s' \"$1\"; printf 'changed' >&2",
    );
    let r = tmp.path();
    fs::write(r.join("examples/behavior.sh"), "exit 77").unwrap();
    let status = git(r, &["status", "--porcelain"]);
    let result = serde_json::to_value(compare(r, &req).unwrap()).unwrap();
    assert_eq!(result["same"], false);
    assert_eq!(
        result["base"]["output"],
        json!({"status":0,"stdout":"a b *","stderr":""})
    );
    assert_eq!(result["candidate"]["output"]["stderr"], "changed");
    assert_eq!(result["candidate"]["commit"], req.tip);
    assert_ne!(result["candidate"]["blob"], result["base"]["blob"]);
    assert_eq!(git(r, &["status", "--porcelain"]), status);
    req.base = req.tip.clone();
    assert!(compare(r, &req).err().unwrap().contains("changed"));
}

#[test]
fn equal_status_and_streams_are_observations_and_unstable_output_is_inconclusive() {
    // 136-behavior-diff/SR-002
    let script =
        "if IFS= read -r line < \"$1\"; then printf '%s' \"$line\"; else printf isolated; fi";
    let (tmp, mut req) = setup(script, script);
    let canary = tmp.path().canonicalize().unwrap().join("public-canary.txt");
    fs::write(&canary, "live project content\n").unwrap();
    req.input = canary.display().to_string();
    let result: Value = serde_json::to_value(compare(tmp.path(), &req).unwrap()).unwrap();
    assert_eq!(result["same"], true);
    assert_eq!(result["candidate"]["output"]["stdout"], "isolated");
    let (tmp, req) = setup("printf stable", "printf '%s' \"$$\"");
    assert!(compare(tmp.path(), &req).err().unwrap().contains("varied"));
}

#[test]
fn unsupported_sources_and_oversized_input_are_refused() {
    // 136-behavior-diff/SR-001
    let (tmp, mut req) = setup("true", "true");
    let r = tmp.path();
    req.input = "x".repeat(4097);
    assert!(compare(r, &req).err().unwrap().contains("4096"));
    req.input.clear();
    git(r, &["switch", "-q", "speccoder/001-x"]);
    let file = r.join("examples/behavior.sh");
    fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink("../speccoder.toml", file).unwrap();
    git(r, &["commit", "-qam", "symlink"]);
    req.tip = git(r, &["rev-parse", "HEAD"]);
    git(r, &["switch", "-q", "main"]);
    assert!(compare(r, &req).err().unwrap().contains("regular file"));
}

#[test]
fn bounded_outputs_and_normal_nonzero_exit_are_distinguished() {
    // 136-behavior-diff/SR-002
    let (tmp, req) = setup("exit 3", "exit 4");
    let r = serde_json::to_value(compare(tmp.path(), &req).unwrap()).unwrap();
    assert_eq!(r["base"]["output"]["status"], 3);
    assert_eq!(r["candidate"]["output"]["status"], 4);
    let (tmp, req) = setup(
        "true",
        "i=0; while [ \"$i\" -lt 600 ]; do printf 'public-example-1234'; i=$((i + 1)); done",
    );
    assert!(compare(tmp.path(), &req).err().unwrap().contains("8 KiB"));
}

#[test]
fn readiness_follows_committed_objects_and_shares_run_admission() {
    // 138-review-evidence/SR-001
    let (tmp, mut req) = setup("exit 0", "exit 0");
    let root = tmp.path();
    let readiness = || {
        serde_json::to_value(speccoder_runtime::code::changes(root, Some("001-x")).example).unwrap()
    };
    let file = root.join("examples/behavior.sh");
    fs::write(&file, "exit 42").unwrap();
    assert_eq!(readiness(), json!({"state":"ready","same_script":true}));
    git(root, &["restore", "examples/behavior.sh"]);
    for (contents, expected) in [
        (Some("exit 1".to_owned()), None),
        (Some("x".repeat(65537)), Some("64 KiB")),
        (None, Some("missing")),
    ] {
        git(root, &["switch", "-q", "speccoder/001-x"]);
        if let Some(contents) = contents {
            fs::write(&file, contents).unwrap();
        } else {
            fs::remove_file(&file).unwrap();
        }
        git(root, &["commit", "-qam", "change program"]);
        req.tip = git(root, &["rev-parse", "HEAD"]);
        git(root, &["switch", "-q", "main"]);
        let view = readiness();
        if let Some(message) = expected {
            let why = view["reason"].as_str().unwrap();
            assert!(why.starts_with("Candidate:") && why.contains(message));
            assert_eq!(compare(root, &req).err().as_deref(), Some(why));
        } else {
            assert_eq!(view, json!({"state":"ready","same_script":false}));
        }
    }
}

#[test]
fn checkpoint_shows_follow_up_and_rejects_foreign_or_rewritten_history() {
    // 140-review-checkpoint/SR-001 140-review-checkpoint/SR-002
    use speccoder_runtime::code::{changes, review_delta};

    let (tmp, req) = setup("original\n", "first candidate\n");
    let r = tmp.path();
    let branch = "speccoder/001-x";
    git(r, &["switch", branch]);
    fs::write(r.join("examples/behavior.sh"), "original\n").unwrap();
    git(r, &["commit", "-qam", "restore original contents"]);
    let next = git(r, &["rev-parse", "HEAD"]);
    git(r, &["switch", "main"]);
    fs::write(r.join("examples/behavior.sh"), "dirty checkout\n").unwrap();
    let status = git(r, &["status", "--porcelain"]);
    let read = |from: &str, to: &str| review_delta(r, "001-x", &req.base, from, to);
    fs::write(
        r.join(".git/info/attributes"),
        "examples/behavior.sh diff=numbered\n",
    )
    .unwrap();
    git(r, &["config", "diff.numbered.textconv", "wc -c"]);
    let delta = read(&req.tip, &next).unwrap();
    assert_eq!(delta.files, 1);
    assert!(delta.patch.contains("-first candidate"));
    assert!(delta.patch.contains("+original"));
    assert!(!delta.patch.contains("dirty checkout"));
    assert!(changes(r, Some("001-x")).files.is_empty());
    assert_eq!(read(&req.base, &next).unwrap().files, 0);
    assert!(read(&req.tip, &req.tip).is_err());
    assert!(read(&req.tip[..8], &next).is_err());
    assert!(review_delta(r, "001-x", &req.tip, &req.tip, &next).is_err());
    assert!(review_delta(r, "other", &req.base, &req.tip, &next).is_err());
    git(r, &["tag", "-a", "candidate", &req.tip, "-m", "annotated"]);
    let tag = git(r, &["rev-parse", "refs/tags/candidate"]);
    assert!(read(&tag, &next).is_err());
    assert_eq!(git(r, &["status", "--porcelain"]), status);

    // A replacement line shares the original fork but no longer contains the saved tip.
    git(r, &["switch", "-c", "replacement", &req.base]);
    git(
        r,
        &["commit", "--allow-empty", "-qm", "replacement candidate"],
    );
    let replacement = git(r, &["rev-parse", "HEAD"]);
    git(r, &["branch", "-f", branch, &replacement]);
    git(r, &["switch", "main"]);
    assert!(read(&req.tip, &replacement).is_err());
    assert!(read(&next, &replacement).is_err());
}

#[test]
fn checkpoint_marks_a_truncated_multibyte_patch() {
    use speccoder_runtime::code::{PATCH_LIMIT, review_delta};

    let (tmp, req) = setup("short\n", &"文".repeat(PATCH_LIMIT / 3 + 10));
    let delta = review_delta(tmp.path(), "001-x", &req.base, &req.base, &req.tip).unwrap();
    assert_eq!(delta.files, 1);
    assert!(delta.cut);
    assert!(delta.patch.len() <= PATCH_LIMIT);
}
