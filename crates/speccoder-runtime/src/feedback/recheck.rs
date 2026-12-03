//! Claim a consumer trial and publish its result once, in the author's ledger.
use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};
use speccoder_core::feedback::{
    RecheckMode, RecheckReceipt, RecheckState, RecheckVerdict, RecheckView,
};

use super::{change, conversation, load, recheck_runner};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(super) enum Trial {
    Started,
    Completed {
        sequence: u64,
        receipt: Box<RecheckReceipt>,
    },
}

impl Trial {
    pub(super) fn entry(&self) -> Option<(u64, &RecheckReceipt)> {
        match self {
            Self::Completed { sequence, receipt } => Some((*sequence, receipt)),
            Self::Started => None,
        }
    }
}

/// A stable, per-input inode. Process exit releases the lock even after a lost response.
fn try_owner(path: &Path) -> Result<Option<File>, String> {
    let dir = path.parent().ok_or("missing recheck state directory")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(format!("cannot lock recheck: {e}")),
    }
}

fn stored(state: &Path, root: &Path, handle: &str, key: &str) -> Result<Option<Trial>, String> {
    Ok(load(state, root)?
        .trials
        .get(handle)
        .and_then(|trials| trials.get(key))
        .cloned())
}

/// Preview a consumer trial, or run the exact inputs of a previous preview.
///
/// # Errors
/// Only the reporting consumer can run a check. Inputs, the proposed revision
/// and the locally frozen assertion must still match.
pub fn recheck(
    state: &Path,
    root: &Path,
    handle: &str,
    mode: RecheckMode,
    input_key: Option<&str>,
) -> Result<RecheckView, String> {
    recheck_with_cancel(state, root, handle, mode, input_key, None)
}

pub(crate) fn recheck_with_cancel(
    state: &Path,
    root: &Path,
    handle: &str,
    mode: RecheckMode,
    input_key: Option<&str>,
    cancel: Option<&AtomicBool>,
) -> Result<RecheckView, String> {
    let budget = recheck_runner::Budget::new(cancel);
    let (origin, producer, proposed) = conversation::recheck_inputs(state, root, handle)?;
    let pair = recheck_runner::preflight(state, root, &producer, &origin, &proposed, budget)?;
    let identity = serde_json::to_vec(&("consumer-recheck/v1", handle, &origin, &pair.identity))
        .map_err(|e| e.to_string())?;
    let key = crate::integrity::sha256_hex(&identity);
    if mode != RecheckMode::Preview && input_key != Some(key.as_str()) {
        return Err(
            "recheck inputs changed or no matching input_key was supplied; preview again".into(),
        );
    }
    let adoption = recheck_runner::current(state, root, &producer, &origin, budget).ok();
    let plane = crate::worktree::project_state_dir(state, root);
    let evidence_dir = plane.join("feedback-recheck-evidence").join(&key);
    let evidence_path = || {
        evidence_dir
            .is_dir()
            .then(|| evidence_dir.display().to_string())
    };
    let mut view = RecheckView {
        input_key: key.clone(),
        unit: origin.selection.unit.clone(),
        task: origin.selection.task.clone(),
        source_commit: origin.source_commit.clone(),
        baseline_commit: origin.baseline_commit.clone(),
        candidate: pair.candidate.clone(),
        scenario: origin.selection.scenario.clone(),
        assertion: origin.selection.assertion.clone(),
        max_seconds: 120,
        max_runs: 4,
        adoption,
        evidence_dir: evidence_path(),
        state: RecheckState::Ready,
        receipt: None,
    };
    let lock = plane.join("recheck-locks").join(&key);
    // Inspecting a fresh input must not even create a lock file.
    if mode == RecheckMode::Preview {
        match stored(state, root, handle, &key)? {
            Some(Trial::Completed { receipt, .. }) => {
                view.state = RecheckState::Completed;
                view.receipt = Some(*receipt);
            }
            Some(Trial::Started) => {
                view.state = if try_owner(&lock)?.is_some() {
                    RecheckState::Interrupted
                } else {
                    RecheckState::Running
                };
            }
            None => (),
        }
        return Ok(view);
    }
    let Some(_owner) = try_owner(&lock)? else {
        view.state = RecheckState::Running;
        return Ok(view);
    };
    match stored(state, root, handle, &key)? {
        Some(Trial::Completed { receipt, .. }) => {
            view.state = RecheckState::Completed;
            view.receipt = Some(*receipt);
            return Ok(view);
        }
        Some(Trial::Started) if mode != RecheckMode::Retry => {
            return Err("previous trial was interrupted; preview and explicitly retry".into());
        }
        None if mode == RecheckMode::Retry => {
            return Err("there is no interrupted trial to retry".into());
        }
        _ => (),
    }
    conversation::claim_recheck(state, root, handle, &key, &proposed)?;
    let result = recheck_runner::run(
        state,
        root,
        &producer,
        &origin,
        &pair,
        &evidence_dir,
        budget,
    )?;
    let verdict = if result.reason.is_some() {
        RecheckVerdict::Inconclusive
    } else {
        RecheckVerdict::classify(&result.observations)
    };
    let reason = result.reason.or_else(|| {
        use speccoder_core::feedback::RecheckObservation::AssertionFailed;
        (verdict == RecheckVerdict::Inconclusive).then(|| match &result.observations[..] {
            [AssertionFailed, AssertionFailed, _, _] => "The candidate repetitions did not settle the selected assertion.",
            [_, _, _, _] => "The original dependency did not reproduce the selected assertion failure twice.",
            _ => "The comparison did not collect all four observations.",
        }.to_owned())
    });
    let receipt = RecheckReceipt {
        input_key: key.clone(),
        source_commit: view.source_commit.clone(),
        baseline_commit: view.baseline_commit.clone(),
        candidate: pair.candidate,
        scenario: crate::secrets::mask_out(&view.scenario),
        assertion: crate::secrets::mask_out(&view.assertion),
        verdict,
        reason: reason.map(|reason| {
            crate::secrets::mask_out(&reason)
                .chars()
                .take(400)
                .collect()
        }),
        observations: result.observations,
    };
    // This atomic publication also makes the receipt visible on the peer's thread.
    change(state, root, |ledger| {
        let trials = ledger.trials.entry(handle.to_owned()).or_default();
        let sequence = trials
            .values()
            .filter_map(Trial::entry)
            .map(|(seq, _)| seq)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("recheck sequence exhausted")?;
        trials.insert(
            key,
            Trial::Completed {
                sequence,
                receipt: Box::new(receipt.clone()),
            },
        );
        Ok(())
    })?;
    view.adoption = recheck_runner::current(state, root, &producer, &origin, budget).ok();
    view.state = RecheckState::Completed;
    view.evidence_dir = evidence_path();
    view.receipt = Some(receipt);
    Ok(view)
}
