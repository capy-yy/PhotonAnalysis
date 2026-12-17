# ADR-001: Sharing the Deterministic Analysis Engine Across Web and Mod

- **Status:** Accepted (Pending Phase 4 Chicory Benchmark)
- **Date:** 2026-12-17
- **Deciders:** PhotonAnalysis Core Team

## Context

PhotonAnalysis renders post-match Chess.com-style Game Review across two primary surfaces:

1. **Web Hub (`web/`):** Browser-only SvelteKit application requiring `$0` backend compute and instant local analysis of `.mcpr`, Flashback, and `.fight.json` replays.
2. **Minecraft Mod (`mod/`):** Client-side mod initially targeting Minecraft 26.2 Fabric, expanding via Stonecutter to NeoForge 1.21.1 and all other active PvP versions.

Maintaining independent implementations of the state reconstructor, formula Eval Bar, exchange grader, turning-point rewind detector, and DiaSMP rule engine in both Rust and Java risks subtle numeric divergence and duplicated maintenance. At the same time, distributing platform-specific native JNI libraries (`.dll`, `.so`, `.dylib`) inside a Minecraft mod jar breaks cross-platform portability, complicates CurseForge/Modrinth packaging, and creates audit friction for competitive server whitelists.

## Decision

1. **Rust `crates/photon-core` is the single source of truth** for deterministic fight reconstruction, formula-based `P(Win)` calculation, exchange grading, turning-point detection, and `Evidence -> Pattern -> Finding -> Correction` card generation.
2. **Web (`web/`):** Compile `crates/photon-core` + `crates/photon-replay` to WebAssembly via `crates/photon-wasm` (`wasm32-unknown-unknown` + `wasm-bindgen` + `wasm-pack`) for 100% client-side execution.
3. **Minecraft Mod (`mod/`):**
   - **Primary Path (Evaluated in Phase 4):** Execute the compiled `photon-core` WASM module inside the JVM using **Chicory** (a 100% pure-Java WebAssembly runtime with zero JNI/native binaries). This guarantees bit-for-bit parity with `web/`, preserves pure-Java server-whitelist auditability, and avoids shipping OS-specific binaries.
   - **Documented Fallback:** Keep `AnalysisEngineBridge` cleanly isolated in `com.photonanalysis.core`. If Chicory exceeds our Phase 4 budget (**`< 15 ms` to analyze a 60-second fight** and **`< 5 MB` added mod jar size**), fall back to a pure-Java port of `photon-core` verified against the shared golden fixture suite (`fixtures/sample-diasmp-001.fight.json` and subsequent Phase 1 fixtures).

## Consequences

- Zero JNI/native libraries are ever bundled in `mod/`.
- Both `web/` and `mod/` validate against identical `schemas/analysis.schema.json` contracts and golden fixture outputs in CI.
- `mod/` maintains a strict interface boundary (`AnalysisEngineBridge`) so swapping between Chicory WASM and pure-Java parity requires no changes to capture or Blaze3D UI code.
