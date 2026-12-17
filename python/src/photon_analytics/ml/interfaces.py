from __future__ import annotations

from pathlib import Path
from typing import Protocol

from photon_analytics.ml.gate import GateMetrics, assert_ml_gate_passed


class WinProbabilityModel(Protocol):
    """Phase 8+ interface for learned win-probability inference."""

    def predict_win_prob(self, features: list[float]) -> float: ...


class LockedModelTrainer:
    """Intentionally locked Phase 8+ trainer stub protected by ML_READY_GATE."""

    def train(self, dataset_dir: Path, metrics: GateMetrics | None = None) -> None:
        assert_ml_gate_passed(metrics)
        raise NotImplementedError(f"Phase 8+ training pipeline unlocked for {dataset_dir}")
