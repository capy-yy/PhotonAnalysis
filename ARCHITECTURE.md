# PhotonAnalysis Architecture

PhotonAnalysis is a Chess.com-style post-match Game Review and combat analytics platform for Minecraft PvP, launching with first-class support for **DiaSMP**. It combines **PvPInsight**'s measured-only epistemic philosophy (`Record -> Reconstruct -> Understand -> Improve`) with **Chess.com Game Review** (continuous win-probability Eval Bar, exchange grading, and Turning-Point Rewind) and **Material Design 3 Expressive (MD3E)** visual language.

---

## 1. The 4-Stage Pipeline

| Stage | Responsibility | Key Components |
| --- | --- | --- |
| **1. Record** | Passively capture read-only combat & economy telemetry (in-game) or ingest `.mcpr` / Flashback recordings (offline). | `mod/capture`, `crates/photon-replay` |
| **2. Reconstruct** | Normalize event streams, infer conservative kit baselines, and track `Measured` / `Estimated` / `Unavailable` state snapshots. | `crates/photon-core/src/reconstruct.rs` |
| **3. Understand** | Compute continuous `P(Win)` Eval Bar series, classify exchanges (`Brilliant`..`Blunder`), and detect Turning-Point Rewinds. | `crates/photon-core/src/{eval,grader,turning_points}.rs` |
| **4. Improve** | Generate cite-only `Evidence -> Pattern -> Finding -> Correction` coaching cards and aggregate cross-fight patterns. | `crates/photon-core/src/coaching.rs`, `web/`, `mod/ui` |

---

## 2. Single Source of Truth & Multi-Surface Data Flow

1. **Canonical Contracts (`schemas/`):**
   - `schemas/fight.schema.json` (`1.0.0`) defines fight metadata, epistemic initial states, 24 DiaSMP + core combat event types, and state snapshots.
   - `schemas/analysis.schema.json` (`1.0.0`) defines Mode Capabilities, `eval_series`, `graded_exchanges`, `turning_points`, `coaching_cards`, and `resource_timeline`.
2. **Rust Core (`crates/photon-core`):**
   - Compiled to WebAssembly (`crates/photon-wasm`) for 100% client-side execution in `web/` (`$0` backend compute).
   - Shared with `mod/` via Chicory pure-JVM WASM execution (or golden-fixture-verified parity fallback; see [ADR-001](docs/adr/001-analysis-engine-sharing.md)).
3. **Python Analytics (`python/`):**
   - Validates community fight datasets against `schemas/`, computes DiaSMP aggregate statistics, calibrates formula Eval Bar weights, and enforces the `ML_READY_GATE` hard stop before any ML model training begins.

---

## 3. Epistemic Honesty Contract

Every partially observable metric uses the `Epistemic<T>` tagged union (see [ADR-002](docs/adr/002-canonical-fight-format.md)):

- **`measured`**: Directly observed by the client or replay stream (`{ "status": "measured", "value": ... }`).
- **`estimated`**: Derived conservatively from known kit baselines and observed events (`{ "status": "estimated", "value": ..., "confidence": 0.0..1.0, "basis": "..." }`).
- **`unavailable`**: Client/spectator blind spot (`{ "status": "unavailable", "reason": "..." }`), rendered as `—` in UI and never coerced to `0`.

Coaching cards never speculate about player intent; every `Finding` cites exact fight-relative `t_ms` timestamps and epistemic `Evidence` entries.

---

## 4. Mode Capability Matrix

PhotonAnalysis explicitly advertises feature availability per PvP mode via `mode_capabilities`:

| Mode | Fight Review | Eval Bar | DiaSMP Resources | Coaching Cards | Tier Tagging |
| --- | --- | --- | --- | --- | --- |
| **DiaSMP** (`diasmp`) | `FULL` | `FULL` | `FULL` | `FULL` | `FULL` |
| **Generic Combat** (`generic_combat`) | `CORE_ONLY` | `CORE_ONLY` | `COMING_SOON` | `CORE_ONLY` | `FULL` |
| **SpearMace** (`spear_mace`) | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `FULL` |
| **NethPot** (`nethpot`) | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `FULL` |
| **Sword** (`sword`) | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `FULL` |

---

## 5. Mod Boundary & Stonecutter Readiness (`mod/`)

The Java mod separates loader-agnostic logic from version/loader shims from Day 1 (see [ADR-003](docs/adr/003-stonecutter-version-strategy.md)):

- **Loader-Agnostic Core (`src/main/java/com/photonanalysis/`):**
  - `core/` (`PhotonConstants`, `FairPlayPolicy`, `EpistemicValue`, `ModeCapabilityRegistry`, `AnalysisEngineBridge`)
  - `capture/` (`PassiveTelemetrySink`, `FightSessionBuffer`)
  - `ui/` (`Md3eTokens`, `ReviewScreenViewModel`)
  - **Zero** imports from `net.minecraft.*`, `net.fabricmc.*`, or `net.neoforged.*`.
- **Platform Adapters (`src/client/java/com/photonanalysis/platform/<loader>/`):**
  - Initially **Minecraft 26.2 Fabric** (`net.fabricmc.fabric-loom`, unobfuscated, Java 25, Gradle 9.8+, `implementation` deps).
  - Strict 26.2 API compliance: `Minecraft.getInstance().gui.setScreen(...)`, `net.minecraft.resources.Identifier`, `KeyMappingHelper`, and Blaze3D-only `GuiGraphicsExtractor` inside `extractRenderState(...)` (zero raw OpenGL calls, ensuring OpenGL + Vulkan compatibility).
  - Phase 6 introduces Stonecutter (`dev.kikugie.stonecutter`) to share `core/`, `capture/`, and `ui/` across `26.2-fabric`, `1.21.1-neoforge` (Java 21, Mojang mappings), and all remaining active PvP versions in Phase 7.

---

## 6. Shared MD3E Design Tokens

`docs/design-tokens.json` defines the Material Design 3 Expressive token contract shared across both surfaces:

- **Web (`web/`):** Built with `m3-svelte`, CSS `light-dark()` HCT surfaces, Google Sans Flex typography, and spring-physics transitions honoring `prefers-reduced-motion`.
- **Mod (`mod/`):** Mirrors the exact ARGB palette, Eval Bar colors, Chess grade pills (`BRILLIANT`..`BLUNDER`), DiaSMP resource semantics, and spring-easing helpers in `com.photonanalysis.ui.Md3eTokens`.
