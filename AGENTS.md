# AGENTS.md — PhotonAnalysis Agent & Attribution Guidelines

All coding agents (Antigravity, Claude Code, Codex, Copilot, etc.) working in **PhotonAnalysis** MUST follow these attribution, architecture, and verification rules.

---

## 1. Mandatory Commit & PR AI Attribution Policy

Every single commit and pull request in this repository MUST explicitly disclose AI usage, including the **agent name** and **exact model name**, and attribute commits from the agent's official/safe Git identity when applicable.

### Required Commit Trailers

Include these structured trailers at the bottom of **every commit message**:

**For AI-assisted or AI-generated commits:**
```text
AI-Usage: assisted | generated
AI-Agent: <Agent Name>
AI-Model: <Exact Model Name(s)>
Co-authored-by: <Agent Name> <<official-noreply-email>>
```

**For 100% human-authored commits:**
```text
AI-Usage: none
```

### Required Pull Request Description Section

Every PR description MUST include the `## AI Usage Disclosure` block from [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md) with real values (no `<...>` placeholders, `TBD`, or `TODO`):

```markdown
## AI Usage Disclosure
- **AI-Usage:** assisted
- **AI-Agent:** Antigravity
- **AI-Model:** <exact model name from active session>
- **Co-Author / Agent Account Attribution:** Committed/co-authored using Antigravity attribution
```

### Official & Safe Agent Git Identities

Agents should commit from their configured agent Git author identity or append a `Co-authored-by:` trailer using their official attribution address:

| Agent | Commit Author / `Co-authored-by` Convention | Notes |
| --- | --- | --- |
| **Claude Code** | `Co-authored-by: Claude <Model Name> <noreply@anthropic.com>` | Keep Claude's native attribution enabled. |
| **GitHub Copilot** | `Co-authored-by: Copilot <175728472+Copilot@users.noreply.github.com>` | Official GitHub Copilot bot identity. |
| **Google Antigravity** | Author `Antigravity <noreply@github.com>` (devbox default) or `Co-authored-by: Antigravity <noreply@google.com>` | **Never** guess `@users.noreply.github.com` addresses; GitHub maps `Co-authored-by` strictly by exact email ownership and can mis-credit unrelated users. |
| **OpenAI Codex** | `Co-authored-by: Codex <noreply@openai.com>` (or configured official bot email) | Disclose exact model name in `AI-Model:`. |
| **Other Agents** | Official published bot/noreply address if documented; otherwise disclose via `AI-Agent:` and `AI-Model:` | Never fabricate unverified personal/noreply emails. |

> **Never guess a model name:** If the runtime does not expose the exact model version string to you, ask the user or verify before committing—never invent a model version.

---

## 2. Non-Negotiable Engineering Rules

1. **Epistemic Honesty (`Measured`, Not Imagined):** Never coerce missing or client-blind telemetry into `0`. Use `Epistemic<T>` (`measured` | `estimated` | `unavailable`, rendered as `—`). See [`docs/adr/002-canonical-fight-format.md`](docs/adr/002-canonical-fight-format.md).
2. **Server Fair-Play & Privacy:** `mod/` MUST remain strictly passive and read-only—zero live in-combat HUD/overlays, zero outbound gameplay packets, and opt-in de-identified upload OFF by default. See [`PRIVACY_AND_FAIRPLAY.md`](PRIVACY_AND_FAIRPLAY.md).
3. **Hard Stop (`ML_READY_GATE`):** Do NOT train, export, or ship any ML model in `python/src/photon_analytics/ml/` until the dataset gate in [`ROADMAP.md`](ROADMAP.md) passes (`2,500+` DiaSMP fights, `500+` `HT3`–`HT1`).
4. **Minecraft 26.2 API & Stonecutter Boundary:** Keep `com.photonanalysis.{core,capture,ui}` free of Minecraft/loader imports. Target unobfuscated MC 26.2 with `net.fabricmc.fabric-loom`, Java 25, `implementation`, `client.gui.setScreen`, and Blaze3D `GuiGraphicsExtractor` (zero raw OpenGL).

---

## 3. Local Verification Commands

```bash
# Rust + WASM
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
wasm-pack build crates/photon-wasm --target web --out-dir ../../web/src/lib/wasm-pkg

# Web (SvelteKit + m3-svelte)
(cd web && pnpm run check && pnpm run build)

# Mod (MC 26.2 Fabric, Java 25)
(cd mod && ./gradlew compileJava compileClientJava test)

# Python & Contracts
(cd python && uv run ruff check && uv run pytest && uv run photon-validate ../fixtures/sample-diasmp-001.fight.json)
python3 scripts/check_ai_attribution.py --git-range HEAD
```
