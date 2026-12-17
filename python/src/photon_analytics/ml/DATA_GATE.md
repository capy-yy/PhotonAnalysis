# Pre-ML Dataset Gate (`ML_READY_GATE`)

> **STATUS: LOCKED (Phase 0–7)**  
> No machine learning model may be trained, tuned, exported, or shipped until EVERY criterion below passes and is verified in CI.

## Required Gate Criteria

1. **Dataset Volume:** `>= 2,500` de-identified DiaSMP fight recordings collected across supported Minecraft versions.
2. **High-Tier Skill Representation:** `>= 500` verified high-tier fights (`HT3`, `LT2`, `HT2`, `LT1`, `HT1`) to prevent low-tier meta distortion.
3. **Data Quality Audit:**
   - `< 2.0%` corrupted or broken timelines.
   - Balanced subject/opponent winner classes.
   - `100%` pass rate on zero-PII de-identification checks (`photon-validate`).
4. **Deterministic Baseline Benchmark:**
   - Compute formula Eval Bar **Brier score** and **log-loss** on a locked, stratified held-out test split.
   - Any candidate learned model in Phase 8+ MUST strictly outperform this deterministic baseline before replacing it.
