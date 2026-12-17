# PhotonAnalysis Roadmap

From initial monorepo bootstrap (**Phase 0**) to a complete, multi-version deterministic PvP Game Review product (**Phase 7**), guarded by a strict **Pre-ML Dataset Gate (`ML_READY_GATE`)** before any learned ML models (**Phase 8+**) are trained or shipped.

---

## Phase 0: Foundation, Contracts, MD3E Tokens & Golden Fixtures (Commit 1)

- [x] Initialize monorepo directory structure (`crates/`, `mod/`, `web/`, `python/`, `schemas/`, `fixtures/`, `docs/`).
- [x] Author core documentation (`README.md`, `ARCHITECTURE.md`, `PRIVACY_AND_FAIRPLAY.md`, `ROADMAP.md`) and ADRs (`001`, `002`, `003`).
- [x] Define shared Material Design 3 Expressive token spec in `docs/design-tokens.json`.
- [x] Author canonical Draft 2020-12 JSON schemas (`schemas/fight.schema.json`, `schemas/analysis.schema.json`) with `Epistemic<T>` wrappers, all 24 DiaSMP/core events, `playback_cue`/`playback_keyframes`, `WON_BACK` two-window recovery, and structured `user_feedback` enums.
- [x] Author golden ~25s DiaSMP fixture (`fixtures/sample-diasmp-001.fight.json`) demonstrating armor-break/XP blunder, a deliberate bait trade triggering `WON_BACK` (`cobweb` punish), unsafe gapple cancel, panic pearl, totem pop, and playback cues/keyframes.
- [x] Scaffold compiling skeletons across Rust (`crates/*`), Minecraft 26.2 Fabric (`mod/` with `DummyReplayController`, `UserFeedbackLabel`, and `Right Shift`/`V`/`K` keybinds), SvelteKit + `m3-svelte` (`web/` with `WonBack` badge + `Label This` chips), Python (`python/` + locked `ml/` gate), and `.github/workflows/ci.yml`.
- [x] Verify all toolchains locally (`cargo test`, `cargo clippy`, `wasm-pack`, `pnpm check/build`, Gradle `compileJava compileClientJava test`, `uv run pytest`, `photon-validate`).

**Verification:**
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
wasm-pack build crates/photon-wasm --target web --out-dir ../../web/src/lib/wasm-pkg
(cd web && pnpm run check && pnpm run build)
(cd mod && JAVA_HOME=/usr/lib/jvm/java-25-openjdk-amd64 ./gradlew compileJava compileClientJava test)
(cd python && uv run ruff check && uv run ruff check ../scripts && uv run pytest && uv run photon-validate ../fixtures/sample-diasmp-001.fight.json)
```

---

## Phase 1: Rust Core Analysis Engine & DiaSMP Heuristics (`crates/photon-core`)

**Goal:** Build the complete deterministic analysis engine for **DiaSMP (`FULL`)** and **Generic Combat (`CORE_ONLY`)** with zero hallucinated metrics.

- [ ] Implement deterministic **event normalizer & validator** (deduplicating ticks, validating `player_a`/`player_b` timelines, clamping anomalies without coercing missing fields to `0`).
- [ ] Implement conservative **DiaSMP state/resource reconstructor**:
  - Track `Measured` self HP, absorption, 4-piece armor durability, and inventory counts.
  - Reconstruct opponent state from known kit baselines minus observed `GAPPLE_EAT_COMPLETE`, `XP_BOTTLE_THROW`, `PEARL_THROW`, `COBWEB_PLACE`, and `TOTEM_POP` events, marking derived counts `Estimated(value, confidence, basis)` and unobservable reserves `Unavailable(reason)`.
- [ ] Implement hand-tuned **formula Eval Bar (`P(Win)`)**:
  - Weighted continuous evaluation combining HP + absorption effective EHP, minimum armor piece durability & break risk, DiaSMP resource balance (gapples, XP, pearls, cobwebs, totems), cobweb trap control, and spacing/combo momentum.
  - Emit calibrated `eval_cp_equiv` and per-component attribution breakdown per snapshot/exchange.
- [ ] Implement **Chess-style Exchange Grader** (`Brilliant`, `Great`, `Best`, `Good`, `Inaccuracy`, `Mistake`, `Blunder`) plus the **Two-Window "Won Back" Blunder & Bait Filter (`WON_BACK`)**:
  - Detect initial negative `P(Win)` swings over an **Immediate Window** (configurable, default `1.2s–2.0s`).
  - Evaluate a **Recovery Horizon** (configurable, default `5.0s–6.0s` post-exchange); if `P(Win)` recovers past pre-exchange parity or finishes net-positive (e.g., cobweb trap punish, forced panic pearl, helmet break), reclassify to `WON_BACK` (`recovered_trade`) citing both timestamps in `WonBackRecovery`.
  - Apply heuristic confirmation so luck-based crits alone don't become `Brilliant` without tactical/resource gain.
- [ ] Implement **Turning-Point Rewind Detector**: scan `eval_series` for largest sustained `P(Win)` inflection and pinpoint the earliest initiating mistake/combo (`rewind_t_ms`, e.g., `"the fight changed 0.4s earlier"`).
- [ ] Implement **DiaSMP Coaching Card Engine** (`Evidence -> Pattern -> Finding -> Correction`) with rule packs for:
  - Late XP repair / armor low warning ignored -> `ARMOR_BREAK`
  - Unsafe melee-range gapple start / cancel
  - Panic pearl / poor-landing pearl / wasted pearl cooldown
  - Cobweb trap punish & cobweb self-trap / slow escape
  - Spacing & sprint-reset (`W-tap` / `S-tap`) decay under pressure
  - Predictable strafing / slow `RE_TOTEM_DELAY`
- [ ] Expand `fixtures/` with 4+ additional DiaSMP & Generic Combat golden fixtures (clean win, comeback/WonBack bait, cobweb outplay, sparse-telemetry replay) and verify golden snapshot tests including `WON_BACK` on `sample-diasmp-001`.

**Acceptance Criteria:**
- `analyze_fight` produces identical JSON byte-for-byte across repeated runs and platforms (`x86_64` and `wasm32`).
- Zero `CoachingCard` findings ever cite `Unavailable` fields as `0` or speculate on intent.
- Intentional bait trades that recover within the `5.0s–6.0s` recovery horizon classify as `WON_BACK` instead of `MISTAKE` or `BLUNDER`.
- All outputs validate against `schemas/analysis.schema.json`.

**Verification:**
```bash
cargo test -p photon-core --all-features
cargo run -p photon-cli -- analyze fixtures/sample-diasmp-001.fight.json > /tmp/out.json
uv run --project python photon-validate --analysis /tmp/out.json
```

---

## Phase 2: Offline Replay Ingestion (`crates/photon-replay`)

**Goal:** Parse real `.mcpr` (ReplayMod) and Flashback captures into canonical `.fight.json` in pure Rust/WASM without launching Minecraft.

- [ ] Implement `.mcpr` ZIP reader (`metaData.json` + VarInt-framed `recording.tmcpr` packet stream).
- [ ] Implement Flashback container/chunk reader.
- [ ] Implement multi-protocol play-packet decoders starting with **MC 26.2** and **MC 1.21.1**:
  - Player position/look/velocity & distance tracking (`REPOSITION`, spacing, `playback_keyframes`).
  - Arm swing (`ATTACK`), entity damage/hurt animation & sound (`HIT_CONFIRMED`, `DAMAGE_TAKEN`, `CRIT_HIT`), velocity/knockback (`KNOCKBACK`).
  - Playback sound/particle/pose cues mapped directly into `CombatEvent.playback_cue` (`attack_sound_cue`: `crit | strong | weak | knockback | no_damage`, `crit_particle`, `held_item_id`, `offhand_item_id`, `pose_flags`, `rotation`).
  - Shield raise/disable (`SHIELD_RAISE`, `SHIELD_DISABLE`).
  - Item use / active hand metadata (`GAPPLE_EAT_START`, `GAPPLE_EAT_COMPLETE`, `GAPPLE_CANCEL`).
  - Projectiles (`PEARL_THROW`, `PEARL_LAND`, `XP_BOTTLE_THROW`).
  - Block updates (`COBWEB_PLACE`, `COBWEB_TRAPPED`, `COBWEB_ESCAPE`) and entity status (`TOTEM_POP`, `RE_TOTEM_DELAY`).
  - Visible equipment metadata & durability indicators (`ARMOR_DURABILITY_SNAPSHOT`, `ARMOR_BREAK` on break event).
- [ ] Implement fight segmentation (auto-detect engagement start/end in longer replays) and strict `Estimated`/`Unavailable` epistemic tagging for client/spectator blind spots and missing playback cues.
- [ ] Expose `parse_and_analyze_replay(filename, bytes)` in `crates/photon-wasm` and `photon-cli parse`.

**Acceptance Criteria:**
- Real `.mcpr` and Flashback test captures (anonymized under `fixtures/replays/`) decode deterministically into valid `fight.schema.json` documents with zero panics on malformed/truncated packets and faithful `playback_cue`/`playback_keyframes` mapping.

**Verification:**
```bash
cargo test -p photon-replay
wasm-pack build crates/photon-wasm --target web --out-dir ../../web/src/lib/wasm-pkg
```

---

## Phase 3: SvelteKit MD3E Interactive Demo & Replay Collection Hub (`web/`)

**Goal:** Ship a $0-compute static web app delivering full Chess.com-style Game Review in the browser.

- [ ] Bundle 3+ curated showcase DiaSMP fights (including `sample-diasmp-001`) so visitors experience full review in 1 click with zero uploads.
- [ ] Implement client-side drag-and-drop ingestion for `.mcpr`, Flashback, and `.fight.json` / `.fight.zst` running 100% via `photon-wasm` in a Web Worker (non-blocking UI).
- [ ] Build interactive MD3E Game Review workspace (`m3-svelte` + HCT dark/light toggle + spring-physics motion respecting `prefers-reduced-motion`):
  - Interactive **Eval Bar** (vertical Chess.com bar + synchronized timeline area chart with Turning-Point & `WON_BACK` markers).
  - Synchronized **DiaSMP Resource & Armor Durability Tracks** (HP, absorption, 4-piece armor bars, gapples, XP, pearls, cobwebs, totems, rendering `Unavailable` as `—` with epistemic badge tooltips).
  - Keyboard-scrubbable timeline (`Left`/`Right`, `J`/`L`, `Space` play/pause, `T` jump to Turning Point) with MD3E shape-morphing scrubber states.
  - Interactive **Turning-Point Rewind** stepper, neutral/strategic **`WON_BACK` (`↺`)** trade badges citing both dip & recovery timestamps, and expandable `Evidence -> Pattern -> Finding -> Correction` coaching cards.
  - Compact **"Label This" verification chip bar** on each coaching card / graded moment (`Accurate`, `Intentional bait / Won back`, `Missed hit`, `Spacing error`, `Armor/XP timing`, `Pearl/cobweb error`, `Ping / desync`, `False positive`) persisted locally in structured `user_feedback` format.
  - Split/connected button groups for mode filters, grade filters (`Brilliant`..`Blunder`, `WonBack`), and local JSON export.
- [ ] Configure adapter-static deployment verification (`pnpm run build` -> static bundle).

**Acceptance Criteria:**
- Zero backend compute required; all analysis runs client-side in WASM.
- Lighthouse accessibility & contrast checks pass in both dark and light MD3E schemes.

**Verification:**
```bash
wasm-pack build crates/photon-wasm --target web --out-dir ../../web/src/lib/wasm-pkg
(cd web && pnpm run check && pnpm run build)
```

---

## Phase 4: Full-Featured Mod on Minecraft 26.2 Fabric (`mod/`)

**Goal:** Ship the complete, server-whitelist-safe passive mod on **Minecraft 26.2 Fabric** (Java 25, `net.fabricmc.fabric-loom`).

- [ ] Implement strictly passive Mixin/event capture hooks on 26.2 Fabric:
  - Auto-detect 1v1 / DiaSMP engagements (damage/proximity/kit heuristic) with configurable idle timeout.
  - Capture all 24 core + DiaSMP events plus epistemic `playback_cue` (sound cues `crit|strong|weak|knockback|no_damage`, crit particles, held items, poses) and `playback_keyframes` locally into `FightSessionBuffer`.
  - Write local crash-safe `.fight.zst` archives (`config/photonanalysis/fights/`).
- [ ] Integrate `AnalysisEngineBridge`:
  - Benchmark **Chicory pure-JVM WASM** running `photon-core` against budget (`< 15 ms` per 60s fight, `< 5 MB` jar delta); if over budget, switch bridge implementation to golden-fixture-verified pure Java per ADR-001.
- [ ] Implement **Client-Only In-Game Dummy Replay & Turning-Point Jump (`mod/replay` + `platform/fabric`)**:
  - Toggle local 3D dummy playback via `V` (`key.photonanalysis.toggle_dummy_replay`) and seek to the next Turning Point / Blunder via `K` (`key.photonanalysis.jump_turning_point`).
  - Spawn two strictly local dummy entities using reserved non-colliding negative IDs (`-1_000_000` to `-999_000`), replaying positions, yaw/pitch, swings, equipment/armor state, sprint/crouch pose, crit particles, cobweb/pearl cues, and exact attack sound cues via standard client APIs (zero raw OpenGL; OpenGL + Vulkan safe).
  - Enforce hard combat lockout (`FairPlayPolicy.canStartDummyReplay`) and mandatory instant despawn on `COMBAT_STARTED`, `DAMAGE_TAKEN`, `DIMENSION_CHANGE`, `DISCONNECT`, `USER_TOGGLE`, or `PLAYBACK_ENDED`.
- [ ] Build full in-game MD3E Review UI using strictly Blaze3D **`GuiGraphicsExtractor`** (zero raw OpenGL calls; verified on both OpenGL and Vulkan 26.2 renderers; screens opened via `Minecraft.getInstance().gui.setScreen(...)`):
  - Unified Post-Match Game Review & Local Fight History Screen (`Right Shift`, `key.photonanalysis.open_review`): Eval Bar graph, scrubbable timeline, Turning-Point Rewind button, `WON_BACK` strategic pills, DiaSMP Resource panel, Chess grade badges, `Evidence / Pattern / Finding / Correction` cards, in-game **`Label This` verification chips**, and multi-fight pattern summary (`"repeated in 4 of your last 6 fights"`).
- [ ] Execute **Server-Whitelist Verification Audit**:
  - Static inspection + Mixin audit confirming zero live combat HUD elements, zero outbound gameplay packets, reserved-ID dummy entity isolation + combat-lockout/despawn guards, and zero native `.dll`/`.so`/`.dylib` binaries.

**Acceptance Criteria:**
- Mod launches cleanly on Minecraft 26.2 Fabric (OpenGL and Vulkan), records a fight, replays dummies safely via `V`/`K` with instant combat-start despawn, opens review via `Right Shift`, and matches `web/` analysis output on `sample-diasmp-001`.

**Verification:**
```bash
(cd mod && JAVA_HOME=/usr/lib/jvm/java-25-openjdk-amd64 ./gradlew check build)
```

---

## Phase 5: Opt-In Dataset Flywheel & Tier API Auto-Tagging

**Goal:** Enable community dataset collection with airtight privacy, structured ground-truth labels, and tier calibration.

- [ ] Implement public Tier API bracket resolver (`HT1`–`LT5`, `UNRANKED`, `UNAVAILABLE`) in both `web/` and `mod/` with offline/timeout resilience.
- [ ] Implement deterministic **De-Identification Pipeline** (`PRIVACY_AND_FAIRPLAY.md`): strip names, UUIDs -> `player_a`/`player_b`, skins, IPs, chat; rebase coords `(dx, dy, dz)` and `t_ms`; bundle structured enum `user_feedback` tags cleanly (never accepting free-text input).
- [ ] Build transparent MD3E **Contribution Preview Sheet** showing exact anonymized JSON diff (including attached `user_feedback` enum tags) before user confirms upload (OFF by default).
- [ ] Build lightweight ingestion endpoint (accepting validated `.fight.zst` + structured feedback bundles, checking schema + zero-PII gate server-side) and `python/` Parquet/JSONL compaction, `FeedbackQualityStats` precision/false-positive tracking, and formula Eval Bar calibration scripts.

**Acceptance Criteria:**
- Fuzz/PII tests confirm zero usernames, UUIDs, server IPs, free-text comments, or raw world coords survive de-identification.

**Verification:**
```bash
(cd python && uv run pytest && uv run photon-validate ../fixtures/sample-diasmp-001.fight.json)
```

---

## Phase 6: NeoForge 1.21.1 Port (Stonecutter Migration)

**Goal:** Prove multi-loader / multi-version architecture before rolling out the full version matrix.

- [ ] Migrate `mod/` to **Stonecutter** (`dev.kikugie.stonecutter`) with subprojects `26.2-fabric` and `1.21.1-neoforge`.
- [ ] Enforce Java 21 target compatibility on `1.21.1-neoforge` (Java 25 kept for `26.2-fabric`), using Mojang official mappings so shared class names stay aligned.
- [ ] Keep `com.photonanalysis.core`, `capture`, `replay`, and `ui` 100% shared; isolate loader/version differences (`Screen#render` vs `extractRenderState`, `Minecraft#setScreen` vs `gui.setScreen`, `KeyMapping`, NeoForge events, and `DummyReplayController` client-entity spawning/despawn hooks) inside `platform/neoforge` and Stonecutter comments.
- [ ] Add `1.21.1` Mixin, dummy-entity parity/lockout, and packet capture parity tests verifying identical `.fight` schema output against `fixtures/sample-diasmp-001.fight.json`.

**Acceptance Criteria:**
- Single `./gradlew chiseledBuild` produces working jars for both `26.2-fabric` and `1.21.1-neoforge` from one codebase with full `DummyReplayController` parity.

**Verification:**
```bash
(cd mod && ./gradlew chiseledTest chiseledBuild)
```

---

## Phase 7: Full Multi-Version Rollout & Pre-ML Calibration

**Goal:** Ship polished v1.0 deterministic releases across every active PvP version to maximize community dataset growth.

- [ ] Expand Stonecutter targets to all remaining pre-ML PvP versions (including full `DummyReplayController` adapter parity on every target):
  - Fabric (`<=1.21.11` using `net.fabricmc.fabric-loom-remap` + official Mojang mappings): `1.21.1`, `1.21.10`, `1.21.11`.
  - Fabric (`>=26.1` using `net.fabricmc.fabric-loom`): `26.1`, `26.2`, `26.3`.
  - NeoForge: `1.21.1`, `26.1`, `26.2`.
- [ ] Expand `crates/photon-replay` protocol tables to decode `.mcpr` and Flashback across `1.21.1`, `1.21.10`, `1.21.11`, `26.1`, `26.2`, and `26.3` (including playback cues & keyframes).
- [ ] Audit heuristic false-positive rates using `Label This` `user_feedback` tags (`python/src/photon_analytics/stats.py`) and tune formula Eval Bar & `WonBack` filter weights on the first 50–100 community DiaSMP fights before v1.0 release.
- [ ] Publish public v1.0 releases across all supported versions (Modrinth / CurseForge / GitHub Releases) + live `web/` Replay Hub.

**Acceptance Criteria:**
- CI matrix compiles and tests all 9 mod version/loader targets, verifies dummy-replay lockout across adapters, and decodes replays across all protocol versions.

---

## HARD STOP — PRE-ML DATASET GATE (`ML_READY_GATE`)

> [!CAUTION]
> **DO NOT train, evaluate, export, or ship any ML model in `python/src/photon_analytics/ml/` until EVERY gate criterion below passes and is recorded in `python/src/photon_analytics/ml/DATA_GATE.md`.**

1. **Dataset Scale & Skill Diversity:**
   - [ ] Minimum **2,500+ de-identified DiaSMP fights** collected and archived across supported versions.
   - [ ] Includes **500+ verified high-tier fights (`HT3`–`HT1`)** to prevent low-skill meta bias.
2. **Automated Data Quality Audit (`python/`):**
   - [ ] `< 2.0%` corrupted or incomplete timelines.
   - [ ] Balanced winner classes (`player_a` vs `player_b` subject perspective symmetry verified).
   - [ ] `100%` pass rate on zero-PII de-identification audit (zero UUIDs, names, IPs, free-text comments, raw coords).
3. **User Verification Label Quality (`Label This`):**
   - [ ] Minimum **500+ verified structured `user_feedback` labels** retained cleanly in the Parquet dataset (`feedback_parquet_verified = True`).
   - [ ] Heuristic false-positive rate tracked from user labels stays **`<= 15.0%`** before baseline sign-off.
4. **Deterministic Baseline Benchmark:**
   - [ ] Formula Eval Bar **Brier score** and **log-loss** computed on a locked, stratified held-out test split and checked into `DATA_GATE.md`.
   - [ ] Policy enforced: any future ML value model MUST strictly beat this deterministic baseline on held-out calibration before replacing or blending with it.

---

## Phase 8+ (Locked Blueprint — Do Not Start Until `ML_READY_GATE` Passes)

- [ ] Train learned win-probability value model (LightGBM baseline -> temporal sequence model over fight states), incorporating verified `user_feedback` labels alongside fight outcomes.
- [ ] Export quantized model to ONNX / pure-WASM (`photon-core` optional feature flag) for local offline inference in `web/` and `mod/`.
- [ ] Cross-match personalized weakness clustering & tailored drills (leveraging `WON_BACK` bait signatures & verified user labels).
- [ ] Unlock pluggable kit analyzers beyond DiaSMP (`SpearMace`, `NethPot`, `Sword`), upgrading their capabilities from `COMING_SOON` to `FULL`.
