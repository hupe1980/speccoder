//! Consumer-owned evidence from a bounded comparison of two dependency revisions.
use serde::{Deserialize, Serialize};

/// The frozen consumer assertion selected when the request is reported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecheckSelection {
    /// Consumer feature directory name.
    pub unit: String,
    /// Consumer task identifier.
    pub task: String,
    /// Frozen requirement or story key.
    pub requirement: String,
    /// Scenario cited by the frozen test.
    pub scenario: String,
    /// Fully qualified Rust test name.
    pub assertion: String,
    /// Direct Cargo dependency key in the consumer manifest.
    pub dependency: String,
}

/// One explicit request from the consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecheckMode {
    /// Inspect input identity, execution limits and any earlier receipt.
    Preview,
    /// Start a fresh trial or retrieve its completed receipt.
    Run,
    /// Explicitly resume an interrupted trial using fresh scratch space.
    Retry,
}

/// One execution of the selected assertion in an isolated pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecheckObservation {
    /// The named assertion was collected and passed.
    Passed,
    /// The named assertion failed at the expected consumer check.
    AssertionFailed,
    /// The runner could not establish the assertion result.
    Inconclusive,
}

/// What the two baseline and two candidate observations establish for this scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecheckVerdict {
    /// Both baseline repetitions failed and both candidate repetitions passed.
    Confirmed,
    /// Both revisions reproduced the selected assertion failure twice.
    StillFailing,
    /// Missing, inconsistent or unrelated evidence.
    Inconclusive,
}

impl RecheckVerdict {
    /// Classify in baseline, baseline, candidate, candidate order.
    #[must_use]
    pub fn classify(observations: &[RecheckObservation]) -> Self {
        use RecheckObservation::{AssertionFailed, Passed};
        match observations {
            [AssertionFailed, AssertionFailed, Passed, Passed] => Self::Confirmed,
            [
                AssertionFailed,
                AssertionFailed,
                AssertionFailed,
                AssertionFailed,
            ] => Self::StillFailing,
            _ => Self::Inconclusive,
        }
    }
}

/// Durable engine-authored evidence visible to both participants in a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RecheckReceipt {
    /// Opaque identity of this comparison and its local evidence.
    pub input_key: String,
    /// Frozen consumer revision.
    pub source_commit: String,
    /// Original dependency revision.
    pub baseline_commit: String,
    /// Full commit of the producer's proposed fix.
    pub candidate: String,
    /// Frozen consumer scenario identifier.
    pub scenario: String,
    /// Selected consumer test name.
    pub assertion: String,
    /// Judgement for the selected scenario.
    pub verdict: RecheckVerdict,
    /// Bounded diagnostic intended for both participants.
    pub reason: Option<String>,
    /// Baseline observations followed by candidate observations.
    pub observations: Vec<RecheckObservation>,
}

/// Execution state of this input identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecheckState {
    /// An explicit run can claim this comparison.
    Ready,
    /// Another caller owns the live trial.
    Running,
    /// Its owner exited before publishing the receipt.
    Interrupted,
    /// The durable receipt can be read without executing again.
    Completed,
}

/// Consumer-local preview of the selected inputs, limits, and current result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RecheckView {
    /// Identity that an explicit run must echo.
    pub input_key: String,
    /// Feature containing the originating assertion.
    pub unit: String,
    /// Task to take through normal verification after adoption.
    pub task: String,
    /// Captured consumer commit.
    pub source_commit: String,
    /// Captured dependency commit.
    pub baseline_commit: String,
    /// Proposed dependency commit.
    pub candidate: String,
    /// Frozen consumer scenario identifier.
    pub scenario: String,
    /// Fully qualified name of the selected test.
    pub assertion: String,
    /// Maximum duration of the entire comparison.
    pub max_seconds: u64,
    /// Maximum number of test executions.
    pub max_runs: u8,
    /// Full observed dependency commit on the live consumer checkout.
    pub adoption: Option<String>,
    /// Consumer-local directory with bounded, redacted check output when available.
    pub evidence_dir: Option<String>,
    /// Current ownership and completion state.
    pub state: RecheckState,
    /// Completed result, when available.
    pub receipt: Option<RecheckReceipt>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn only_two_consistent_observations_per_arm_decide(xs in prop::collection::vec(0u8..3, 0..7)) {
            let rows: Vec<_> = xs.iter().map(|n| match n {
                0 => RecheckObservation::Passed,
                1 => RecheckObservation::AssertionFailed,
                _ => RecheckObservation::Inconclusive,
            }).collect();
            let result = RecheckVerdict::classify(&rows);
            prop_assert_eq!(result == RecheckVerdict::Confirmed, xs == [1,1,0,0]);
            prop_assert_eq!(result == RecheckVerdict::StillFailing, xs == [1,1,1,1]);
        }
    }
}
