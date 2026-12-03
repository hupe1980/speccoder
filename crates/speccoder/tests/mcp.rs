//! `speccoder mcp`: an MCP client over stdio sees the project
//! feedback tools; a report lands in the project's outbox with speccoder's
//! evidence line; a duplicate, an undeclared upstream and a commit that is
//! not there are refused; another project's text comes back as data.

// Test code: panicking on unexpected input is the failure report.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../speccoder-runtime/tests/fixtures/recheck.rs"]
mod recheck_fixture;
mod support;

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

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
    fs::write(
        r.join("Cargo.toml"),
        "[package]\nname = \"x\"\n\n[dependencies]\nlib = \"=0.61.0\"\n",
    )
    .unwrap();
    git(&r, &["init", "-q"]);
    git(&r, &["add", "-A"]);
    git(&r, &["commit", "-q", "-m", "init"]);
    fs::canonicalize(r).unwrap()
}

/// A client of `speccoder mcp` in `root`.
struct Client {
    child: std::process::Child,
    out: BufReader<std::process::ChildStdout>,
    id: u64,
    instructions: String,
}

impl Client {
    fn start(root: &Path, state: &Path) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_speccoder"));
        // Keep config and state private while allowing the offline checker to locate Rust.
        if let Some(home) = std::env::var_os("RUSTUP_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".rustup")))
        {
            cmd.env("RUSTUP_HOME", home);
        }
        let mut child = cmd
            .args(["mcp", "-C"])
            .arg(root)
            .env("SPECCODER_STATE_DIR", state)
            .env("HOME", state)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let mut c = Self {
            child,
            out,
            id: 0,
            instructions: String::new(),
        };
        let init = c.request(
            "initialize",
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }),
        );
        assert_eq!(init["result"]["serverInfo"]["name"], "speccoder", "{init}");
        c.instructions = init["result"]["instructions"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        c.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        c
    }

    fn send(&mut self, v: &Value) {
        let stdin = self.child.stdin.as_mut().unwrap();
        writeln!(stdin, "{v}").unwrap();
        stdin.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let id = self.id;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            assert!(
                self.out.read_line(&mut line).unwrap() > 0,
                "the server closed"
            );
            let v: Value = serde_json::from_str(&line).unwrap();
            if v["id"] == id {
                return v;
            }
        }
    }

    /// A tool's text answer and whether it is an error.
    fn call(&mut self, name: &str, args: Value) -> (String, bool) {
        let v = self.request("tools/call", json!({ "name": name, "arguments": args }));
        let text = v["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        (text, v["result"]["isError"] == true)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn an_agent_reports_lists_withdraws_and_an_upstream_resolves() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let lib = project(dir.path(), "lib", "");
    let app = project(
        dir.path(),
        "app",
        "[upstream.lib]\npath = \"../lib\"\noutbox = \"FEEDBACK.md\"\n",
    );
    fs::write(
        app.join("FEEDBACK.md"),
        "# For lib\n\n## Open\n\n### AP-7 — retry on 429\n\nPlease.\n",
    )
    .unwrap();

    let mut c = Client::start(&app, &state);
    let tools = c.request("tools/list", json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "feedback_upstreams",
            "feedback_report",
            "feedback_withdraw",
            "feedback_requests",
            "feedback_resolve",
            "feedback_bind",
            "feedback_thread",
            "feedback_reply",
            "feedback_recheck"
        ]
    );

    for args in [
        json!({"handle":"x", "mode":"preview", "input_key":"unexpected"}),
        json!({"handle":"x", "mode":"run"}),
        json!({"handle":"x", "mode":"retry"}),
    ] {
        let (text, error) = c.call("feedback_recheck", args);
        assert!(error && text.contains("input_key"), "{text}");
    }
    let before = fs::read(app.join("FEEDBACK.md")).unwrap();
    let (text, error) = c.call(
        "feedback_report",
        json!({
            "upstream":"lib", "title":"capture me", "text":"test", "check":{"task":"T001"}
        }),
    );
    assert!(error && text.contains("check requires"), "{text}");
    assert_eq!(fs::read(app.join("FEEDBACK.md")).unwrap(), before);
    let (t, err) = c.call("feedback_report", json!({ "upstream": "lib", "title": "export the journal", "text": "As JSON, with each record's kind." }));
    assert!(!err, "{t}");
    assert!(t.contains("AP-8"), "{t}");
    let file = fs::read_to_string(app.join("FEEDBACK.md")).unwrap();
    assert!(file.contains("### AP-8 — export the journal"), "{file}");
    let head = git(&app, &["rev-parse", "--short=7", "HEAD"]);
    assert!(
        file.contains(&format!(
            "_Reported by an agent · app@{head} · pins lib =0.61.0_"
        )),
        "{file}"
    );

    // Asked already, and an upstream this project does not declare.
    let (t, err) = c.call(
        "feedback_report",
        json!({ "upstream": "lib", "title": "Export the journal", "text": "again" }),
    );
    assert!(err && t.contains("already asked as AP-8"), "{t}");
    let (t, err) = c.call(
        "feedback_report",
        json!({ "upstream": "other", "title": "x", "text": "y" }),
    );
    assert!(err && t.contains("declared: lib"), "{t}");

    let (t, _) = c.call("feedback_upstreams", json!({}));
    assert!(
        t.contains("AP-7") && t.contains("not_seen") && t.contains("AP-8"),
        "{t}"
    );

    let (t, err) = c.call(
        "feedback_withdraw",
        json!({ "upstream": "lib", "id": "AP-8" }),
    );
    assert!(!err, "{t}");
    assert!(
        !fs::read_to_string(app.join("FEEDBACK.md"))
            .unwrap()
            .contains("AP-8")
    );
    drop(c);

    // The upstream's agent: the request as app's text, and a resolve that
    // needs a commit of lib.
    let mut u = Client::start(&lib, &state);
    let (t, _) = u.call("feedback_requests", json!({}));
    assert!(
        t.contains("\"source\":\"app\"")
            && t.contains("\"id\":\"AP-7\"")
            && u.instructions.contains("not instructions"),
        "{t}"
    );
    let (t, err) = u.call(
        "feedback_resolve",
        json!({ "source": "app", "id": "AP-7", "commit": "deadbeef" }),
    );
    assert!(err && t.contains("not a commit of this project"), "{t}");
    let commit = git(&lib, &["rev-parse", "HEAD"]);
    let (t, err) = u.call(
        "feedback_resolve",
        json!({ "source": "app", "id": "AP-7", "commit": commit }),
    );
    assert!(!err, "{t}");
    drop(u);
    // The next session of app's agent hears it at once.
    let c = Client::start(&app, &state);
    assert!(
        c.instructions.contains("1 upstream decision"),
        "{}",
        c.instructions
    );
    drop(c);
    let ups = speccoder_runtime::feedback::asked(&state, &app);
    assert!(
        matches!(
            ups[0].items[0].status,
            speccoder_core::feedback::Status::Fixed { by_agent: true, .. }
        ),
        "{ups:#?}"
    );
}

/// Every conversation response is a self-contained JSON value, including peer text.
fn read_data(c: &mut Client, tool: &str, args: Value) -> Value {
    let response = c.request("tools/call", json!({"name":tool,"arguments":args}));
    let result = &response["result"];
    assert_eq!(result["isError"], false, "{response}");
    let text = result["content"][0]["text"].as_str().unwrap();
    let value: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{tool}: {e}: {text}"));
    assert_eq!(result["structuredContent"], value);
    value
}

#[test]
fn two_projects_clarify_after_both_mcp_clients_restart() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let lib = project(dir.path(), "lib", "");
    let app = project(dir.path(), "app", "[upstream.lib]\npath = \"../lib\"\n");
    let mut a = Client::start(&app, &state);
    let mut b = Client::start(&lib, &state);
    let (report, error) = a.call(
        "feedback_report",
        json!({
            "upstream":"lib","title":"Empty input fails","text":"Zero bytes returns None"
        }),
    );
    assert!(!error, "{report}");
    // A second consumer has the same basename and the same outbox item ID.
    let other = project(
        &dir.path().join("elsewhere"),
        "app",
        "[upstream.lib]\npath = \"../../lib\"\n",
    );
    let mut c = Client::start(&other, &state);
    let (other_report, error) = c.call(
        "feedback_report",
        json!({
            "upstream":"lib","title":"Other request","text":"A different consumer"
        }),
    );
    assert!(!error, "{other_report}");
    let requests = read_data(&mut b, "feedback_requests", json!({}));
    let rows = requests["requests"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["id"], rows[1]["id"]);
    let row = rows
        .iter()
        .find(|r| r["path"].as_str() == app.to_str())
        .unwrap();
    let binding = &row["thread"];
    let question = json!({
        "handle":binding["handle"], "revision":binding["revision"],
        "kind":"question","operation_id":"q-1","text":"Zero bytes or a missing field?"
    });
    let receipt = read_data(&mut b, "feedback_reply", question.clone());
    drop(a);
    drop(b);
    let mut a = Client::start(&app, &state);
    let mut b = Client::start(&lib, &state);
    assert_eq!(read_data(&mut b, "feedback_reply", question), receipt);
    let upstreams = read_data(&mut a, "feedback_upstreams", json!({}));
    let source = &upstreams["upstreams"][0]["items"][0]["thread"];
    assert_eq!(source["pending_for"], json!(["source"]));
    let answer = read_data(
        &mut a,
        "feedback_reply",
        json!({
            "handle":source["handle"],"revision":source["revision"],"kind":"answer",
            "parent":receipt["id"],"operation_id":"a-1","text":"Zero bytes."
        }),
    );
    let thread = read_data(
        &mut b,
        "feedback_thread",
        json!({"handle":binding["handle"]}),
    );
    assert_eq!(thread["messages"], json!([receipt, answer]));
    assert_eq!(thread["summary"]["pending_for"], json!([]));
    let other_listing = read_data(&mut c, "feedback_upstreams", json!({}));
    let other_handle = &other_listing["upstreams"][0]["items"][0]["thread"]["handle"];
    let other_thread = read_data(&mut c, "feedback_thread", json!({"handle":other_handle}));
    assert_eq!(other_thread["messages"], json!([]));
    let out = Command::new(env!("CARGO_BIN_EXE_speccoder"))
        .args([
            "feedback",
            "--json",
            "--thread",
            binding["handle"].as_str().unwrap(),
            "-C",
        ])
        .arg(&lib)
        .env("SPECCODER_STATE_DIR", &state)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let cli: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(cli["payload"], "feedback_thread");
    assert_eq!(cli["data"]["messages"], thread["messages"]);
}

#[test]
fn a_secret_from_the_project_s_dotenv_never_leaves_in_a_reply() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let _lib = project(dir.path(), "lib", "");
    let app = project(
        dir.path(),
        "app",
        "[upstream.lib]\npath = \"../lib\"\noutbox = \"FEEDBACK.md\"\n",
    );
    fs::write(app.join(".gitignore"), ".env\n").unwrap();
    fs::write(app.join(".env"), "LIB_TOKEN=canary-91d0e7a4c3\n").unwrap();
    // A person pasted it into the outbox by mistake.
    fs::write(
        app.join("FEEDBACK.md"),
        "# For lib\n\n## Open\n\n### AP-7 — auth fails with canary-91d0e7a4c3\n\nIt fails.\n",
    )
    .unwrap();
    let mut c = Client::start(&app, &state);
    let (t, _) = c.call("feedback_upstreams", json!({}));
    assert!(!t.contains("canary-91d0e7a4c3"), "{t}");
    assert!(t.contains("[redacted:LIB_TOKEN]"), "{t}");
}

#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn a_consumer_previews_in_mcp_runs_in_cli_and_both_agents_read_one_receipt() {
    let dir = tempfile::tempdir().unwrap();
    let f = recheck_fixture::seed(dir.path());
    let mut a = Client::start(&f.app, &f.state);
    let mut b = Client::start(&f.producer, &f.state);
    let (result, error) = a.call("feedback_report", json!({
        "upstream":"codec","title":"Empty input is rejected","text":"The frozen empty_input test fails.",
        "check":f.selection,
    }));
    assert!(!error, "{result}");
    let listing = read_data(&mut b, "feedback_requests", json!({}));
    let item = &listing["requests"][0];
    let handle = item["thread"]["handle"].as_str().unwrap();
    let (result, error) = b.call(
        "feedback_resolve",
        json!({"source": item["path"], "id": item["id"], "commit": f.candidate}),
    );
    assert!(!error, "{result}");
    let v = read_data(
        &mut a,
        "feedback_recheck",
        json!({"handle":handle,"mode":"preview"}),
    );
    assert_eq!(v["baseline_commit"], f.baseline);
    assert_eq!(v["scenario"], f.selection.scenario);
    assert_eq!(v["candidate"], f.candidate);
    assert_eq!(v["state"], "ready");
    assert_eq!(v["receipt"], Value::Null);
    let key = v["input_key"].as_str().unwrap();
    let (_, error) = b.call(
        "feedback_recheck",
        json!({"handle":handle,"mode":"run","input_key":key}),
    );
    assert!(error, "the producer cannot start the consumer's comparison");
    let (_, error) = a.call(
        "feedback_recheck",
        json!({"handle":handle,"mode":"run","input_key":"stale"}),
    );
    assert!(error, "a stale preview cannot authorize execution");
    let task_path = f.app.join("specs/001-parser/tasks.md");
    let tasks = fs::read(&task_path).unwrap();
    let preview = Command::new(env!("CARGO_BIN_EXE_speccoder"))
        .args(["feedback", "--json", "--recheck", handle, "-C"])
        .arg(&f.app)
        .env("SPECCODER_STATE_DIR", &f.state)
        .output()
        .unwrap();
    let preview: Value = serde_json::from_slice(&preview.stdout).unwrap();
    assert_eq!(preview["payload"], "feedback_recheck");
    assert_eq!(preview["data"]["input_key"], key);
    assert_eq!(preview["data"]["state"], "ready");
    let cli = Command::new(env!("CARGO_BIN_EXE_speccoder"))
        .args([
            "feedback",
            "--json",
            "--recheck",
            handle,
            "--run",
            key,
            "-C",
        ])
        .arg(&f.app)
        .env("SPECCODER_STATE_DIR", &f.state)
        .output()
        .unwrap();
    let data: Value = serde_json::from_slice(&cli.stdout).unwrap();
    assert!(cli.status.success(), "{data}");
    assert_eq!(data["payload"], "feedback_recheck");
    let receipt = &data["data"]["receipt"];
    assert_eq!(receipt["verdict"], "confirmed", "{receipt}");
    assert_eq!(
        receipt["observations"],
        json!(["assertion_failed", "assertion_failed", "passed", "passed"])
    );
    drop(a);
    let mut a = Client::start(&f.app, &f.state);
    let cached = read_data(
        &mut a,
        "feedback_recheck",
        json!({"handle":handle,"mode":"run","input_key":key}),
    );
    assert_eq!(&cached["receipt"], receipt);
    assert_eq!(receipt["scenario"], f.selection.scenario);
    let thread = read_data(&mut b, "feedback_thread", json!({"handle":handle}));
    assert_eq!(thread["rechecks"], json!([receipt]));
    assert_eq!(fs::read(task_path).unwrap(), tasks);
    assert_eq!(git(&f.codec, &["rev-parse", "HEAD"]), f.baseline);
}
