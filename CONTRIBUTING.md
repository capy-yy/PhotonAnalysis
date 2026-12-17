# Contributing to PhotonAnalysis

Thank you for contributing to **PhotonAnalysis**! Both human contributors and AI coding agents are welcome, provided all contributions follow our **Commit & PR AI Attribution Policy** and **Verification Checklist**.

---

## 1. Enable the Local Commit Hook (Recommended)

Activate the repository-tracked Git hooks once per clone so commit messages are validated locally before pushing:

```bash
git config core.hooksPath .githooks
```

---

## 2. Commit Message Format (Enforced in Hook & CI)

Every non-merge commit MUST end with structured AI attribution trailers.

### Example A — AI-Assisted Commit (Co-Authored)

```text
feat(core): add DiaSMP armor durability Eval Bar term

AI-Usage: assisted
AI-Agent: Claude Code
AI-Model: Claude Opus 4.6
Co-authored-by: Claude Opus 4.6 <noreply@anthropic.com>
```

### Example B — Agent-Authored Commit

When an agent commits directly from its configured agent Git author identity (e.g. `git config user.name` is `Antigravity` matching `AI-Agent`):

```text
chore: bootstrap PhotonAnalysis monorepo

AI-Usage: generated
AI-Agent: Antigravity
AI-Model: <Exact Model Name>
Co-authored-by: Antigravity <noreply@google.com>
```

### Example C — 100% Human-Authored Commit

```text
docs: fix typo in ROADMAP.md

AI-Usage: none
```

---

## 3. Official / Safe Agent Git Identities

| Agent | Author / `Co-authored-by` Identity |
| --- | --- |
| **Claude Code** | `Co-authored-by: Claude <Model Name> <noreply@anthropic.com>` |
| **GitHub Copilot** | `Co-authored-by: Copilot <175728472+Copilot@users.noreply.github.com>` |
| **Google Antigravity** | Author `Antigravity <noreply@github.com>` / `Co-authored-by: Antigravity <noreply@google.com>` |
| **OpenAI Codex** | `Co-authored-by: Codex <noreply@openai.com>` |

> **Important:** Never invent unverified `@users.noreply.github.com` emails for `Co-authored-by`—GitHub matches trailers strictly by email ownership and could link an unrelated person's account.

---

## 4. Pull Request Descriptions

Fill out the **AI Usage Disclosure** section in [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md) on every PR. The `ai-attribution` CI workflow validates both the PR body and every commit in the branch.

---

## 5. Pre-Push Verification

See [`AGENTS.md`](AGENTS.md#3-local-verification-commands) for the full Rust, WASM, SvelteKit, Minecraft 26.2 Fabric, and Python validation commands.
