//! Feedback between projects: an upstream lists what its
//! downstream projects ask of it; its decisions become their statuses; no
//! project's files change because another read or decided on them.

// Test code: panicking on unexpected input is the failure report.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod fake_github;

use speccoder_core::feedback::Status;
use speccoder_runtime::{feedback, welcome};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A project `name` under `parent` whose `speccoder.toml` is `toml`.
fn project(parent: &Path, name: &str, toml: &str) -> PathBuf {
    let r = parent.join(name);
    fs::create_dir_all(r.join(".specify/memory")).unwrap();
    fs::create_dir_all(r.join("specs/001-x")).unwrap();
    fs::write(r.join(".specify/memory/constitution.md"), "# C\n").unwrap();
    fs::write(
        r.join("specs/001-x/tasks.md"),
        "# Tasks\n\n- [ ] T001 Do it\n",
    )
    .unwrap();
    fs::write(r.join("speccoder.toml"), toml).unwrap();
    git(&r, &["init", "-q"]);
    git(&r, &["add", "-A"]);
    git(&r, &["commit", "-q", "-m", "init"]);
    fs::canonicalize(r).unwrap()
}

const OUTBOX: &str = "# For lib\n\n## Open\n\n### AP-1 — retry on 429\n\nPlease retry.\n\n### AP-2 — export the journal\n\nAs JSON.\n";

#[test]
fn an_upstream_sees_what_is_asked_and_its_decisions_become_statuses() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let lib = project(dir.path(), "lib", "");
    let app = project(
        dir.path(),
        "app",
        "[upstream.lib]\npath = \"../lib\"\noutbox = \"FEEDBACK.md\"\n",
    );
    fs::write(app.join("FEEDBACK.md"), OUTBOX).unwrap();
    welcome::remember(&state, &lib, "lib", false);
    welcome::remember(&state, &app, "app", false);
    let before = (
        git(&app, &["status", "--porcelain"]),
        git(&lib, &["status", "--porcelain"]),
    );

    // The upstream lists both, not seen.
    let asked_of_lib = feedback::requests(&state, &lib);
    assert_eq!(asked_of_lib.len(), 2, "{asked_of_lib:#?}");
    assert_eq!(asked_of_lib[0].source, "app");
    assert_eq!(asked_of_lib[0].item.id, "AP-1");
    assert_eq!(asked_of_lib[0].status, Status::NotSeen);

    // The downstream: not seen yet.
    let began = std::time::Instant::now();
    let ups = feedback::asked(&state, &app);
    assert!(
        began.elapsed() < std::time::Duration::from_secs(2),
        "SC-002"
    );
    assert_eq!(ups[0].items[0].status, Status::NotSeen);

    // Decisions in the upstream's own state become the downstream's statuses.
    feedback::decide(
        &state,
        &lib,
        "app",
        "AP-1",
        Status::TakenUp {
            unit: "002-retry".into(),
        },
    )
    .unwrap();
    feedback::decide(
        &state,
        &lib,
        "app",
        "AP-2",
        Status::Declined {
            reason: "out of scope".into(),
        },
    )
    .unwrap();
    let ups = feedback::asked(&state, &app);
    assert_eq!(
        ups[0].items[0].status,
        Status::TakenUp {
            unit: "002-retry".into()
        }
    );
    assert_eq!(
        ups[0].items[1].status,
        Status::Declined {
            reason: "out of scope".into()
        }
    );

    // An agent's word needs a commit of the upstream.
    let head = git(&lib, &["rev-parse", "HEAD"]);
    assert!(feedback::resolve(&state, &lib, "app", "AP-1", "deadbeefdeadbeef").is_err());
    assert!(feedback::resolve(&state, &lib, "app", "AP-1", "--all").is_err());
    let short = feedback::resolve(&state, &lib, "app", "AP-1", &head[..10]).unwrap();
    assert!(head.starts_with(&short));
    let ups = feedback::asked(&state, &app);
    assert_eq!(
        ups[0].items[0].status,
        Status::Fixed {
            commit: short,
            by_agent: true
        }
    );

    // A changed item says so on both sides.
    fs::write(
        app.join("FEEDBACK.md"),
        OUTBOX.replace("As JSON.", "As JSON lines."),
    )
    .unwrap();
    assert!(feedback::asked(&state, &app)[0].items[1].changed);
    assert!(feedback::requests(&state, &lib)[1].changed);

    // No project's files changed.
    fs::write(app.join("FEEDBACK.md"), OUTBOX).unwrap();
    assert_eq!(
        before,
        (
            git(&app, &["status", "--porcelain"]),
            git(&lib, &["status", "--porcelain"])
        )
    );

    // An unknown request is refused.
    assert!(feedback::decide(&state, &lib, "app", "AP-9", Status::NotSeen).is_err());
}

#[test]
fn an_upstream_that_cannot_be_read_keeps_its_last_status() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let lib = project(dir.path(), "lib", "");
    let app = project(
        dir.path(),
        "app",
        "[upstream.lib]\npath = \"../lib\"\noutbox = \"FEEDBACK.md\"\n",
    );
    fs::write(app.join("FEEDBACK.md"), OUTBOX).unwrap();
    welcome::remember(&state, &app, "app", false);
    feedback::decide(
        &state,
        &lib,
        "app",
        "AP-1",
        Status::Bug {
            task: "002-bugfixes/T001".into(),
        },
    )
    .unwrap();
    assert!(matches!(
        feedback::asked(&state, &app)[0].items[0].status,
        Status::Bug { .. }
    ));
    fs::rename(&lib, dir.path().join("moved")).unwrap();
    let s = &feedback::asked(&state, &app)[0].items[0].status;
    match s {
        Status::Unknown { why } => {
            assert!(why.contains("recorded as bug 002-bugfixes/T001"), "{why}")
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_missing_outbox_lists_its_upstream_and_where_to_write() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let app = project(dir.path(), "app", "[upstream.lib]\nrepo = \"you/lib\"\n");
    let ups = feedback::asked(&state, &app);
    assert_eq!(ups.len(), 1);
    assert!(!ups[0].exists);
    assert_eq!(ups[0].outbox, ".speccoder/outbox/lib.md");
    assert_eq!(ups[0].repo.as_deref(), Some("you/lib"));
    // A repo that is not owner/name is refused.
    let bad = project(dir.path(), "bad", "[upstream.lib]\nrepo = \"lib\"\n");
    assert!(feedback::upstreams(&bad).is_err());
}

#[test]
fn an_item_for_a_repository_is_a_prepared_issue_filed_once() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let app = project(
        dir.path(),
        "app",
        "[upstream.lib]\nrepo = \"o/lib\"\noutbox = \"FEEDBACK.md\"\n",
    );
    fs::write(app.join("FEEDBACK.md"), OUTBOX).unwrap();
    let p = feedback::prepared(&state, &app, "lib", "AP-1").unwrap();
    assert_eq!(
        (p.repo.as_str(), p.title.as_str()),
        ("o/lib", "retry on 429")
    );
    assert!(
        p.body.starts_with("Please retry.") && p.body.contains("From app (AP-1) at "),
        "{}",
        p.body
    );
    assert!(
        p.url.starts_with(
            "https://github.com/o/lib/issues/new?title=retry%20on%20429&body=Please%20retry."
        ),
        "{}",
        p.url
    );
    // A text too long for an address is shortened there, never in the issue.
    fs::write(
        app.join("FEEDBACK.md"),
        OUTBOX.replace("Please retry.", &"x".repeat(9000)),
    )
    .unwrap();
    let long = feedback::prepared(&state, &app, "lib", "AP-1").unwrap();
    assert!(
        long.url.len() <= 7000 && long.url.contains("shortened"),
        "{}",
        long.url.len()
    );
    assert!(long.body.len() > 9000);
    fs::write(app.join("FEEDBACK.md"), OUTBOX).unwrap();

    let api = fake_github::serve(vec![(
        "POST /repos/o/lib/issues",
        201,
        r#"{"number":57,"html_url":"https://github.com/o/lib/issues/57"}"#.to_owned(),
    )]);
    let ctx = speccoder_runtime::github::Ctx::fixed(&api.url, Some("t"));
    let (n, _) = feedback::file_issue(&ctx, &state, &app, "lib", "AP-1").unwrap();
    assert_eq!(n, 57);
    let sent = api.requests.lock().unwrap().clone();
    assert!(sent[0].body.contains("retry on 429"), "{:?}", sent[0].body);
    // Never twice; its status says where it is.
    assert!(
        feedback::file_issue(&ctx, &state, &app, "lib", "AP-1")
            .unwrap_err()
            .contains("filed already")
    );
    assert_eq!(api.requests.lock().unwrap().len(), 1);
    assert!(matches!(
        feedback::asked(&state, &app)[0].items[0].status,
        Status::Filed { number: 57, .. }
    ));
}

#[test]
fn an_outbox_stays_in_its_project_and_a_resolve_needs_history() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    // Outside the project, by its setting or through a link.
    let out = project(
        dir.path(),
        "out",
        "[upstream.lib]\npath = \"../lib\"\noutbox = \"../lib/CHANGELOG.md\"\n",
    );
    assert!(
        feedback::upstreams(&out)
            .unwrap_err()
            .contains("inside this project")
    );
    let named = project(dir.path(), "named", "[upstream.\"../x\"]\nrepo = \"o/x\"\n");
    assert!(feedback::upstreams(&named).is_err());
    let lib = project(dir.path(), "lib", "");
    let app = project(dir.path(), "app", "[upstream.lib]\npath = \"../lib\"\n");
    std::os::unix::fs::symlink(&lib, app.join(".speccoder")).unwrap();
    let e = feedback::report_item(&state, &app, "lib", "retry", "Please.").unwrap_err();
    assert!(e.contains("leads out of this project"), "{e}");
    assert!(!lib.join("outbox").exists());

    // A commit of the upstream that is not in its history is refused.
    let app2 = project(
        dir.path(),
        "app2",
        "[upstream.lib]\npath = \"../lib\"\noutbox = \"FEEDBACK.md\"\n",
    );
    fs::write(app2.join("FEEDBACK.md"), OUTBOX).unwrap();
    welcome::remember(&state, &app2, "app2", false);
    git(&lib, &["checkout", "-q", "-b", "side"]);
    fs::write(lib.join("side.txt"), "x").unwrap();
    git(&lib, &["add", "-A"]);
    git(&lib, &["commit", "-q", "-m", "side"]);
    let side = git(&lib, &["rev-parse", "HEAD"]);
    git(&lib, &["checkout", "-q", "main"]);
    let e = feedback::resolve(&state, &lib, "app2", "AP-1", &side).unwrap_err();
    assert!(e.contains("not in this project's history"), "{e}");
}

fn local_pair(dir: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let lib = project(dir, "lib", "");
    let app = project(
        dir,
        "app",
        "[upstream.lib]\npath='../lib'\noutbox='FEEDBACK.md'\n",
    );
    (dir.join("state"), lib, app)
}

fn question<'a>(
    revision: &'a str,
    operation_id: &'a str,
    text: &'a str,
) -> feedback::ReplyInput<'a> {
    feedback::ReplyInput {
        revision,
        operation_id,
        text,
        kind: speccoder_core::feedback::MessageKind::Question,
        parent: None,
    }
}

#[test]
fn report_and_reply_bind_one_request_and_survive_withdrawal() {
    use speccoder_core::feedback::MessageKind;
    let tmp = tempfile::tempdir().unwrap();
    let (state, lib, app) = local_pair(tmp.path());
    let id =
        feedback::report_item(&state, &app, "lib", "Parser", "An empty input stalls.").unwrap();
    let initial = feedback::requests(&state, &lib)
        .pop()
        .unwrap()
        .thread
        .unwrap();
    let (h, rev) = (&initial.handle, &initial.revision);
    let send = || feedback::reply(&state, &lib, h, question(rev, "ask-1", "Which version?"));
    let first = send().unwrap();
    assert_eq!(send().unwrap(), first);
    assert!(
        feedback::reply(&state, &lib, h, question(rev, "ask-1", "Which branch?"))
            .unwrap_err()
            .contains("operation conflict")
    );
    let mine = feedback::asked(&state, &app)[0].items[0]
        .thread
        .clone()
        .unwrap();
    assert_eq!(mine.pending_for, ["source"]);
    let answer = feedback::ReplyInput {
        revision: rev,
        kind: MessageKind::Answer,
        parent: Some(&first.id),
        operation_id: "answer-1",
        text: "Version 7.",
    };
    let answer = feedback::reply(&state, &app, h, answer).unwrap();
    let page = feedback::thread(&state, &lib, h, None).unwrap();
    assert_eq!(page.messages, [first.clone(), answer]);
    assert!(page.summary.pending_for.is_empty());
    assert_eq!(page.messages[0].author, "target");
    assert_eq!(page.messages[1].author, "source");
    let other = project(tmp.path(), "unrelated", "");
    assert!(feedback::thread(&state, &other, h, None).is_err());
    let text = fs::read_to_string(app.join("FEEDBACK.md")).unwrap();
    fs::write(
        app.join("FEEDBACK.md"),
        text.replace("empty input", "single space"),
    )
    .unwrap();
    assert!(
        feedback::reply(&state, &app, h, question(rev, "next", "And now?"))
            .unwrap_err()
            .contains("stale revision")
    );
    let latest = feedback::thread(&state, &app, h, None)
        .unwrap()
        .summary
        .revision;
    assert_ne!(&latest, rev);
    assert!(
        feedback::reply(
            &state,
            &app,
            h,
            question(&latest, "oversize", &"x".repeat(4097))
        )
        .unwrap_err()
        .contains("4096")
    );
    feedback::withdraw(&state, &app, "lib", &id).unwrap();
    let new_id =
        feedback::report_item(&state, &app, "lib", "Parser", "A different issue.").unwrap();
    assert_eq!(id, new_id);
    assert_eq!(send().unwrap(), first);
    assert!(
        feedback::reply(&state, &lib, h, question(rev, "new-op", "Retry?"))
            .unwrap_err()
            .contains("closed thread")
    );
    let fresh = feedback::requests(&state, &lib)
        .pop()
        .unwrap()
        .thread
        .unwrap();
    assert_ne!(&fresh.handle, h);
    assert!(
        feedback::thread(&state, &lib, &fresh.handle, None)
            .unwrap()
            .messages
            .is_empty()
    );
}

#[test]
fn explicit_binding_rejects_stale_or_duplicated_items_and_preserves_markdown() {
    let tmp = tempfile::tempdir().unwrap();
    let (state, lib, app) = local_pair(tmp.path());
    let file = app.join("FEEDBACK.md");
    let md = OUTBOX.replace('\n', "\r\n");
    fs::write(&file, &md).unwrap();
    let item = feedback::asked(&state, &app)[0].items[0].clone();
    assert!(item.thread.is_none());
    assert!(
        feedback::bind(&state, &app, "lib", &item.item.id, "wrong")
            .unwrap_err()
            .contains("stale revision")
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), md);
    let dup = format!("{md}\r\n### AP-1 — Another\r\n\r\nB.\r\n");
    fs::write(&file, &dup).unwrap();
    assert!(
        feedback::bind(&state, &app, "lib", &item.item.id, &item.item.digest)
            .unwrap_err()
            .contains("ambiguous request id")
    );
    fs::write(&file, &md).unwrap();
    welcome::remember(&state, &app, "app", false);
    let status = Status::TakenUp {
        unit: "001-retry".into(),
    };
    feedback::decide(&state, &lib, "app", &item.item.id, status.clone()).unwrap();
    let bound = feedback::bind(&state, &app, "lib", &item.item.id, &item.item.digest).unwrap();
    assert_eq!(feedback::asked(&state, &app)[0].items[0].status, status);
    assert_eq!(
        feedback::thread(&state, &lib, &bound.handle, None)
            .unwrap()
            .status,
        status
    );
    let repeated = feedback::bind(&state, &app, "lib", &item.item.id, &item.item.digest).unwrap();
    assert_eq!(repeated.handle, bound.handle);
    let marked = fs::read_to_string(&file).unwrap();
    let marker = format!("<!-- speccoder-thread: {} -->\r\n", bound.handle);
    assert_eq!(marked.replace(&marker, ""), md);
    fs::write(
        &file,
        marked.replace("As JSON.", &format!("{marker}As JSON.")),
    )
    .unwrap();
    assert!(
        feedback::reply(
            &state,
            &lib,
            &bound.handle,
            question(&bound.revision, "tamper", "?")
        )
        .unwrap_err()
        .contains("ambiguous")
    );
}

#[test]
fn corruption_and_missing_peer_never_look_like_a_clean_inbox() {
    let tmp = tempfile::tempdir().unwrap();
    let (state, lib, app) = local_pair(tmp.path());
    feedback::report_item(&state, &app, "lib", "F", "Body").unwrap();
    let info = feedback::requests(&state, &lib)
        .pop()
        .unwrap()
        .thread
        .unwrap();
    let h = &info.handle;
    let sent = feedback::reply(
        &state,
        &lib,
        h,
        question(&info.revision, "first", "Which input?"),
    )
    .unwrap();
    let known = feedback::thread(&state, &app, h, None).unwrap();
    fs::rename(&lib, tmp.path().join("moved")).unwrap();
    let missing = feedback::thread(&state, &app, h, None).unwrap();
    assert_eq!(missing.messages.as_slice(), std::slice::from_ref(&sent));
    assert!(!missing.summary.peer_available);
    assert!(missing.summary.last_observed_at >= known.summary.last_observed_at);
    assert!(feedback::reply(&state, &app, h, question(&info.revision, "late", "Which?")).is_err());
    fs::rename(tmp.path().join("moved"), &lib).unwrap();
    fs::rename(&app, tmp.path().join("offline-app")).unwrap();
    let inbox = feedback::requests(&state, &lib);
    assert_eq!(inbox.len(), 1);
    let known = inbox[0].thread.as_ref().unwrap();
    assert_eq!(&known.handle, h);
    assert!(!known.peer_available);
    fs::rename(tmp.path().join("offline-app"), &app).unwrap();
    let ledger = speccoder_runtime::worktree::project_state_dir(&state, &lib).join("feedback.json");
    fs::write(&ledger, "{broken").unwrap();
    let corrupt = feedback::thread(&state, &app, h, None).unwrap();
    assert!(!corrupt.summary.peer_available);
    assert!(
        corrupt
            .summary
            .problem
            .unwrap()
            .contains("unreadable target store")
    );
    assert!(feedback::reply(&state, &app, h, question(&info.revision, "late", "Which?")).is_err());
    assert_eq!(fs::read_to_string(ledger).unwrap(), "{broken");
}

#[test]
fn feedback_writer_subprocess() {
    let Some(dir) = std::env::var_os("SPECCODER_FEEDBACK_TEST_DIR") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let op = std::env::var("SPECCODER_FEEDBACK_TEST_OP").unwrap();
    let h = std::env::var("SPECCODER_FEEDBACK_TEST_THREAD").unwrap();
    let revision = std::env::var("SPECCODER_FEEDBACK_TEST_REVISION").unwrap();
    feedback::reply(
        &dir.join("state"),
        &dir.join("lib"),
        &h,
        question(&revision, &op, "Which input?"),
    )
    .unwrap();
    // Simulate process death after the authoritative file was published,
    // before a transport could flush the successful receipt to its caller.
    std::process::exit(19);
}

#[test]
fn distinct_processes_publish_once_and_retrieve_their_original_receipt() {
    let tmp = tempfile::tempdir().unwrap();
    let (state, lib, app) = local_pair(tmp.path());
    feedback::report_item(&state, &app, "lib", "F", "Body").unwrap();
    let info = feedback::requests(&state, &lib)
        .pop()
        .unwrap()
        .thread
        .unwrap();
    let ops = ["same", "same", "second", "third", "fourth"];
    let mut children: Vec<_> = ops
        .iter()
        .map(|op| {
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "feedback_writer_subprocess"])
                .env("SPECCODER_FEEDBACK_TEST_DIR", tmp.path())
                .env("SPECCODER_FEEDBACK_TEST_THREAD", &info.handle)
                .env("SPECCODER_FEEDBACK_TEST_REVISION", &info.revision)
                .env("SPECCODER_FEEDBACK_TEST_OP", op)
                .spawn()
                .unwrap()
        })
        .collect();
    for child in &mut children {
        assert_eq!(child.wait().unwrap().code(), Some(19));
    }
    let page = feedback::thread(&state, &lib, &info.handle, None).unwrap();
    assert_eq!(page.messages.len(), 4);
    for (i, m) in page.messages.iter().enumerate() {
        assert_eq!(m.sequence, i as u64 + 1);
    }
    let before = page
        .messages
        .iter()
        .find(|m| m.operation_id == "same")
        .unwrap();
    let after = feedback::reply(
        &state,
        &lib,
        &info.handle,
        question(&info.revision, "same", "Which input?"),
    )
    .unwrap();
    assert_eq!(&after, before);
}

#[test]
fn same_named_projects_cannot_answer_or_read_each_others_request() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join("state");
    let lib = project(tmp.path(), "lib", "");
    let projects: Vec<_> = ["one", "two"]
        .into_iter()
        .map(|name| {
            let p = tmp.path().join(name);
            fs::create_dir(&p).unwrap();
            let app = project(&p, "app", "[upstream.lib]\npath='../../lib'\n");
            assert_eq!(
                feedback::report_item(&state, &app, "lib", "Empty input", "Fails.").unwrap(),
                "FB-1"
            );
            app
        })
        .collect();
    let incoming = feedback::requests(&state, &lib);
    assert_eq!(incoming.len(), 2);
    assert_eq!(incoming[0].source, incoming[1].source);
    let req = incoming
        .iter()
        .find(|r| Path::new(&r.path) == projects[0])
        .unwrap();
    let t = req.thread.as_ref().unwrap();
    feedback::reply(
        &state,
        &lib,
        &t.handle,
        question(&t.revision, "details", "Which version?"),
    )
    .unwrap();
    assert!(feedback::thread(&state, &projects[1], &t.handle, None).is_err());
    assert!(
        feedback::reply(
            &state,
            &projects[1],
            &t.handle,
            question(&t.revision, "spy", "Read?")
        )
        .is_err()
    );
    assert!(
        feedback::asked(&state, &projects[1])[0].items[0]
            .thread
            .as_ref()
            .unwrap()
            .pending_for
            .is_empty()
    );
    assert!(
        feedback::decide(&state, &lib, "app", "FB-1", Status::NotSeen)
            .unwrap_err()
            .contains("two projects")
    );
}

#[test]
fn reply_masks_before_publishing_and_counts_utf8_bytes() {
    let tmp = tempfile::tempdir().unwrap();
    let (state, lib, app) = local_pair(tmp.path());
    feedback::report_item(&state, &app, "lib", "F", "Body").unwrap();
    let t = feedback::requests(&state, &lib)
        .pop()
        .unwrap()
        .thread
        .unwrap();
    let canary = "feedback-runtime-canary-SR3";
    speccoder_runtime::secrets::register("FEEDBACK_TEST_CANARY", canary);
    let sent = feedback::reply(
        &state,
        &lib,
        &t.handle,
        question(&t.revision, "secret", canary),
    )
    .unwrap();
    let disk = fs::read_to_string(
        speccoder_runtime::worktree::project_state_dir(&state, &lib).join("feedback.json"),
    )
    .unwrap();
    let page =
        serde_json::to_string(&feedback::thread(&state, &app, &t.handle, None).unwrap()).unwrap();
    for content in [sent.text.as_str(), disk.as_str(), page.as_str()] {
        assert!(!content.contains(canary));
        assert!(content.contains("[redacted:FEEDBACK_TEST_CANARY]"));
    }
    let full = "é".repeat(2048);
    assert_eq!(
        feedback::reply(
            &state,
            &app,
            &t.handle,
            question(&t.revision, "full", &full)
        )
        .unwrap()
        .text
        .len(),
        4096
    );
    assert!(
        feedback::reply(
            &state,
            &app,
            &t.handle,
            question(&t.revision, "excess", &format!("{full}x"))
        )
        .unwrap_err()
        .contains("4096")
    );
}

#[test]
fn paged_snapshot_remains_stable_across_new_questions() {
    let tmp = tempfile::tempdir().unwrap();
    let (state, lib, app) = local_pair(tmp.path());
    feedback::report_item(&state, &app, "lib", "F", "Body").unwrap();
    let info = feedback::requests(&state, &lib)
        .pop()
        .unwrap()
        .thread
        .unwrap();
    for n in 1..=51 {
        feedback::reply(
            &state,
            &lib,
            &info.handle,
            question(&info.revision, &format!("op-{n}"), "Question"),
        )
        .unwrap();
    }
    let first = feedback::thread(&state, &app, &info.handle, None).unwrap();
    assert_eq!(first.messages.len(), 50);
    let cursor = first.next_cursor.unwrap();
    feedback::reply(
        &state,
        &app,
        &info.handle,
        question(&info.revision, "later", "App question first alphabetically"),
    )
    .unwrap();
    let rest = feedback::thread(&state, &app, &info.handle, Some(&cursor)).unwrap();
    assert_eq!(rest.messages.len(), 1);
    assert_eq!(rest.messages[0].operation_id, "op-51");
    assert!(rest.next_cursor.is_none());
    let mine = speccoder_runtime::worktree::project_state_dir(&state, &lib).join("feedback.json");
    fs::write(mine, "bad snapshot").unwrap();
    assert!(
        feedback::thread(&state, &app, &info.handle, Some(&cursor))
            .unwrap_err()
            .contains("snapshot unavailable")
    );
}

#[test]
fn old_questions_remain_history_when_the_request_revision_changes() {
    let dir = tempfile::tempdir().unwrap();
    let (state, lib, app) = local_pair(dir.path());
    feedback::report_item(&state, &app, "lib", "Parsing", "Fails on empty input.").unwrap();
    let old = feedback::requests(&state, &lib)
        .pop()
        .unwrap()
        .thread
        .unwrap();
    let q = feedback::reply(
        &state,
        &lib,
        &old.handle,
        question(&old.revision, "details", "Which version?"),
    )
    .unwrap();
    let file = app.join("FEEDBACK.md");
    let md = fs::read_to_string(&file).unwrap();
    fs::write(file, md.replace("empty input", "single space")).unwrap();
    let current = feedback::asked(&state, &app)[0].items[0]
        .thread
        .clone()
        .unwrap();
    assert_ne!(current.revision, old.revision);
    assert!(current.pending_for.is_empty());
    let received = feedback::thread(&state, &app, &current.handle, None).unwrap();
    assert_eq!(received.messages.as_slice(), std::slice::from_ref(&q));
    let mismatched = feedback::ReplyInput {
        revision: &current.revision,
        operation_id: "late",
        kind: speccoder_core::feedback::MessageKind::Answer,
        parent: Some(&q.id),
        text: "v1",
    };
    assert!(
        feedback::reply(&state, &app, &current.handle, mismatched)
            .unwrap_err()
            .contains("mismatched parent")
    );
    assert_eq!(
        feedback::thread(&state, &lib, &current.handle, None)
            .unwrap()
            .messages
            .len(),
        1
    );
}

#[path = "fixtures/recheck.rs"]
mod recheck_fixture;

#[test]
fn consumer_recheck_recovers_an_interrupted_trial_and_publishes_one_receipt() {
    use speccoder_core::actions::{Runnable, Via};
    use speccoder_core::feedback::{RecheckMode, RecheckState, RecheckVerdict};
    use speccoder_runtime::actions::{Dispatch, perform_in};
    use std::sync::{Arc, atomic::AtomicBool};

    let dir = tempfile::tempdir().unwrap();
    let f = recheck_fixture::seed(dir.path());
    let tasks = f.app.join("specs/001-parser/tasks.md");
    let before_tasks = fs::read(&tasks).unwrap();
    let plane = speccoder_runtime::worktree::project_state_dir(&f.state, &f.app);
    let grants = plane.join(speccoder_runtime::approvals::FILE);
    let approvals = b"{\"tasks\":{}}";
    fs::write(&grants, approvals).unwrap();
    let oracle =
        speccoder_runtime::oracle::dir(&plane, &f.selection.unit, &f.selection.requirement)
            .join("frozen.json");
    let frozen = fs::read(&oracle).unwrap();
    let id = feedback::report_with_check(
        &f.state,
        &f.app,
        "codec",
        "Empty input fails",
        "Check the consumer parser",
        &f.selection,
    )
    .unwrap();
    let requests = feedback::requests(&f.state, &f.producer);
    let handle = &requests[0].thread.as_ref().unwrap().handle;
    let check = |mode, key| feedback::recheck(&f.state, &f.app, handle, mode, key);
    assert!(check(RecheckMode::Preview, None).is_err());
    feedback::resolve(&f.state, &f.producer, "app", &id, &f.candidate).unwrap();

    let preview = check(RecheckMode::Preview, None).unwrap();
    assert_eq!(preview.state, RecheckState::Ready);
    assert_eq!(preview.adoption.as_ref(), Some(&f.baseline));
    assert_ne!(preview.baseline_commit, preview.candidate);
    let mut changed: serde_json::Value = serde_json::from_slice(&frozen).unwrap();
    changed["tests"][0]["sha256"] = "sha256:changed".into();
    fs::write(&oracle, changed.to_string()).unwrap();
    assert!(
        check(RecheckMode::Run, Some(&preview.input_key))
            .unwrap_err()
            .contains("oracle")
    );
    fs::write(&oracle, &frozen).unwrap();
    assert!(check(RecheckMode::Run, Some("stale")).is_err());
    assert!(
        feedback::recheck(
            &f.state,
            &f.producer,
            handle,
            RecheckMode::Run,
            Some(&preview.input_key)
        )
        .is_err()
    );

    let action = Runnable::FeedbackRecheck {
        handle: handle.clone(),
        input_key: preview.input_key.clone(),
        retry: false,
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let ledger =
        speccoder_runtime::worktree::project_state_dir(&f.state, &f.app).join("feedback.json");
    std::thread::scope(|scope| {
        let mut dispatch = Dispatch::new(&action, Via::Web);
        dispatch.options.cancel = Some(Arc::clone(&cancel));
        let running = scope.spawn(|| perform_in(&f.app, None, dispatch, Some(&f.state)));
        // Wait for durable admission so cancellation exercises recovery after a claim.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        loop {
            let admitted = fs::read(&ledger)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                .is_some_and(|l| l["trials"][handle][&preview.input_key]["state"] == "started");
            if admitted || running.is_finished() || std::time::Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        cancel.store(true, std::sync::atomic::Ordering::Release);
        let stopped = running.join().unwrap();
        assert!(
            stopped.message().contains("cancel"),
            "{}",
            stopped.message()
        );
    });
    assert_eq!(
        check(RecheckMode::Preview, None).unwrap().state,
        RecheckState::Interrupted
    );
    assert!(
        check(RecheckMode::Run, Some(&preview.input_key))
            .unwrap_err()
            .contains("retry")
    );
    assert!(
        feedback::thread(&f.state, &f.producer, handle, None)
            .unwrap()
            .rechecks
            .is_empty()
    );

    let done = check(RecheckMode::Retry, Some(&preview.input_key)).unwrap();
    let receipt = done.receipt.unwrap();
    assert_eq!(receipt.verdict, RecheckVerdict::Confirmed, "{receipt:?}");
    assert_eq!(receipt.observations.len(), 4);
    assert_eq!(receipt.scenario, f.selection.scenario);
    let replay = check(RecheckMode::Run, Some(&preview.input_key)).unwrap();
    assert_eq!(replay.receipt.as_ref(), Some(&receipt));
    let thread = feedback::thread(&f.state, &f.producer, handle, None).unwrap();
    assert_eq!(thread.rechecks, [receipt]);
    assert!(thread.messages.is_empty());
    assert_eq!(
        recheck_fixture::git(&f.codec, &["rev-parse", "HEAD"]),
        f.baseline
    );
    assert_eq!(fs::read(&tasks).unwrap(), before_tasks);

    recheck_fixture::git(&f.codec, &["checkout", "--detach", &f.candidate]);
    let adopted = check(RecheckMode::Preview, None).unwrap();
    assert_eq!(adopted.adoption.as_ref(), Some(&f.candidate));
    assert_eq!(adopted.input_key, preview.input_key);
    assert!(adopted.receipt.is_some());
    feedback::resolve(&f.state, &f.producer, "app", &id, &f.broken).unwrap();
    assert!(check(RecheckMode::Run, Some(&preview.input_key)).is_err());
    feedback::withdraw(&f.state, &f.app, "codec", &id).unwrap();
    assert!(check(RecheckMode::Run, Some(&preview.input_key)).is_err());
    assert_eq!(fs::read(&tasks).unwrap(), before_tasks);
    assert_eq!(fs::read(grants).unwrap(), approvals);
    assert_eq!(fs::read(oracle).unwrap(), frozen);
}

#[test]
fn thread_pages_freeze_the_consumers_receipt_sequence_across_peer_reads() {
    let dir = tempfile::tempdir().unwrap();
    let (state, producer, consumer) = local_pair(dir.path());
    feedback::report_item(&state, &consumer, "lib", "Request", "Body").unwrap();
    let handle = feedback::requests(&state, &producer)
        .pop()
        .unwrap()
        .thread
        .unwrap()
        .handle;
    // Seed completed receipts directly to exercise a full page without compiling 51 Cargo pairs.
    let append = |root: &Path, sequence: u64| {
        let path =
            speccoder_runtime::worktree::project_state_dir(&state, root).join("feedback.json");
        let mut ledger: serde_json::Value = fs::read(&path).ok().map_or_else(
            || serde_json::json!({}),
            |b| serde_json::from_slice(&b).unwrap(),
        );
        let key = format!("{sequence:064x}");
        ledger["trials"][&handle][&key] = serde_json::json!({
            "state": "completed", "sequence": sequence,
            "receipt": { "input_key": key, "source_commit": "source", "baseline_commit": "baseline",
                "candidate": sequence.to_string(), "scenario": "US1-1", "assertion": "contract", "observations": [],
                "verdict": "inconclusive", "reason": "fixture" }
        });
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, serde_json::to_vec(&ledger).unwrap()).unwrap();
    };
    append(&producer, 900);
    for sequence in 1..=51 {
        append(&consumer, sequence);
    }
    let first = feedback::thread(&state, &producer, &handle, None).unwrap();
    assert_eq!(first.rechecks.len(), 50);
    assert_eq!(first.rechecks[0].candidate, "51");
    assert_eq!(first.rechecks[49].candidate, "2");
    append(&consumer, 52);
    let tail = feedback::thread(&state, &producer, &handle, first.next_cursor.as_deref()).unwrap();
    assert_eq!(tail.rechecks.len(), 1);
    assert_eq!(tail.rechecks[0].candidate, "1");
    assert!(tail.next_cursor.is_none());
    assert_eq!(
        feedback::thread(&state, &producer, &handle, None)
            .unwrap()
            .rechecks[0]
            .candidate,
        "52"
    );
}
