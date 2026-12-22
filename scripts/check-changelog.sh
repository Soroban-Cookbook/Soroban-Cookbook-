#!/usr/bin/env bash
# Fail when a diff changes contract code without also touching CHANGELOG.md.
#
# Usage: scripts/check-changelog.sh <base-ref> [<head-ref>]
#   base-ref  e.g. origin/main
#   head-ref  defaults to HEAD
#
# Contract code means anything under examples/, shared/, templates/, tests/,
# or the root workspace Cargo.toml (which pins the soroban-sdk version).
# Docs-only, book-only, and workflow-only changes do not require an entry.
set -euo pipefail

BASE="${1:-}"
if [[ -z "${BASE}" ]]; then
  echo "usage: scripts/check-changelog.sh <base-ref> [<head-ref>]" >&2
  exit 2
fi
HEAD_REF="${2:-HEAD}"

if ! git diff --quiet "$BASE" "$HEAD_REF" -- CHANGELOG.md; then
  echo "check-changelog: CHANGELOG.md was updated in this range."
  exit 0
fi

CODE_PATHS='^(examples|shared|templates|tests)/|^Cargo\.toml$'
NEEDS_ENTRY=0
while IFS= read -r file; do
  [[ -z "${file}" ]] && continue
  if [[ "${file}" =~ ${CODE_PATHS} ]]; then
    echo "check-changelog: contract code changed: ${file}"
    NEEDS_ENTRY=1
  fi
done < <(git diff --name-only "$BASE" "$HEAD_REF")

if [[ "${NEEDS_ENTRY}" -eq 0 ]]; then
  echo "check-changelog: no contract-code changes; CHANGELOG entry not required."
  exit 0
fi

cat >&2 <<'EOF'
check-changelog: this range changes contract code but not CHANGELOG.md.

Add an entry under [Unreleased] in CHANGELOG.md describing what changed and
what learners who copied the affected example must update. See the
"Changelog Entries" section of CONTRIBUTING.md.

If the change genuinely cannot affect learners (CI-only refactor, typo fix in
prose), put [skip changelog] in the pull request title instead.
EOF
exit 1
