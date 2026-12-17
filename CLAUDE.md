# CLAUDE.md

Read and follow [`AGENTS.md`](AGENTS.md) for all PhotonAnalysis engineering rules, verification commands, and mandatory commit/PR attribution requirements.

## Claude Code Attribution Rules

1. **Keep native Claude attribution enabled** — never strip `Co-authored-by: Claude <Model Name> <noreply@anthropic.com>` from commits or AI attribution from PR descriptions.
2. **Every commit MUST include:**
   - `AI-Usage: assisted` (or `generated`)
   - `AI-Agent: Claude Code`
   - `AI-Model: <exact active Claude model name, e.g. Claude Sonnet 4.6 / Claude Opus 4.6>`
   - `Co-authored-by: Claude <Model Name> <noreply@anthropic.com>`
3. **Every PR description MUST fill in** the `## AI Usage Disclosure` section in [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md) with `AI-Usage`, `AI-Agent`, and `AI-Model`.
