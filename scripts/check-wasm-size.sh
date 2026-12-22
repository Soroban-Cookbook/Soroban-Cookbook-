#!/usr/bin/env bash
# check-wasm-size.sh — fail CI when a compiled contract WASM binary exceeds its
# size budget (issue #1442).
#
# Usage:
#   ./scripts/check-wasm-size.sh [--dir target/wasm32v1-none/release] [--config scripts/wasm-size-thresholds.txt]
#
# Thresholds live in scripts/wasm-size-thresholds.txt, one entry per line:
#   <contract-name-or-glob> <max-bytes>
# Lines starting with '#' and blank lines are ignored. The first matching
# pattern wins; unmatched contracts fall back to DEFAULT_MAX_BYTES.
#
# When GITHUB_STEP_SUMMARY is set, a markdown table of every contract's size is
# appended to it so the numbers show up in the Actions run summary.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WASM_DIR="${ROOT}/target/wasm32v1-none/release"
CONFIG="${ROOT}/scripts/wasm-size-thresholds.txt"
DEFAULT_MAX_BYTES=$((128 * 1024))

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dir) WASM_DIR="$2"; shift 2 ;;
    --config) CONFIG="$2"; shift 2 ;;
    --default) DEFAULT_MAX_BYTES="$2"; shift 2 ;;
    -h|--help) sed -n '2,16p' "${BASH_SOURCE[0]}"; exit 0 ;;
    *) echo "check-wasm-size: unknown argument: $1" >&2; exit 2 ;;
  esac
done

if [[ ! -d "$WASM_DIR" ]]; then
  echo "check-wasm-size: no WASM output directory at $WASM_DIR" >&2
  exit 1
fi

PATTERNS=()
LIMITS=()
if [[ -f "$CONFIG" ]]; then
  while IFS= read -r line || [[ -n "$line" ]]; do
    line="${line%%#*}"
    # shellcheck disable=SC2086
    set -- $line
    [[ $# -eq 0 ]] && continue
    if [[ $# -ne 2 || ! "$2" =~ ^[0-9]+$ ]]; then
      echo "check-wasm-size: malformed threshold line: $line" >&2
      exit 2
    fi
    PATTERNS+=("$1")
    LIMITS+=("$2")
  done < "$CONFIG"
fi

limit_for() {
  local name="$1" i
  for i in "${!PATTERNS[@]}"; do
    # shellcheck disable=SC2053
    if [[ "$name" == ${PATTERNS[$i]} ]]; then
      echo "${LIMITS[$i]}"
      return
    fi
  done
  echo "$DEFAULT_MAX_BYTES"
}

human() { # bytes -> "12.3 KiB"
  awk -v b="$1" 'BEGIN { printf "%.1f KiB", b / 1024 }'
}

shopt -s nullglob
WASMS=("$WASM_DIR"/*.wasm)
shopt -u nullglob

if [[ ${#WASMS[@]} -eq 0 ]]; then
  echo "check-wasm-size: no .wasm artifacts found in $WASM_DIR" >&2
  exit 1
fi

SUMMARY="${GITHUB_STEP_SUMMARY:-}"
if [[ -n "$SUMMARY" ]]; then
  {
    echo "### WASM binary sizes"
    echo
    echo "| Contract | Size | Limit | Status |"
    echo "| --- | ---: | ---: | --- |"
  } >> "$SUMMARY"
fi

FAILED=0
for wasm in "${WASMS[@]}"; do
  name="$(basename "$wasm" .wasm)"
  size="$(wc -c < "$wasm" | tr -d ' ')"
  limit="$(limit_for "$name")"
  if (( size > limit )); then
    status="❌ over by $(human $((size - limit)))"
    FAILED=1
  else
    status="✅ ok"
  fi
  printf '%-48s %10s / %10s  %s\n' "$name" "$(human "$size")" "$(human "$limit")" "$status"
  if [[ -n "$SUMMARY" ]]; then
    echo "| \`$name\` | $(human "$size") | $(human "$limit") | $status |" >> "$SUMMARY"
  fi
done

if (( FAILED )); then
  echo "check-wasm-size: one or more contracts exceed their size threshold" >&2
  exit 1
fi
echo "check-wasm-size: all ${#WASMS[@]} contracts within budget"
