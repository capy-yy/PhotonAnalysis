# PhotonAnalysis Architecture

PhotonAnalysis is a Chess.com-style post-match Game Review and combat analytics platform for Minecraft PvP, launching with first-class support for **DiaSMP**. It combines **PvPInsight**'s measured-only epistemic philosophy (`Record -> Reconstruct -> Understand -> Improve`) with **Chess.com Game Review** (continuous win-probability Eval Bar, exchange grading, and Turning-Point Rewind) and **Material Design 3 Expressive (MD3E)** visual language.

---

## 1. The 4-Stage Pipeline

| Stage | Responsibility | Key Components |
| --- | --- | --- |
| **1. Record** | Passively capture read-only combat & economy telemetry + playback cues (in-game) or ingest `.mcpr` / Flashback recordings (offline). | `mod/capture`, `crates/photon-replay` |
| **2. Reconstruct** | Normalize event streams, infer conservative kit baselines, and track `Measured` / `Estimated` / `Unavailable` state snapshots. | `crates/photon-core/src/reconstruct.rs` |
| **3. Understand** | Compute continuous `P(Win)` Eval Bar series, run two-window exchange grading (`Brilliant`..`Blunder` + `WonBack`), and detect Turning-Point Rewinds. | `crates/photon-core/src/{eval,grader,turning_points}.rs` |
| **4. Improve** | Generate cite-only `Evidence -> Pattern -> Finding -> Correction` cards, drive client-only 3D dummy playback (`mod/replay`), and collect `Label This` user ground-truth tags. | `crates/photon-core/src/coaching.rs`, `web/`, `mod/{ui,replay}` |

---

## 2. Single Source of Truth & Multi-Surface Data Flow

1. **Canonical Contracts (`schemas/`):**
   - `schemas/fight.schema.json` (`1.0.0`) defines fight metadata, epistemic initial states, 24 DiaSMP + core combat event types, optional epistemic `playback_cue` / `playback_keyframes` (sound, crit particle, equipment, pose, rotation), and state snapshots.
   - `schemas/analysis.schema.json` (`1.0.0`) defines Mode Capabilities, `eval_series`, `graded_exchanges` (with `WON_BACK` two-window `won_back` recovery metadata), `turning_points`, `coaching_cards`, `resource_timeline`, and structured `user_feedback` labels.
2. **Rust Core (`crates/photon-core`):**
   - Compiled to WebAssembly (`crates/photon-wasm`) for 100% client-side execution in `web/` (`$0` backend compute).
   - Shared with `mod/` via Chicory pure-JVM WASM execution (or golden-fixture-verified parity fallback; see [ADR-001](docs/adr/001-analysis-engine-sharing.md)).
3. **Python Analytics (`python/`):**
   - Validates community fight datasets against `schemas/`, computes DiaSMP aggregate statistics and `user_feedback` heuristic precision/false-positive rates, calibrates formula Eval Bar weights, and enforces the `ML_READY_GATE` hard stop before any ML model training begins.

---

## 3. Core Analytical & Review Workflows

### Two-Window "Won Back" Blunder & Bait Filter (`crates/photon-core/src/grader.rs`)
To avoid punishing intentional DiaSMP baits, armor-drain trades, or cobweb traps as raw blunders:
1. **Immediate Window (default `1.2s–2.0s`):** Detects an initial negative `P(Win)` swing during an exchange (`immediate_delta`).
2. **Recovery Horizon (default `5.0s–6.0s`):** Evaluates subsequent combat up to `5.0s–6.0s` after the exchange (`recovery_delta`).
3. **Reclassification (`WON_BACK` / `recovered_trade`):** If `P(Win)` recovers past pre-exchange parity or finishes net-positive due to a counter-punish (e.g., cobweb trap, forced panic pearl, helmet break), the exchange is tagged `WON_BACK` with both timestamps cited rather than `MISTAKE` or `BLUNDER`.

### Client-Only In-Game Dummy Replays & Turning-Point Jump (`mod/replay`, `mod/platform/*`)
Gives mod users instant 3D in-game fight review without external replay mods or rendering pipelines:
- **Reserved Client-Only Entities:** Replays recorded `playback_keyframes` and `playback_cue` events (positions, yaw/pitch, swings, held/offhand items, armor state, sprint/crouch pose, crit particles, cobweb/pearl cues, and exact `AttackSoundCue` variants: `crit`, `strong`, `weak`, `knockback`, `no_damage`) onto two local dummy entities with negative reserved IDs (`-1_000_000` to `-999_000`).
- **Turning-Point Jump (`K`):** Seeks playback directly to turning points and negative Eval Bar swings, skipping neutral kiting.
- **Hard Fair-Play Lockout:** Zero outbound packets; dummy spawning is blocked during active combat (`FairPlayPolicy.canStartDummyReplay`) and immediately despawns on `COMBAT_STARTED`, `DAMAGE_TAKEN`, `DIMENSION_CHANGE`, `DISCONNECT`, `USER_TOGGLE`, or `PLAYBACK_ENDED` (see [PRIVACY_AND_FAIRPLAY.md](PRIVACY_AND_FAIRPLAY.md)).

### Built-In User Verification ("Label This" Ground-Truth Loop)
Every graded exchange and coaching card in `web/` and `mod/` exposes a compact structured-enum chip bar (zero free-text required):
- `ACCURATE` confirm chip, plus override tags `INTENTIONAL_BAIT_WON_BACK`, `MISSED_HIT`, `SPACING_ERROR`, `ARMOR_XP_TIMING`, `PEARL_COBWEB_ERROR`, `PING_DESYNC`, and `FALSE_POSITIVE`.
- Stored locally by default; optionally bundled into opt-in de-identified dataset submissions to measure heuristic false-positive rates (`python/src/photon_analytics/stats.py`) and inform Phase 7 formula calibration and Phase 8+ ML training.

---

## 4. Epistemic Honesty Contract

Every partially observable metric uses the `Epistemic<T>` tagged union (see [ADR-002](docs/adr/002-canonical-fight-format.md)):

- **`measured`**: Directly observed by the client or replay stream (`{ "status": "measured", "value": ... }`).
- **`estimated`**: Derived conservatively from known kit baselines and observed events (`{ "status": "estimated", "value": ..., "confidence": 0.0..1.0, "basis": "..." }`).
- **`unavailable`**: Client/spectator blind spot (`{ "status": "unavailable", "reason": "..." }`), rendered as `—` in UI and never coerced to `0`.

Coaching cards never speculate about player intent; every `Finding` cites exact fight-relative `t_ms` timestamps and epistemic `Evidence` entries.

---

## 5. Mode Capability Matrix

PhotonAnalysis explicitly advertises feature availability per PvP mode via `mode_capabilities`:

| Mode | Fight Review | Eval Bar | DiaSMP Resources | Coaching Cards | Tier Tagging |
| --- | --- | --- | --- | --- | --- |
| **DiaSMP** (`diasmp`) | `FULL` | `FULL` | `FULL` | `FULL` | `FULL` |
| **Generic Combat** (`generic_combat`) | `CORE_ONLY` | `CORE_ONLY` | `COMING_SOON` | `CORE_ONLY` | `FULL` |
| **SpearMace** (`spear_mace`) | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `FULL` |
| **NethPot** (`nethpot`) | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `FULL` |
| **Sword** (`sword`) | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `FULL` |

---

## 6. Mod Boundary & Stonecutter Readiness (`mod/`)

The Java mod separates loader-agnostic logic from version/loader shims from Day 1 (see [ADR-003](docs/adr/003-stonecutter-version-strategy.md)):

- **Loader-Agnostic Core (`src/main/java/com/photonanalysis/`):**
  - `core/` (`PhotonConstants`, `FairPlayPolicy`, `EpistemicValue`, `ModeCapabilityRegistry`, `AnalysisEngineBridge`, `UserFeedbackLabel`)
  - `capture/` (`PassiveTelemetrySink`, `FightSessionBuffer`)
  - `replay/` (`DummyReplayController`, `NoOpDummyReplayController` stub with combat-lockout guards)
  - `ui/` (`Md3eTokens`, `ReviewScreenViewModel`)
  - **Zero** imports from `net.minecraft.*`, `net.fabricmc.*`, or `net.neoforged.*`.
- **Platform Adapters (`src/client/java/com/photonanalysis/platform/<loader>/`):**
  - Initially **Minecraft 26.2 Fabric** (`net.fabricmc.fabric-loom`, unobfuscated, Java 25, Gradle 9.8+, `implementation` deps).
  - Reconciled default keybinds (all rebindable): `Right Shift` (Review & Fight History UI), `V` (Toggle Client-Only Dummy Replay), `K` (Jump to Next Turning Point / Blunder).
  - Strict 26.2 API compliance: `Minecraft.getInstance().gui.setScreen(...)`, `net.minecraft.resources.Identifier`, `KeyMappingHelper`, standard client entity/particle/sound APIs for dummy playback, and Blaze3D-only `GuiGraphicsExtractor` inside `extractRenderState(...)` (zero raw OpenGL calls, ensuring OpenGL + Vulkan compatibility).
  - Phase 6 introduces Stonecutter (`dev.kikugie.stonecutter`) to share `core/`, `capture/`, `replay/`, and `ui/` across `26.2-fabric`, `1.21.1-neoforge` (Java 21, Mojang mappings), and all remaining active PvP versions in Phase 7.

---

## 7. Shared MD3E Design Tokens

`docs/design-tokens.json` defines the Material Design 3 Expressive token contract shared across both surfaces:

- **Web (`web/`):** Built with `m3-svelte`, CSS `light-dark()` HCT surfaces, Google Sans Flex typography, and spring-physics transitions honoring `prefers-reduced-motion`.
- **Mod (`mod/`):** Mirrors the exact ARGB palette, Eval Bar colors, Chess grade pills (`BRILLIANT`..`BLUNDER` + `WON_BACK`), verification chip tokens, DiaSMP resource semantics, and spring-easing helpers in `com.photonanalysis.ui.Md3eTokens`.
