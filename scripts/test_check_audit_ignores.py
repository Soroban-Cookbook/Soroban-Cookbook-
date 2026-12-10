import unittest
from scripts.check_audit_ignores import (
    extract_detected_advisories,
    find_missing_metadata,
    find_stale_ignores,
    parse_ignored_advisories,
)


class CheckAuditIgnoresTests(unittest.TestCase):
    def test_parses_valid_audit_toml_with_metadata(self):
        toml_text = """
[advisories]
ignore = [
    # Tracking: #1437 | Re-evaluate: 2026-06-30 or when soroban-sdk > 28.1.0
    "RUSTSEC-2024-0436",
]
"""
        self.assertEqual(parse_ignored_advisories(toml_text), ["RUSTSEC-2024-0436"])
        self.assertEqual(find_missing_metadata(toml_text), [])

    def test_flags_missing_tracking_metadata(self):
        toml_text = """
[advisories]
ignore = [
    # waiting for upstream
    "RUSTSEC-2026-0012",
]
"""
        self.assertEqual(find_missing_metadata(toml_text), ["RUSTSEC-2026-0012"])

    def test_detects_stale_ignores_when_advisory_is_resolved(self):
        report = {
            "vulnerabilities": {"list": [{"advisory": {"id": "RUSTSEC-2026-0012"}}]},
            "warnings": {"unmaintained": [{"advisory": {"id": "RUSTSEC-2024-0436"}}]},
        }
        detected = extract_detected_advisories(report)
        self.assertEqual(
            find_stale_ignores(["RUSTSEC-2024-0436", "RUSTSEC-2026-0012", "RUSTSEC-2026-0097"], detected),
            ["RUSTSEC-2026-0097"],
        )


if __name__ == "__main__":
    unittest.main()
