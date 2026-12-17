from __future__ import annotations

from dataclasses import dataclass

REQUIRED_TOTAL_DIASMP_FIGHTS = 2500
REQUIRED_HIGH_TIER_FIGHTS = 500
MAX_CORRUPTED_RATE = 0.02
REQUIRED_VERIFIED_FEEDBACK_LABELS = 500
MAX_HEURISTIC_FALSE_POSITIVE_RATE = 0.15


class MLGateLockedError(RuntimeError):
    """Raised whenever ML training/export is invoked prior to passing ML_READY_GATE."""


@dataclass(frozen=True)
class GateMetrics:
    total_diasmp_fights: int = 0
    high_tier_ht3_to_ht1_fights: int = 0
    corrupted_rate: float = 1.0
    zero_pii_verified: bool = False
    verified_feedback_labels: int = 0
    heuristic_false_positive_rate: float | None = None
    feedback_parquet_verified: bool = False
    baseline_brier_score: float | None = None
    baseline_log_loss: float | None = None
    gate_unlocked_signoff: bool = False


def assert_ml_gate_passed(metrics: GateMetrics | None = None) -> None:
    m = metrics or GateMetrics()
    if not m.gate_unlocked_signoff:
        raise MLGateLockedError(
            "ML_READY_GATE is LOCKED: pre-ML dataset collection & Phase 7 release milestones must finish first."
        )
    if m.total_diasmp_fights < REQUIRED_TOTAL_DIASMP_FIGHTS:
        raise MLGateLockedError(
            f"ML_READY_GATE failed: {m.total_diasmp_fights} < {REQUIRED_TOTAL_DIASMP_FIGHTS} DiaSMP fights"
        )
    if m.high_tier_ht3_to_ht1_fights < REQUIRED_HIGH_TIER_FIGHTS:
        raise MLGateLockedError(
            f"ML_READY_GATE failed: {m.high_tier_ht3_to_ht1_fights} < {REQUIRED_HIGH_TIER_FIGHTS} HT3-HT1 fights"
        )
    if m.corrupted_rate >= MAX_CORRUPTED_RATE:
        raise MLGateLockedError(
            f"ML_READY_GATE failed: corrupted_rate {m.corrupted_rate:.3f} >= {MAX_CORRUPTED_RATE}"
        )
    if not m.zero_pii_verified:
        raise MLGateLockedError("ML_READY_GATE failed: zero-PII audit not verified")
    if m.verified_feedback_labels < REQUIRED_VERIFIED_FEEDBACK_LABELS:
        raise MLGateLockedError(
            f"ML_READY_GATE failed: {m.verified_feedback_labels} < "
            f"{REQUIRED_VERIFIED_FEEDBACK_LABELS} verified user feedback labels"
        )
    if (
        m.heuristic_false_positive_rate is None
        or m.heuristic_false_positive_rate > MAX_HEURISTIC_FALSE_POSITIVE_RATE
    ):
        raise MLGateLockedError(
            "ML_READY_GATE failed: heuristic false-positive rate missing or exceeds "
            f"{MAX_HEURISTIC_FALSE_POSITIVE_RATE:.2f}"
        )
    if not m.feedback_parquet_verified:
        raise MLGateLockedError(
            "ML_READY_GATE failed: verified structured user_feedback labels not retained in Parquet"
        )
    if m.baseline_brier_score is None or m.baseline_log_loss is None:
        raise MLGateLockedError("ML_READY_GATE failed: deterministic baseline benchmark missing")
