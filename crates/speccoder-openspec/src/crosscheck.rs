//! speccoder's parse against OpenSpec's own answer: the JSON
//! of `openspec validate <id> --strict --json` and
//! `openspec instructions apply --change <id> --json`, which the runtime may
//! run. A disagreement is evidence of a parser gap: shown, never resolved
//! silently. This module only reads JSON; it runs nothing.

use serde_json::Value;
use speccoder_core::snapshot::{Diagnostic, ParsedTasks, Severity};

const ARCHIVE_WOULD_REFUSE: &str = "Archive would refuse this delta";

/// Diagnostics from comparing `tasks` (speccoder's parse of the change) with
/// OpenSpec's `validate` and `instructions apply` output (either may be
/// absent).
#[must_use]
pub fn compare(
    change_dir: &str,
    tasks: Option<&ParsedTasks>,
    validate: Option<&Value>,
    apply: Option<&Value>,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let change = std::path::Path::new(change_dir)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    if let Some(validation) = validate {
        let items = validation["items"].as_array().map(Vec::as_slice);
        let totals = &validation["summary"]["totals"];
        if !matches!(items, Some([item]) if item["id"] == change && item["type"] == "change"
            && item["issues"].is_array() && item["valid"] == true)
            || totals["items"] != 1
            || totals["passed"] != 1
            || totals["failed"] != 0
        {
            out.push(
                Diagnostic::new(
                    Severity::Error,
                    "crosscheck_error",
                    format!(
                        "openspec validate did not report one successful validation of {change}"
                    ),
                )
                .at(change_dir),
            );
        }
    }
    for item in validate
        .and_then(|v| v["items"].as_array())
        .into_iter()
        .flatten()
    {
        for issue in item["issues"].as_array().into_iter().flatten() {
            let message = issue["message"].as_str().unwrap_or_default();
            let severity = match issue["level"].as_str().unwrap_or_default() {
                "ERROR" => Some(Severity::Error),
                "INFO" if message.starts_with(ARCHIVE_WOULD_REFUSE) => Some(Severity::Error),
                "WARNING" => Some(Severity::Warning),
                _ => None,
            };
            if let Some(severity) = severity {
                let path = issue["path"].as_str().map_or_else(
                    || change_dir.to_owned(),
                    |p| format!("{change_dir}/specs/{p}"),
                );
                out.push(
                    Diagnostic::new(
                        severity,
                        "crosscheck_error",
                        format!("openspec validate: {message}"),
                    )
                    .at(path),
                );
            }
        }
    }
    if let (Some(apply), Some(tasks)) = (apply, tasks) {
        let mismatch = |message: String| {
            Diagnostic::new(Severity::Error, "crosscheck_mismatch", message).at(&tasks.path)
        };
        if apply["changeName"] != change {
            out.push(mismatch(format!(
                "openspec instructions apply did not identify change {change}"
            )));
        }
        let total = u64::try_from(tasks.totals.total).unwrap_or(u64::MAX);
        let done = u64::try_from(tasks.totals.done).unwrap_or(u64::MAX);
        for (field, expected) in [
            ("total", total),
            ("complete", done),
            ("remaining", total.saturating_sub(done)),
        ] {
            let actual = apply["progress"][field].as_u64();
            if actual != Some(expected) {
                let observed =
                    actual.map_or_else(|| "missing or invalid".into(), |n| n.to_string());
                out.push(mismatch(format!("openspec instructions apply reported progress.{field} as {observed}; tasks.md gives {expected}")));
            }
        }
        let rows_match = apply["tasks"].as_array().is_some_and(|rows| {
            rows.len() == tasks.tasks.len()
                && rows.iter().zip(&tasks.tasks).all(|(row, task)| {
                    row["line"].as_u64() == Some(u64::from(task.line))
                        && row["done"].as_bool() == Some(task.done)
                })
        });
        if !rows_match {
            out.push(Diagnostic::new(Severity::Error, "crosscheck_mismatch",
                "openspec instructions apply task lines or completion flags disagree with tasks.md").at(&tasks.path));
        }
    }
    out
}

/// Why the cross-check did not run, as an informational diagnostic.
#[must_use]
pub fn skipped(why: &str) -> Diagnostic {
    Diagnostic::new(
        Severity::Info,
        "crosscheck_skipped",
        format!("cross-check with OpenSpec's CLI skipped: {why}"),
    )
}
