from __future__ import annotations

import argparse
import itertools
import json
import re
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, ValidationError

UUID_RE = re.compile(r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b")
IPV4_RE = re.compile(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")


def repo_root() -> Path:
    return Path(__file__).resolve().parents[3]


def load_schema(schema_filename: str) -> dict[str, Any]:
    schema_path = repo_root() / "schemas" / schema_filename
    return json.loads(schema_path.read_text(encoding="utf-8"))


def check_zero_pii(payload: dict[str, Any]) -> None:
    serialized = json.dumps(payload, sort_keys=True)
    if UUID_RE.search(serialized):
        raise ValueError("De-identified payload contains a raw UUID; PII check failed")
    if IPV4_RE.search(serialized):
        raise ValueError("De-identified payload contains an IPv4 address; PII check failed")


def validate_fight_payload(payload: dict[str, Any]) -> None:
    schema = load_schema("fight.schema.json")
    Draft202012Validator.check_schema(schema)
    Draft202012Validator(schema).validate(payload)

    events = payload.get("events", [])
    for prev, curr in itertools.pairwise(events):
        if curr["t_ms"] < prev["t_ms"]:
            raise ValueError(
                f"Non-monotonic event timestamp between seq {prev['seq']} and seq {curr['seq']}"
            )

    if payload.get("metadata", {}).get("deidentified"):
        check_zero_pii(payload)


def validate_analysis_payload(payload: dict[str, Any]) -> None:
    schema = load_schema("analysis.schema.json")
    Draft202012Validator.check_schema(schema)
    Draft202012Validator(schema).validate(payload)


def validate_fight_file(path: Path) -> dict[str, Any]:
    payload = json.loads(path.read_text(encoding="utf-8"))
    validate_fight_payload(payload)
    return payload


def validate_analysis_file(path: Path) -> dict[str, Any]:
    payload = json.loads(path.read_text(encoding="utf-8"))
    validate_analysis_payload(payload)
    return payload


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="photon-validate",
        description="Validate PhotonAnalysis .fight.json or analysis JSON against Draft 2020-12 schemas.",
    )
    parser.add_argument("path", type=Path, help="Path to JSON file to validate")
    parser.add_argument(
        "--analysis",
        action="store_true",
        help="Validate against schemas/analysis.schema.json instead of fight.schema.json",
    )
    args = parser.parse_args(argv)

    try:
        if args.analysis:
            data = validate_analysis_file(args.path)
            print(f"OK (analysis): {args.path} [fight_id={data['fight_id']}]")
        else:
            data = validate_fight_file(args.path)
            print(
                f"OK (fight): {args.path} [fight_id={data['fight_id']}, "
                f"events={len(data['events'])}, snapshots={len(data['snapshots'])}]"
            )
    except (OSError, json.JSONDecodeError, ValidationError, ValueError) as exc:
        print(f"Validation failed: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
