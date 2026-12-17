from __future__ import annotations

import importlib.util
from pathlib import Path

SCRIPT_PATH = Path(__file__).resolve().parents[2] / "scripts" / "check_ai_attribution.py"
SPEC = importlib.util.spec_from_file_location("check_ai_attribution", SCRIPT_PATH)
assert SPEC is not None and SPEC.loader is not None
ATTRIBUTION = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ATTRIBUTION)


def test_valid_coauthored_ai_commit() -> None:
    msg = """feat(core): implement formula Eval Bar baseline

AI-Usage: assisted
AI-Agent: Claude Code
AI-Model: Claude Opus 4.6
Co-authored-by: Claude Opus 4.6 <noreply@anthropic.com>
"""
    assert ATTRIBUTION.validate_commit_message(msg, author_name="Capy") == []


def test_valid_agent_authored_commit_without_duplicate_coauthor() -> None:
    msg = """chore: bootstrap PhotonAnalysis monorepo

AI-Usage: generated
AI-Agent: Antigravity
AI-Model: Gemini 2.5 Pro
"""
    assert ATTRIBUTION.validate_commit_message(msg, author_name="Antigravity") == []


def test_valid_human_only_commit() -> None:
    msg = """docs: adjust formatting in ROADMAP.md

AI-Usage: none
"""
    assert ATTRIBUTION.validate_commit_message(msg, author_name="Capy") == []


def test_rejects_missing_ai_usage() -> None:
    msg = "chore: update README\n"
    errors = ATTRIBUTION.validate_commit_message(msg, author_name="Capy")
    assert any("AI-Usage" in err for err in errors)


def test_rejects_placeholder_or_missing_model() -> None:
    missing_model = """feat: add replay parser

AI-Usage: assisted
AI-Agent: Claude Code
Co-authored-by: Claude Opus 4.6 <noreply@anthropic.com>
"""
    assert any("AI-Model" in err for err in ATTRIBUTION.validate_commit_message(missing_model))

    placeholder_model = """feat: add replay parser

AI-Usage: assisted
AI-Agent: Antigravity
AI-Model: <TBD>
Co-authored-by: Antigravity <noreply@google.com>
"""
    assert any("AI-Model" in err for err in ATTRIBUTION.validate_commit_message(placeholder_model))


def test_rejects_human_author_ai_commit_without_coauthor() -> None:
    msg = """feat: add DiaSMP rule pack

AI-Usage: assisted
AI-Agent: Claude Code
AI-Model: Claude Opus 4.6
"""
    errors = ATTRIBUTION.validate_commit_message(msg, author_name="Capy")
    assert any("Co-authored-by" in err for err in errors)


def test_pr_body_validation() -> None:
    valid_ai_pr = """## Summary
- Initialized PhotonAnalysis monorepo.

## AI Usage Disclosure
- **AI-Usage:** generated
- **AI-Agent:** Antigravity
- **AI-Model:** Gemini 2.5 Pro
- **Co-Author / Agent Account Attribution:** Authored using Antigravity account + Co-authored-by
"""
    assert ATTRIBUTION.validate_pr_body(valid_ai_pr) == []

    valid_none_pr = """## Summary
- Fixed typo manually.

## AI Usage Disclosure
- **AI-Usage:** none
- **AI-Agent:** N/A
- **AI-Model:** N/A
"""
    assert ATTRIBUTION.validate_pr_body(valid_none_pr) == []

    template_unfilled = Path(__file__).resolve().parents[2] / ".github" / "PULL_REQUEST_TEMPLATE.md"
    errors = ATTRIBUTION.validate_pr_body(template_unfilled.read_text(encoding="utf-8"))
    assert errors
