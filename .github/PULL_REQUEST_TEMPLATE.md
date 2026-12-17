## Summary
- Describe what changed and why.

## Verification
- [ ] Rust (`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`)
- [ ] Web (`pnpm run check && pnpm run build`)
- [ ] Mod (`./gradlew compileJava compileClientJava test`)
- [ ] Python (`uv run ruff check && uv run pytest && uv run photon-validate ../fixtures/sample-diasmp-001.fight.json`)

## AI Usage Disclosure
- **AI-Usage:** `<assisted | generated | none>`
- **AI-Agent:** `<e.g. Antigravity, Claude Code, Codex, Copilot, or N/A>`
- **AI-Model:** `<exact model name(s), or N/A>`
- **Co-Author / Agent Account Attribution:** `<Confirm commits use the agent's official author or Co-authored-by identity where available, or N/A>`
