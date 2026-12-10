#!/usr/bin/env python3
"""Verify .cargo/audit.toml ignores have tracking metadata and are still needed."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

try:
    import tomllib  # Python 3.11+
except ModuleNotFoundError:  # pragma: no cover
    tomllib = None  # type: ignore[assignment]


ADVISORY_RE = re.compile(r'"(RUSTSEC-\d{4}-\d+)"')
TRACKING_RE = re.compile(r"#\d+")
REEVAL_RE = re.compile(r"(re-?evaluate|20\d{2}-\d{2}-\d{2}|soroban-sdk\s*>)", re.IGNORECASE)


def parse_ignored_advisories(audit_toml_text: str) -> list[str]:
    """Extract ignored RUSTSEC IDs from .cargo/audit.toml."""
    if tomllib is not None:
        data = tomllib.loads(audit_toml_text)
        ignores = data.get("advisories", {}).get("ignore", [])
        return [str(item) for item in ignores]
    return ADVISORY_RE.findall(audit_toml_text)


def find_missing_metadata(audit_toml_text: str) -> list[str]:
    """Return ignored advisory IDs whose preceding comment lacks tracking issue or re-eval milestone."""
    lines = audit_toml_text.splitlines()
    missing: list[str] = []
    comment_window: list[str] = []
    in_ignore = False

    for line in lines:
        stripped = line.strip()
        if stripped.startswith("ignore"):
            in_ignore = True
            comment_window = []
            continue
        if in_ignore:
            if stripped == "]":
                break
            if stripped.startswith("#"):
                comment_window.append(stripped)
                continue
            match = ADVISORY_RE.search(stripped)
            if match:
                advisory_id = match.group(1)
                context = " ".join(comment_window)
                if not TRACKING_RE.search(context) or not REEVAL_RE.search(context):
                    missing.append(advisory_id)
                comment_window = []
    return missing


def extract_detected_advisories(audit_json: dict) -> set[str]:
    """Collect all advisory IDs reported by `cargo audit --json`."""
    detected: set[str] = set()
    for vuln in audit_json.get("vulnerabilities", {}).get("list", []):
        adv_id = vuln.get("advisory", {}).get("id")
        if adv_id:
            detected.add(str(adv_id))

    warnings = audit_json.get("warnings", {})
    if isinstance(warnings, dict):
        for entries in warnings.values():
            if isinstance(entries, list):
                for entry in entries:
                    adv_id = entry.get("advisory", {}).get("id")
                    if adv_id:
                        detected.add(str(adv_id))
    return detected


def find_stale_ignores(ignored: list[str], detected: set[str]) -> list[str]:
    """Return ignored advisories that no longer appear in the raw cargo-audit output."""
    return [adv_id for adv_id in ignored if adv_id not in detected]


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print("Usage: check_audit_ignores.py <raw-audit-report.json> [audit.toml]", file=sys.stderr)
        return 2

    report_path = Path(argv[1])
    audit_toml_path = Path(argv[2]) if len(argv) > 2 else Path(".cargo/audit.toml")

    audit_toml_text = audit_toml_path.read_text(encoding="utf-8")
    ignored = parse_ignored_advisories(audit_toml_text)
    missing_meta = find_missing_metadata(audit_toml_text)
    if missing_meta:
        print(
            f"ERROR: audit.toml ignore entries missing tracking issue or re-evaluation date: {', '.join(missing_meta)}",
            file=sys.stderr,
        )
        return 1

    audit_json = json.loads(report_path.read_text(encoding="utf-8"))
    detected = extract_detected_advisories(audit_json)
    stale = find_stale_ignores(ignored, detected)
    if stale:
        print(
            "ERROR: The following ignored advisories in .cargo/audit.toml are no longer present in Cargo.lock "
            f"and can be removed: {', '.join(stale)}",
            file=sys.stderr,
        )
        return 1

    print(f"OK: {len(ignored)} ignored advisories verified with tracking metadata and active in Cargo.lock.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
