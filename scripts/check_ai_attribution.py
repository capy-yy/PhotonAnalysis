#!/usr/bin/env python3
"""Validate PhotonAnalysis commit messages and PR descriptions for AI usage disclosure."""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

ALLOWED_AI_USAGE = {"none", "assisted", "generated"}
PLACEHOLDER_VALUES = {"", "tbd", "todo", "n/a", "na", "unknown", "placeholder"}
CO_AUTHOR_RE = re.compile(r"^.+?\s+<[^<>\s@]+@[^<>\s@]+\.[^<>\s@]+>$")
FIELD_RE = re.compile(
    r"^\s*(?:[-*]\s+)?(?:\*\*)?(AI-Usage|AI-Agent|AI-Model|Co-authored-by)(?::\*\*|\*\*:|:)\s*(.*)$",
    re.IGNORECASE,
)


def _clean_value(raw: str) -> str:
    val = raw.strip()
    if len(val) >= 2 and val.startswith("`") and val.endswith("`"):
        val = val[1:-1].strip()
    if len(val) >= 4 and val.startswith("**") and val.endswith("**"):
        val = val[2:-2].strip()
    return val


def _is_placeholder(value: str) -> bool:
    cleaned = value.strip()
    lower = cleaned.lower()
    if lower in PLACEHOLDER_VALUES:
        return True
    return cleaned.startswith("<") and cleaned.endswith(">")


def strip_commit_comments(raw_message: str) -> str:
    lines: list[str] = []
    for line in raw_message.splitlines():
        if line.startswith("# ------------------------ >8 ------------------------"):
            break
        if line.lstrip().startswith("#"):
            continue
        lines.append(line)
    return "\n".join(lines).strip()


def parse_attribution_fields(text: str) -> dict[str, list[str]]:
    fields: dict[str, list[str]] = {
        "ai-usage": [],
        "ai-agent": [],
        "ai-model": [],
        "co-authored-by": [],
    }
    for line in text.splitlines():
        match = FIELD_RE.match(line)
        if not match:
            continue
        key = match.group(1).lower()
        value = _clean_value(match.group(2))
        fields[key].append(value)
    return fields


def _author_matches_agent(author_name: str | None, agent_name: str) -> bool:
    if not author_name:
        return False
    author_norm = author_name.strip().lower()
    agent_norm = agent_name.strip().lower()
    if len(author_norm) < 3 or len(agent_norm) < 3:
        return False
    return agent_norm in author_norm or author_norm in agent_norm


def validate_commit_message(message: str, author_name: str | None = None) -> list[str]:
    errors: list[str] = []
    cleaned = strip_commit_comments(message)
    if not cleaned:
        return ["Commit message is empty."]

    fields = parse_attribution_fields(cleaned)
    usage_vals = fields["ai-usage"]
    if not usage_vals:
        errors.append(
            "Missing required `AI-Usage:` trailer (`assisted`, `generated`, or `none`)."
        )
        return errors

    usage = usage_vals[-1].strip().lower()
    if _is_placeholder(usage) or usage not in ALLOWED_AI_USAGE:
        errors.append(
            f"Invalid `AI-Usage:` value {usage_vals[-1]!r}; expected one of: assisted, generated, none."
        )
        return errors

    if usage == "none":
        return errors

    agent_vals = fields["ai-agent"]
    if not agent_vals or _is_placeholder(agent_vals[-1]) or agent_vals[-1].lower() == "none":
        errors.append(
            "Missing or placeholder `AI-Agent:` trailer for AI-assisted/generated commit."
        )
        agent_name = ""
    else:
        agent_name = agent_vals[-1]

    model_vals = fields["ai-model"]
    if not model_vals or _is_placeholder(model_vals[-1]) or model_vals[-1].lower() == "none":
        errors.append(
            "Missing or placeholder `AI-Model:` trailer (include the exact model name)."
        )

    valid_coauthors = [c for c in fields["co-authored-by"] if CO_AUTHOR_RE.match(c)]
    agent_is_author = bool(agent_name) and _author_matches_agent(author_name, agent_name)
    if not valid_coauthors and not agent_is_author:
        errors.append(
            "AI commits must either be authored from the agent's Git identity or include a "
            "`Co-authored-by: <Agent Name> <<email>>` trailer."
        )

    return errors


def validate_pr_body(body: str) -> list[str]:
    errors: list[str] = []
    if not body or not body.strip():
        return [
            "Pull request description is empty; include the `## AI Usage Disclosure` section."
        ]

    fields = parse_attribution_fields(body)
    usage_vals = fields["ai-usage"]
    if not usage_vals:
        errors.append(
            "PR description is missing `AI-Usage:` (`assisted`, `generated`, or `none`)."
        )
        return errors

    usage = usage_vals[-1].strip().lower()
    if _is_placeholder(usage) or usage not in ALLOWED_AI_USAGE:
        errors.append(
            f"Invalid PR `AI-Usage:` value {usage_vals[-1]!r}; expected assisted, generated, or none."
        )
        return errors

    if usage == "none":
        return errors

    agent_vals = fields["ai-agent"]
    if not agent_vals or _is_placeholder(agent_vals[-1]) or agent_vals[-1].lower() == "none":
        errors.append("PR description is missing a concrete `AI-Agent:` value.")

    model_vals = fields["ai-model"]
    if not model_vals or _is_placeholder(model_vals[-1]) or model_vals[-1].lower() == "none":
        errors.append("PR description is missing a concrete `AI-Model:` value.")

    return errors


def _git_current_author_name() -> str | None:
    res = subprocess.run(
        ["git", "var", "GIT_AUTHOR_IDENT"],
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0 or not res.stdout.strip():
        return None
    return res.stdout.split("<", 1)[0].strip()


def _validate_git_range(rev_range: str) -> int:
    rev_list = subprocess.run(
        ["git", "rev-list", "--no-merges", rev_range],
        capture_output=True,
        text=True,
        check=False,
    )
    if rev_list.returncode != 0:
        print(f"error: failed to list commits for {rev_range}: {rev_list.stderr}", file=sys.stderr)
        return 1

    commits = [line.strip() for line in rev_list.stdout.splitlines() if line.strip()]
    if not commits:
        print(f"OK: no non-merge commits found in {rev_range}")
        return 0

    all_errors: list[str] = []
    for sha in commits:
        show = subprocess.run(
            ["git", "show", "-s", "--format=%an%n%B", sha],
            capture_output=True,
            text=True,
            check=True,
        )
        lines = show.stdout.splitlines()
        author_name = lines[0] if lines else None
        msg = "\n".join(lines[1:])
        errs = validate_commit_message(msg, author_name=author_name)
        for err in errs:
            all_errors.append(f"Commit {sha[:8]} ({author_name or 'unknown'}): {err}")

    if all_errors:
        print("AI attribution check failed:", file=sys.stderr)
        for err in all_errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"OK: validated {len(commits)} commit(s) in {rev_range}")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Enforce AI usage, agent, model, and co-author attribution on commits and PRs."
    )
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--commit-msg-file", type=Path, help="Path to commit message file")
    group.add_argument("--git-range", help="Git revision range or single commit (e.g. base..head)")
    group.add_argument("--pr-body-env", help="Environment variable name holding PR description")
    args = parser.parse_args(argv)

    if args.commit_msg_file is not None:
        raw = args.commit_msg_file.read_text(encoding="utf-8")
        errs = validate_commit_message(raw, author_name=_git_current_author_name())
        if errs:
            print("Commit rejected by AI attribution policy:", file=sys.stderr)
            for err in errs:
                print(f"  - {err}", file=sys.stderr)
            print(
                "\nExpected trailers (see CONTRIBUTING.md):\n"
                "  AI-Usage: assisted\n"
                "  AI-Agent: <Agent Name>\n"
                "  AI-Model: <Exact Model Name>\n"
                "  Co-authored-by: <Agent Name> <<official-noreply-email>>\n"
                "Or for 100% human-authored commits:\n"
                "  AI-Usage: none",
                file=sys.stderr,
            )
            return 1
        return 0

    if args.git_range is not None:
        return _validate_git_range(args.git_range)

    pr_body = os.environ.get(args.pr_body_env, "")
    errs = validate_pr_body(pr_body)
    if errs:
        print("PR description failed AI attribution check:", file=sys.stderr)
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        return 1
    print("OK: PR description includes valid AI usage disclosure")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
