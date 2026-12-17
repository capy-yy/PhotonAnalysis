# PhotonAnalysis

**Chess.com-style Game Review & DiaSMP Combat Analytics for Minecraft PvP**

PhotonAnalysis brings post-match **Eval Bar win-probability curves**, **exchange grading (`Brilliant` to `Blunder` + two-window `WonBack` bait filtering)**, **Turning-Point Rewind**, **client-only in-game Dummy Replays**, **`Label This` ground-truth verification**, and **measured-only `Evidence -> Pattern -> Finding -> Correction` coaching cards** to competitive Minecraft PvP—launching with first-class **DiaSMP** support and Material Design 3 Expressive (MD3E) UI across both an in-game **Minecraft Mod** and a **$0-compute WebAssembly Hub**.

---

## Architecture Overview

```mermaid
flowchart TD
    Mod["Minecraft Mod (mod/ Java 25, 26.2 Fabric -> Stonecutter)"] -->|".fight.zst + playback cues"| Bridge["Analysis Bridge (Chicory WASM / Parity)"]
    ReplayFiles["Replay Files (.mcpr / Flashback / .fight)"] -->|"Browser dropzone"| WebWasm["Rust WASM Engine (photon-wasm)"]
    Core["Rust Analysis Core (crates/photon-core)"] -->|"Compiles to"| WebWasm
    Core -->|"Compiles to"| Bridge
    Bridge -->|"analysis.schema.json"| ModUI["MD3E Review Screen + Client-Only Dummy Replay"]
    WebWasm -->|"analysis.schema.json"| WebUI["SvelteKit MD3E Hub + Label This"]
    Mod -->|"Opt-in De-identified + Feedback Enums"| Dataset["Community Dataset (python/ Validator + Gate)"]
    WebUI -->|"Opt-in Tier Tag + Strip + Export"| Dataset
```

---

## Repository Layout

| Path | Purpose | Stack |
| --- | --- | --- |
| `crates/photon-schema` | Canonical `.fight` & analysis types + playback cues + feedback enums | Rust (`serde`, `schemars`) |
| `crates/photon-core` | Deterministic DiaSMP reconstructor, Eval Bar, two-window `WonBack` grader, cards | Rust |
| `crates/photon-replay` | Offline `.mcpr` & Flashback parsers (Phase 2) | Rust |
| `crates/photon-wasm` | `wasm-bindgen` WebAssembly package for `web/` (and Chicory eval) | Rust + `wasm-pack` |
| `crates/photon-cli` | Local CLI for validation, analysis, and schema emission | Rust (`clap`) |
| `mod/` | Passive telemetry recorder, client-only dummy replay (`V`/`K`), Blaze3D MD3E review UI (`Right Shift`) | Java 25, Gradle 9.8+, Fabric Loom |
| `web/` | Browser-only interactive Game Review, `Label This` chips, & Replay Contribution Hub | SvelteKit, TypeScript, `m3-svelte`, WASM |
| `python/` | Dataset validator, DiaSMP & feedback stats, Eval Bar calibration, locked `ml/` gate | Python 3.12+, `uv`, `jsonschema` |
| `schemas/` | Canonical Draft 2020-12 JSON Schemas (`fight.schema.json`, `analysis.schema.json`) | JSON Schema |
| `fixtures/` | Shared golden DiaSMP fixture (`sample-diasmp-001.fight.json`) | JSON |
| `docs/` | Shared MD3E `design-tokens.json` and ADRs (`001`–`003`) | JSON, Markdown |

---

## Mode Capability Matrix

| Mode | Fight Review | Eval Bar | DiaSMP Resources | Coaching Cards | Tier Tagging |
| --- | --- | --- | --- | --- | --- |
| **DiaSMP** | `FULL` | `FULL` | `FULL` | `FULL` | `FULL` |
| **Generic Combat** | `CORE_ONLY` | `CORE_ONLY` | `COMING_SOON` | `CORE_ONLY` | `FULL` |
| **SpearMace / NethPot / Sword** | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `COMING_SOON` | `FULL` |

---

## Version Porting Roadmap (Pre-ML)

1. **Primary Reference (`Phase 0–4`):** Minecraft **26.2 Fabric** (unobfuscated, Java 25, `net.fabricmc.fabric-loom`, Blaze3D `GuiGraphicsExtractor` for OpenGL + Vulkan, safe client-only dummy playback).
2. **Multi-Loader Milestone (`Phase 6`):** Migrate `mod/` to **Stonecutter** and ship **1.21.1 NeoForge** (Java 21 target, Mojang mappings).
3. **Full Active PvP Matrix (`Phase 7`):** Expand Stonecutter targets to Fabric `1.21.1`, `1.21.10`, `1.21.11` (`net.fabricmc.fabric-loom-remap`), `26.1`, `26.3` (`net.fabricmc.fabric-loom`), and NeoForge `26.1`, `26.2`.
4. **Hard Stop (`ML_READY_GATE`):** Collect **2,500+ de-identified DiaSMP fights** (**500+ HT3–HT1**) and **500+ verified `user_feedback` labels** before unlocking any Phase 8+ ML training.

See [`ROADMAP.md`](ROADMAP.md) for the full checklist, [`ARCHITECTURE.md`](ARCHITECTURE.md) for design details, and [`PRIVACY_AND_FAIRPLAY.md`](PRIVACY_AND_FAIRPLAY.md) for server-whitelist guarantees.

---

## Opt-In Replay Contribution Flow

1. Record locally with `mod/` or drop `.mcpr` / Flashback / `.fight.json` into `web/`.
2. *(Optional)* Label key moments with structured `Label This` chips (`Accurate`, `Intentional bait / Won back`, etc.) and resolve public Tier API brackets (`HT1`–`LT5`, `UNRANKED`, `UNAVAILABLE`) **before** anonymizing.
3. Strip usernames, raw UUIDs -> `player_a`/`player_b`, skin hashes, server IPs/hostnames, and signed chat packets (zero free-text PII); rebase coordinates to `(dx, dy, dz)` and time to `t_ms`.
4. Inspect the exact de-identified payload preview and explicitly opt in to export/contribute.

---

## Quickstart

### Rust Workspace & CLI
```bash
cargo test --workspace
cargo run -p photon-cli -- validate fixtures/sample-diasmp-001.fight.json
cargo run -p photon-cli -- analyze fixtures/sample-diasmp-001.fight.json --pretty
```

### Web Hub (`web/`)
```bash
wasm-pack build crates/photon-wasm --target web --out-dir ../../web/src/lib/wasm-pkg
cd web && pnpm install && pnpm run check && pnpm run dev
```

### Minecraft 26.2 Fabric Mod (`mod/`)
```bash
cd mod
./gradlew compileJava compileClientJava test
```

### Python Analytics & Schema Validation (`python/`)
```bash
cd python
uv sync --dev
uv run pytest
uv run photon-validate ../fixtures/sample-diasmp-001.fight.json
```

---

## Contributing & AI Attribution Policy

Every commit and pull request MUST disclose AI usage (`AI-Usage`, `AI-Agent`, `AI-Model`) and use official/safe agent author or `Co-authored-by` identities when applicable.

Enable the local commit-message validation hook once after cloning:

```bash
git config core.hooksPath .githooks
```

See [`CONTRIBUTING.md`](CONTRIBUTING.md), [`AGENTS.md`](AGENTS.md), and [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md).

