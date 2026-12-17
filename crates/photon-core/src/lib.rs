pub mod coaching;
pub mod eval;
pub mod grader;
pub mod modes;
pub mod reconstruct;
pub mod turning_points;

use photon_schema::{
    mode_capabilities, AnalysisResult, AnalysisSummary, Epistemic, FightRecording, GameMode,
    SCHEMA_VERSION,
};
use thiserror::Error;

pub const ENGINE_VERSION: &str = concat!("photon-core/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Error)]
pub enum AnalysisError {
    #[error("unsupported schema version `{0}`; expected `{SCHEMA_VERSION}`")]
    UnsupportedSchemaVersion(String),
    #[error("fight `{0}` must have at least two participants")]
    InsufficientParticipants(String),
    #[error("fight `{fight_id}` has non-monotonic event timestamp at seq {seq}")]
    NonMonotonicEvents { fight_id: String, seq: u64 },
    #[error("mode `{0:?}` analysis is marked COMING_SOON and not yet unlocked")]
    ModeComingSoon(GameMode),
}

pub fn analyze_fight(fight: &FightRecording) -> Result<AnalysisResult, AnalysisError> {
    if fight.schema_version != SCHEMA_VERSION {
        return Err(AnalysisError::UnsupportedSchemaVersion(
            fight.schema_version.clone(),
        ));
    }
    if fight.participants.len() < 2 {
        return Err(AnalysisError::InsufficientParticipants(
            fight.fight_id.clone(),
        ));
    }
    for window in fight.events.windows(2) {
        if window[0].t_ms > window[1].t_ms {
            return Err(AnalysisError::NonMonotonicEvents {
                fight_id: fight.fight_id.clone(),
                seq: window[1].seq,
            });
        }
    }

    let analyzer = modes::select_analyzer(fight.metadata.mode);
    analyzer.analyze(fight)
}

pub(crate) fn build_baseline_analysis(fight: &FightRecording) -> AnalysisResult {
    let subject_id = fight
        .participants
        .iter()
        .find(|p| p.role == photon_schema::ParticipantRole::Subject)
        .unwrap_or(&fight.participants[0])
        .id
        .clone();

    let (resource_timeline, data_completeness) = reconstruct::reconstruct_resources(fight);
    let eval_series = eval::compute_eval_series(fight, &subject_id);
    let (graded_exchanges, grade_counts) =
        grader::grade_exchanges(fight, &eval_series, &subject_id);
    let turning_points =
        turning_points::detect_turning_points(fight, &eval_series, &graded_exchanges);
    let coaching_cards = coaching::generate_coaching_cards(fight, &subject_id);

    let peak_win_prob = eval_series
        .iter()
        .map(|p| p.win_probability)
        .fold(0.5_f64, f64::max);
    let min_win_prob = eval_series
        .iter()
        .map(|p| p.win_probability)
        .fold(0.5_f64, f64::min);
    let final_win_prob = eval_series
        .last()
        .map(|p| p.win_probability)
        .unwrap_or(0.5_f64);

    let total_grades = (grade_counts.brilliant
        + grade_counts.great
        + grade_counts.best
        + grade_counts.good
        + grade_counts.won_back
        + grade_counts.inaccuracy
        + grade_counts.mistake
        + grade_counts.blunder) as f64;
    let accuracy_score = if total_grades > 0.0 {
        let weighted = (grade_counts.brilliant as f64 * 100.0
            + grade_counts.great as f64 * 94.0
            + grade_counts.best as f64 * 90.0
            + grade_counts.good as f64 * 80.0
            + grade_counts.won_back as f64 * 88.0
            + grade_counts.inaccuracy as f64 * 58.0
            + grade_counts.mistake as f64 * 35.0
            + grade_counts.blunder as f64 * 12.0)
            / total_grades;
        Epistemic::estimated(
            (weighted * 10.0).round() / 10.0,
            0.75,
            "Phase 0 deterministic exchange-grade baseline",
        )
    } else {
        Epistemic::unavailable("No graded exchanges recorded in fight")
    };

    AnalysisResult {
        schema_version: SCHEMA_VERSION.to_string(),
        fight_id: fight.fight_id.clone(),
        engine_version: ENGINE_VERSION.to_string(),
        mode: fight.metadata.mode,
        mode_capabilities: mode_capabilities(fight.metadata.mode),
        summary: AnalysisSummary {
            subject_id,
            accuracy_score,
            grade_counts,
            peak_win_prob,
            min_win_prob,
            final_win_prob,
            turning_point_count: turning_points.len() as u32,
            data_completeness,
        },
        eval_series,
        graded_exchanges,
        turning_points,
        coaching_cards,
        resource_timeline,
        user_feedback: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use photon_schema::{MoveGrade, RecoveryClassification};

    const SAMPLE_DIASMP_FIGHT: &str =
        include_str!("../../../fixtures/sample-diasmp-001.fight.json");

    #[test]
    fn analyze_sample_diasmp_fixture_is_deterministic_and_complete() {
        let fight: FightRecording =
            serde_json::from_str(SAMPLE_DIASMP_FIGHT).expect("fixture should deserialize");

        let first = analyze_fight(&fight).expect("first analysis should succeed");
        let second = analyze_fight(&fight).expect("second analysis should succeed");

        assert_eq!(first, second, "analysis must be strictly deterministic");
        assert_eq!(first.fight_id, "sample-diasmp-001");
        assert!(!first.eval_series.is_empty());
        assert!(!first.resource_timeline.is_empty());
        assert!(!first.coaching_cards.is_empty());
        assert!(!first.turning_points.is_empty());
        assert!(first.user_feedback.is_empty());
        assert!(first.summary.grade_counts.won_back >= 1);
        assert!(first.graded_exchanges.iter().any(|ex| {
            ex.grade == MoveGrade::WonBack
                && ex.won_back.as_ref().is_some_and(|w| {
                    w.is_won_back
                        && w.classification_tag == Some(RecoveryClassification::RecoveredTrade)
                })
        }));
        assert!(first.summary.data_completeness.measured_fields > 0);
        assert!(first.summary.data_completeness.estimated_fields > 0);
        assert!(first.summary.data_completeness.unavailable_fields > 0);
    }
}
