# Privacy, De-Identification & Server Fair-Play Guarantees

PhotonAnalysis is engineered to be **100% server-whitelist safe** on competitive Minecraft PvP networks and **local-first by default**.

---

## 1. Server Fair-Play Guarantees (Anti-Cheat & Whitelist Compliance)

The PhotonAnalysis mod (`mod/`) is strictly a **passive, post-match review instrument**:

1. **Zero In-Combat HUD or Live Assistance:**
   - PhotonAnalysis NEVER renders live HUD overlays during combat (no CPS counters, reach indicators, sprint-reset timers, armor durability alerts, totem/pearl cooldown bars, opponent HP tags, or directional hit hints).
   - Enforced structurally in `com.photonanalysis.core.FairPlayPolicy` (`LIVE_COMBAT_HUD_ALLOWED = false`).
2. **Zero Outbound Gameplay Packets:**
   - PhotonAnalysis NEVER synthesizes, cancels, modifies, or injects client-to-server gameplay packets.
   - `FairPlayPolicy.OUTBOUND_GAMEPLAY_PACKETS_ALLOWED = false`.
3. **Read-Only Passive Telemetry:**
   - Capture hooks read only events already delivered legitimately to the vanilla client (your own client inputs/inventory and visible entity/sound/block updates in range).
   - No chunk scanning, hidden entity ESP, radar, or packet inspection beyond normal vanilla client state.
4. **Post-Match Review Only:**
   - Review screens (`Right Shift`) and Fight History (`H`) open strictly on explicit user hotkey press, displaying local post-fight analysis via `GuiGraphicsExtractor`.
5. **No Required Background Network Calls:**
   - Recording, reconstruction, Eval Bar computation, and coaching generation run 100% locally offline.

### Whitelist Audit Checklist (Enforced in Phase 4 Releases)

- [ ] Verify zero `HudElementRegistry` or live HUD Mixins exist in the compiled jar.
- [ ] Verify zero outbound network packet creation or packet cancellation in `platform/*` Mixins.
- [ ] Verify zero native JNI libraries (`.dll`, `.so`, `.dylib`) inside the jar.
- [ ] Verify network upload code is unreachable unless the user explicitly clicks **Contribute Anonymized Fight**.

---

## 2. Local-First Privacy

- **Zero Account Requirement:** Players can record, review, and export fights indefinitely without signing in or connecting to any PhotonAnalysis server.
- **Opt-In Contribution is OFF by Default:** `FairPlayPolicy.OPT_IN_UPLOAD_DEFAULT = false`. Local match archiving (`.fight.zst`) never uploads anything automatically.
- **Transparent Pre-Submission Preview:** Before any opt-in upload in `mod/` or `web/`, the user inspects the exact de-identified JSON payload.

---

## 3. De-Identification Pipeline Specification

Before any fight recording leaves the user's machine for community dataset contribution, it MUST pass through all three pipeline stages in exact order:

### Stage A: Optional Public Tier Bracket Resolution (Pre-Strip)
- If tier tagging is enabled by the user, the client or browser looks up public Tier API rankings for the participant UUIDs and collapses them into coarse brackets:
  `HT1`, `LT1`, `HT2`, `LT2`, `HT3`, `LT3`, `HT4`, `LT4`, `HT5`, `LT5`, `UNRANKED`, or `UNAVAILABLE` (offline/rate-limited fallback).
- The Tier API lookup happens *before* Stage B so raw UUIDs never enter the exported payload.

### Stage B: PII & Network Identifier Stripping
The exporter MUST remove or replace all identifying fields:
- **Usernames / Display Names:** Removed entirely.
- **Player UUIDs:** Replaced with per-fight ephemeral pseudonyms (`player_a`, `player_b`, etc.).
- **Skin Textures / Cape Hashes:** Stripped.
- **Server Addresses:** Server IP, domain/hostname, MOTD, and port are stripped.
- **Chat & Sign/Book Text:** Signed chat packets, whisper logs, scoreboard custom lines, and item custom rename tags are stripped.
- **Wall-Clock Timestamps:** Exact ISO timestamps are stripped; only optional coarse `recorded_month_utc` (`YYYY-MM`) may remain for version/meta balance tracking.

### Stage C: Coordinate & Time Rebasing
- **World Coordinates `(x, y, z)` -> Fight-Origin-Relative `(dx, dy, dz)`:**
  Subtract the fight-start centroid `(x0, y0, z0)` from every logged position so base coordinates, nether portals, or SMP warps cannot be recovered.
- **Wall-Clock / Tick Epoch -> Fight-Relative `t_ms`:**
  Rebase event timestamps so engagement start is `t_ms = 0`.

### Before / After De-Identification Example

**Raw Local Capture (Never Uploaded):**
```json
{
  "server_host": "play.diasmp-example.net:25565",
  "recorded_at_utc": "2026-12-17T12:30:14Z",
  "subject": { "name": "StevePvP", "uuid": "550e8400-e29b-41d4-a716-446655440000" },
  "pos": { "x": -1428.5, "y": 64.0, "z": 8912.25 }
}
```

**Exported Community Dataset Payload (`deidentified: true, origin_rebased: true`):**
```json
{
  "metadata": {
    "recorded_month_utc": "2026-12",
    "deidentified": true,
    "origin_rebased": true
  },
  "participant": {
    "id": "player_a",
    "role": "subject",
    "tier_bracket": "HT3"
  },
  "pos": { "status": "measured", "value": { "dx": 0.0, "dy": 0.0, "dz": 0.0 } }
}
```

Both `crates/photon-schema` and `python/src/photon_analytics/validate.py` assert that `deidentified: true` payloads contain zero raw UUIDs, IPv4 addresses, or hostnames.
