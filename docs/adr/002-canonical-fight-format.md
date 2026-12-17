# ADR-002: Canonical `.fight` Format & Epistemic Telemetry Contract

- **Status:** Accepted
- **Date:** 2026-12-17
- **Deciders:** PhotonAnalysis Core Team

## Context

PhotonAnalysis ingests combat data from three distinct sources:
1. Live passive client-side telemetry captured by the PhotonAnalysis mod (`mod/`).
2. Offline ReplayMod `.mcpr` captures (`recording.tmcpr` + `metaData.json`).
3. Offline Flashback mod recordings.

These sources have asymmetric observability. A live local client measures its own exact armor durability, hotbar counts, and sprint inputs, whereas an opponent's exact unspent gapple stack or XP bottle reserve is hidden from the client and only partially observable via held items, eat animations, thrown projectiles, and armor state. Coercing missing values to `0` or `false` creates false coaching findings (e.g., claiming a player "refused to eat a gapple" when gapple count was actually unknown).

## Decision

1. **Canonical Versioned Format (`schemas/fight.schema.json`, `schema_version: "1.0.0"`):**
   - Uncompressed JSON (`.fight.json`) serves as the human-inspectable interchange format for fixtures, debugging, and browser export.
   - Zstandard-compressed JSON (`.fight.zst`) serves as the local mod archive format (`mod/`) and community dataset bundle format.
2. **Mandatory Epistemic Wrapper (`Epistemic<T>`):**
   Every potentially blind telemetry metric MUST be wrapped as a tagged union:
   - `{ "status": "measured", "value": T }` — directly observed with authoritative client/server fidelity.
   - `{ "status": "estimated", "value": T, "confidence": 0.0..1.0, "basis": "..." }` — inferred conservatively from kit baselines and observed events (e.g., tracking opponent gapples down from kit start on `GAPPLE_EAT_COMPLETE`).
   - `{ "status": "unavailable", "reason": "..." }` — unobservable; rendered as `—` in UI and explicitly excluded from penalty attribution.
3. **Origin-Rebased & Fight-Relative Coordinates:**
   - All timestamps are fight-relative `t_ms >= 0` (`t_ms = 0` at engagement start).
   - World positions are rebased to fight-origin-relative `(dx, dy, dz)` so coordinates never leak base/spawn locations.
4. **First-Class DiaSMP Event Taxonomy:**
   Explicitly model core combat (`ATTACK`, `HIT_CONFIRMED`, `KNOCKBACK`, `DAMAGE_TAKEN`, `SPRINT_RESET`, `CRIT_HIT`, `SHIELD_RAISE`, `SHIELD_DISABLE`, `REPOSITION`) alongside DiaSMP economy & utility events (`GAPPLE_EAT_START`, `GAPPLE_EAT_COMPLETE`, `GAPPLE_CANCEL`, `XP_BOTTLE_THROW`, `ARMOR_DURABILITY_SNAPSHOT`, `ARMOR_LOW_WARNING`, `ARMOR_BREAK`, `PEARL_THROW`, `PEARL_LAND`, `PEARL_COOLDOWN`, `COBWEB_PLACE`, `COBWEB_TRAPPED`, `COBWEB_ESCAPE`, `TOTEM_POP`, `RE_TOTEM_DELAY`).

## Consequences

- Missing telemetry is never coerced to `0`.
- Coaching cards (`Evidence -> Pattern -> Finding -> Correction`) must cite explicit `t_ms` timestamps and epistemic values rather than speculating about player intent.
- Both live mod capture and offline replay decoders target one schema validated across Rust, TypeScript, Java, and Python.
