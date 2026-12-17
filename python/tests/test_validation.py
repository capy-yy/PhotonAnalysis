from __future__ import annotations

from copy import deepcopy
from pathlib import Path

import pytest
from jsonschema import Draft202012Validator

from photon_analytics.ml.gate import GateMetrics, MLGateLockedError, assert_ml_gate_passed
from photon_analytics.ml.interfaces import LockedModelTrainer
from photon_analytics.stats import summarize_fight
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


def test_deidentified_validator_rejects_raw_uuid_pii() -> None:
    fixture = repo_root() / "fixtures" / "sample-diasmp-001.fight.json"
    fight = validate_fight_file(fixture)
    tainted = deepcopy(fight)
    tainted["participants"][0]["id"] = "550e8400-e29b-41d4-a716-446655440000"

    with pytest.raises(ValueError, match="UUID"):
        validate_fight_payload(tainted)


def test_ml_gate_remains_strictly_locked() -> None:
    trainer = LockedModelTrainer()
    with pytest.raises(MLGateLockedError):
        trainer.train(Path("/tmp/unused"))

    with pytest.raises(MLGateLockedError):
        assert_ml_gate_passed(
            GateMetrics(
                total_diasmp_fights=120,
                high_tier_ht3_to_ht1_fights=40,
                corrupted_rate=0.0,
                zero_pii_verified=True,
                gate_unlocked_signoff=True,
            )
        )
