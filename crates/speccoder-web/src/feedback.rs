//! Feedback between projects over the web host: what this
//! project asks of its upstreams and what others ask of it; a person's
//! decision on a request (kept in this project's own state); an item
//! prepared, or filed after the page's confirm, as a GitHub issue.

use axum::Json;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use speccoder_core::feedback::{MessageKind, RecheckMode, Status};
use speccoder_runtime::service::{feedback, secrets};

use crate::{Shared, envelope, off};

fn state() -> Result<std::path::PathBuf, Json<Value>> {
    speccoder_runtime::service::worktree::state_dir()
        .ok_or_else(|| Json(json!({ "ok": false, "error": "no state directory" })))
}

/// `speccoder feedback`, as the page reads it.
pub(crate) async fn list(State(s): State<Shared>) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    let r = off(move || feedback::report(&st, &root)).await;
    let mut result = envelope(&s, &r);
    secrets::mask_json_out(&mut result.0);
    result
}

#[derive(Debug, Deserialize)]
pub(crate) struct DecideBody {
    /// The asking project, as the requests name it.
    source: String,
    id: String,
    /// `taken_up`, `bug` or `declined`.
    decision: String,
    #[serde(default)]
    reason: Option<String>,
}

/// A person's decision on a request: taken up as a spec, recorded as a
/// bug (once its sheet opened), or declined with a reason.
pub(crate) async fn decide(State(s): State<Shared>, Json(b): Json<DecideBody>) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    let status = match b.decision.as_str() {
        "taken_up" => Status::TakenUp {
            unit: String::new(),
        },
        "bug" => Status::Bug {
            task: String::new(),
        },
        "declined" => match b.reason.as_deref().map(str::trim).filter(|r| !r.is_empty()) {
            Some(r) => Status::Declined {
                reason: r.chars().take(500).collect(),
            },
            None => return Json(json!({ "ok": false, "error": "say why it is declined" })),
        },
        other => return Json(json!({ "ok": false, "error": format!("`{other}` is no decision") })),
    };
    let r = off(move || feedback::decide(&st, &root, &b.source, &b.id, status)).await;
    Json(match r {
        Ok(()) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": e }),
    })
}

#[derive(Debug, Deserialize)]
pub(crate) struct ItemQuery {
    upstream: String,
    id: String,
}

/// An item prepared as a GitHub issue: its title, body and new-issue page.
pub(crate) async fn prepared(Query(q): Query<ItemQuery>, State(s): State<Shared>) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    Json(
        match off(move || feedback::prepared(&st, &root, &q.upstream, &q.id)).await {
            Ok(p) => json!({ "ok": true, "prepared": p }),
            Err(e) => json!({ "ok": false, "error": e }),
        },
    )
}

/// Files the prepared issue with the person's GitHub sign-in (the page
/// showed exactly what is sent and asked first); never twice.
pub(crate) async fn file(State(s): State<Shared>, Json(q): Json<ItemQuery>) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    let r = off(move || {
        let ctx = speccoder_runtime::service::github::Ctx::from_env();
        feedback::file_issue(&ctx, &st, &root, &q.upstream, &q.id)
    })
    .await;
    Json(match r {
        Ok((number, url)) => json!({ "ok": true, "number": number, "url": url }),
        Err(e) => json!({ "ok": false, "error": e }),
    })
}

/// Removes an item from this project's own outbox: adopted, or no longer
/// needed.
pub(crate) async fn withdraw(State(s): State<Shared>, Json(q): Json<ItemQuery>) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    Json(
        match off(move || feedback::withdraw(&st, &root, &q.upstream, &q.id)).await {
            Ok(()) => json!({ "ok": true }),
            Err(e) => json!({ "ok": false, "error": e }),
        },
    )
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ThreadQuery {
    handle: String,
    cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReplyBody {
    handle: String,
    revision: String,
    kind: MessageKind,
    parent: Option<String>,
    operation_id: String,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BindBody {
    upstream: String,
    id: String,
    digest: String,
}

fn thread_result<T: Serialize>(key: &str, result: Result<T, String>) -> Json<Value> {
    let mut value = match result {
        Ok(data) => json!({ "ok": true, (key): data }),
        Err(error) => json!({ "ok": false, "error": error }),
    };
    secrets::mask_json_out(&mut value);
    Json(value)
}

/// Reads a bounded page using a handle issued to this host's project.
pub(crate) async fn thread(State(s): State<Shared>, Query(q): Query<ThreadQuery>) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    thread_result(
        "thread",
        off(move || feedback::thread(&st, &root, &q.handle, q.cursor.as_deref())).await,
    )
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PreviewQuery {
    handle: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecheckBody {
    handle: String,
    mode: RecheckMode,
    input_key: String,
}

/// Reads the origin's pinned inputs. A GET can never start a job.
pub(crate) async fn recheck_preview(
    State(s): State<Shared>,
    Query(q): Query<PreviewQuery>,
) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    thread_result(
        "recheck",
        off(move || feedback::recheck(&st, &root, &q.handle, RecheckMode::Preview, None)).await,
    )
}

/// Runs only the bound project's approved comparison, with the displayed input key.
pub(crate) async fn feedback_recheck(
    State(s): State<Shared>,
    Json(b): Json<RecheckBody>,
) -> Json<Value> {
    use speccoder_core::{
        CommandData,
        actions::{Runnable, Via},
    };
    use speccoder_runtime::service::actions::{Dispatch, perform};
    let root = s.root.get();
    if matches!(b.mode, RecheckMode::Preview) || b.input_key.trim().is_empty() {
        return thread_result::<Value>(
            "recheck",
            Err("run or retry requires a preview input key".into()),
        );
    }
    let result = off(move || {
        perform(
            &root,
            None,
            Dispatch {
                run: &Runnable::FeedbackRecheck {
                    handle: b.handle,
                    input_key: b.input_key,
                    retry: matches!(b.mode, RecheckMode::Retry),
                },
                input: None,
                via: Via::Web,
                options: Default::default(),
            },
        )
    })
    .await;
    thread_result(
        "recheck",
        match result.data() {
            Some(CommandData::FeedbackRecheck(view)) => Ok(view),
            _ => Err(result.message().to_owned()),
        },
    )
}

/// Sends a question or answer from the bound project, with a retryable receipt.
pub(crate) async fn feedback_reply(
    State(s): State<Shared>,
    Json(b): Json<ReplyBody>,
) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    // A pasted address can include this host's session key in its fragment.
    // The other project must only receive the redacted message.
    let text = b.text.replace(&s.token, "[redacted:UI_TOKEN]");
    thread_result(
        "message",
        off(move || {
            feedback::reply(
                &st,
                &root,
                &b.handle,
                feedback::ReplyInput {
                    revision: &b.revision,
                    kind: b.kind,
                    parent: b.parent.as_deref(),
                    operation_id: &b.operation_id,
                    text: &text,
                },
            )
        })
        .await,
    )
}

/// Binds a legacy item in this project's own outbox on its displayed revision.
pub(crate) async fn feedback_bind(State(s): State<Shared>, Json(b): Json<BindBody>) -> Json<Value> {
    let root = s.root.get();
    let st = match state() {
        Ok(st) => st,
        Err(e) => return e,
    };
    thread_result(
        "summary",
        off(move || feedback::bind(&st, &root, &b.upstream, &b.id, &b.digest)).await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_payload_accepts_only_the_participants_message_fields() {
        let input = json!({
            "handle": "handle",
            "revision": "revision",
            "kind": "answer",
            "parent": "question-id",
            "operation_id": "op-id",
            "text": "An answer"
        });
        assert!(serde_json::from_value::<ReplyBody>(input.clone()).is_ok());
        for field in ["author", "root", "path", "token", "status"] {
            let mut other = input.clone();
            other[field] = json!("caller-supplied");
            assert!(serde_json::from_value::<ReplyBody>(other).is_err());
        }
        let mut receipt = input;
        receipt["kind"] = json!("verified");
        assert!(serde_json::from_value::<ReplyBody>(receipt).is_err());
    }

    #[test]
    fn recheck_payloads_keep_modes_and_authority_separate() {
        let handle = json!({"handle":"thread"});
        assert!(serde_json::from_value::<PreviewQuery>(handle.clone()).is_ok());
        assert!(serde_json::from_value::<RecheckBody>(handle).is_err());
        let approved = json!({"handle":"thread","mode":"run","input_key":"key"});
        assert!(serde_json::from_value::<RecheckBody>(approved.clone()).is_ok());
        assert!(serde_json::from_value::<PreviewQuery>(approved.clone()).is_err());
        for field in ["root", "path", "command", "candidate", "receipt"] {
            let mut other = approved.clone();
            other[field] = json!("caller-supplied");
            assert!(serde_json::from_value::<RecheckBody>(other).is_err());
        }
    }

    #[test]
    fn both_message_reads_and_errors_mask_credentials() {
        let token = format!("ghp_{}", "z".repeat(26));
        let success = thread_result("thread", Ok(json!({ "messages": [{ "text": token }] })));
        assert_eq!(
            success.0["thread"]["messages"][0]["text"],
            "[redacted:GITHUB_TOKEN]"
        );
        let failure = thread_result::<Value>("thread", Err(format!("invalid input {token}")));
        assert_eq!(failure.0["error"], "invalid input [redacted:GITHUB_TOKEN]");
    }
}
