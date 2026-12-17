from __future__ import annotations

from copy import deepcopy
from pathlib import Path

import pytest
from jsonschema import Draft202012Validator

from photon_analytics.ml.gate import GateMetrics, MLGateLockedError, assert_ml_gate_passed
from photon_analytics.ml.interfaces import LockedModelTrainer
from photon_analytics.stats import summarize_fight, summarize_user_feedback
from photon_analytics.validate import (
    load_schema,
    repo_root,
    validate_fight_file,
    validate_fight_payload,
)


def test_canonical_schemas_are_valid_draft_2020_12() -> None:
    Draft202012Validator.check_schema(load_schema("fight.schema.json"))
    Draft202012Validator.check_schema(load_schema("analysis.schema.json"))


def test_golden_diasmp_fixture_validates_and_summarizes() -> None:
    fixture = repo_root() / "fixtures" / "sample-diasmp-001.fight.json"
    fight = validate_fight_file(fixture)
    summary = summarize_fight(fight)

    assert summary.fight_id == "sample-diasmp-001"
    assert summary.mode == "diasmp"
    assert summary.duration_ms == 25400
    assert summary.measured_fields > 0
    assert summary.estimated_fields > 0
    assert summary.unavailable_fields > 0
    assert summary.event_type_counts["ARMOR_BREAK"] == 1
    assert summary.event_type_counts["PEARL_THROW"] == 1
    assert len(fight.get("playback_keyframes", [])) >= 5
    assert any(ev.get("playback_cue") for ev in fight["events"])


def test_deidentified_validator_rejects_raw_uuid_pii() -> None:
    fixture = repo_root() / "fixtures" / "sample-diasmp-001.fight.json"
    fight = validate_fight_file(fixture)
    tainted = deepcopy(fight)
    tainted["participants"][0]["id"] = "550e8400-e29b-41d4-a716-446655440000"

    with pytest.raises(ValueError, match="UUID"):
        validate_fight_payload(tainted)


def test_summarize_user_feedback_computes_precision_and_fpr() -> None:
    empty_stats = summarize_user_feedback([{"user_feedback": []}])
    assert empty_stats.total_labels == 0
    assert empty_stats.precision_rate is None
    assert empty_stats.false_positive_rate is None

    stats = summarize_user_feedback(
        [
            {
                "user_feedback": [
                    {
                        "target_type": "coaching_card",
                        "target_id": "card-1",
                        "t_ms": 15400,
                        "label": "ACCURATE",
                        "source_surface": "web",
                    },
                    {
                        "target_type": "graded_exchange",
                        "target_id": "ex-10",
                        "t_ms": 3620,
                        "label": "INTENTIONAL_BAIT_WON_BACK",
                        "source_surface": "mod",
                    },
                    {
                        "target_type": "coaching_card",
                        "target_id": "card-2",
                        "t_ms": 18250,
                        "label": "FALSE_POSITIVE",
                        "source_surface": "web",
                    },
                    {
                        "target_type": "coaching_card",
                        "target_id": "card-3",
                        "t_ms": 19200,
                        "label": "ACCURATE",
                        "source_surface": "mod",
                    },
                ]
            }
        ]
    )
    assert stats.total_labels == 4
    assert stats.accurate_count == 2
    assert stats.false_positive_count == 1
    assert stats.won_back_override_count == 1
    assert stats.precision_rate == 0.5
    assert stats.false_positive_rate == 0.25


def test_ml_gate_remains_strictly_locked() -> None:
    trainer = LockedModelTrainer()
    with pytest.raises(MLGateLockedError):
        trainer.train(Path("/tmp/unused"))

    with pytest.raises(MLGateLockedError, match="verified user feedback labels"):
        assert_ml_gate_passed(
            GateMetrics(
                total_diasmp_fights=3000,
                high_tier_ht3_to_ht1_fights=600,
                corrupted_rate=0.01,
                zero_pii_verified=True,
                verified_feedback_labels=100,
                heuristic_false_positive_rate=0.05,
                feedback_parquet_verified=True,
                baseline_brier_score=0.18,
                baseline_log_loss=0.52,
                gate_unlocked_signoff=True,
            )
        )

    with pytest.raises(MLGateLockedError, match="false-positive rate"):
        assert_ml_gate_passed(
            GateMetrics(
                total_diasmp_fights=3000,
                high_tier_ht3_to_ht1_fights=600,
                corrupted_rate=0.01,
                zero_pii_verified=True,
                verified_feedback_labels=600,
                heuristic_false_positive_rate=0.25,
                feedback_parquet_verified=True,
                baseline_brier_score=0.18,
                baseline_log_loss=0.52,
                gate_unlocked_signoff=True,
            )
        )
