from __future__ import annotations

import argparse
import json
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from photon_analytics.validate import validate_fight_file


@dataclass(frozen=True)
class FightSummary:
    fight_id: str
    mode: str
    duration_ms: int
    event_count: int
    snapshot_count: int
    measured_fields: int
    estimated_fields: int
    unavailable_fields: int
    event_type_counts: dict[str, int]


@dataclass(frozen=True)
class FeedbackQualityStats:
    total_labels: int
    accurate_count: int
    false_positive_count: int
    won_back_override_count: int
    precision_rate: float | None
    false_positive_rate: float | None
    label_counts: dict[str, int]


def _tally_epistemic(obj: Any, counts: Counter[str]) -> None:
    if isinstance(obj, dict):
        status = obj.get("status")
        if status in ("measured", "estimated", "unavailable"):
            counts[status] += 1
        for value in obj.values():
            _tally_epistemic(value, counts)
    elif isinstance(obj, list):
        for item in obj:
            _tally_epistemic(item, counts)


def summarize_fight(payload: dict[str, Any]) -> FightSummary:
    epistemic_counts: Counter[str] = Counter()
    _tally_epistemic(payload.get("participants", []), epistemic_counts)
    _tally_epistemic(payload.get("snapshots", []), epistemic_counts)

    event_counts = Counter(ev["type"] for ev in payload.get("events", []))
    return FightSummary(
        fight_id=payload["fight_id"],
        mode=payload["metadata"]["mode"],
        duration_ms=payload["metadata"]["duration_ms"],
        event_count=len(payload.get("events", [])),
        snapshot_count=len(payload.get("snapshots", [])),
        measured_fields=epistemic_counts["measured"],
        estimated_fields=epistemic_counts["estimated"],
        unavailable_fields=epistemic_counts["unavailable"],
        event_type_counts=dict(sorted(event_counts.items())),
    )


def summarize_user_feedback(analyses: list[dict[str, Any]]) -> FeedbackQualityStats:
    """Aggregate structured 'Label This' ground-truth tags for calibration & ML gating."""
    counts: Counter[str] = Counter()
    for analysis in analyses:
        for entry in analysis.get("user_feedback", []):
            counts[entry["label"]] += 1

    total = sum(counts.values())
    accurate = counts["ACCURATE"]
    false_positives = counts["FALSE_POSITIVE"]
    won_back_overrides = counts["INTENTIONAL_BAIT_WON_BACK"]

    precision_rate = round(accurate / total, 4) if total > 0 else None
    false_positive_rate = round(false_positives / total, 4) if total > 0 else None

    return FeedbackQualityStats(
        total_labels=total,
        accurate_count=accurate,
        false_positive_count=false_positives,
        won_back_override_count=won_back_overrides,
        precision_rate=precision_rate,
        false_positive_rate=false_positive_rate,
        label_counts=dict(sorted(counts.items())),
    )


def calibration_baseline_stub() -> dict[str, str]:
    """Placeholder interface for Phase 5/7 deterministic Eval Bar weight calibration."""
    return {
        "status": "stub",
        "phase": "Phase 5/7",
        "notes": "Calibrates deterministic photon-core Eval Bar weights and audits user-label false-positive rates.",
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="photon-stats",
        description="Compute deterministic DiaSMP summary statistics and epistemic coverage.",
    )
    parser.add_argument("path", type=Path, help="Path to a canonical .fight.json file")
    args = parser.parse_args(argv)

    payload = validate_fight_file(args.path)
    summary = summarize_fight(payload)
    print(json.dumps(summary.__dict__, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
