#!/usr/bin/env bash
set -euo pipefail

COVERAGE_IGNORE_PATTERNS=(
    "main\.rs"
    "cli\.rs"
)
COVERAGE_IGNORE="$(IFS='|'; echo "${COVERAGE_IGNORE_PATTERNS[*]}")"

info()    { echo "\033[0;36m[INFO]\033[0m  $*"; }
success() { echo "\033[0;32m[OK]\033[0m    $*"; }
error()   { echo "\033[0;31m[ERROR]\033[0m $*" >&2; }
header()  { echo "\033[1m\033[0;36m==> $*\033[0m"; }

header "Testing Code Coverage Gate"

JOBS=${JOBS:-2}
COVERAGE_MODE=${COVERAGE_MODE:-report}
BASELINE_FILE=${COVERAGE_BASELINE_FILE:-scripts/ci/coverage-baseline.txt}
info "Cleaning up old coverage data..."
cargo llvm-cov clean --workspace

info "Running workspace tests with llvm-cov (-j $JOBS)..."
cargo llvm-cov --no-report --jobs "$JOBS" --workspace -q \
    -- --test-threads="$JOBS"

info "Analyzing coverage report for truly unreachable lines..."
REPORT_DIR="$(mktemp -d)"
trap 'rm -f "$REPORT_DIR/coverage" "$REPORT_DIR/uncovered"; rmdir "$REPORT_DIR"' EXIT
cargo llvm-cov report --ignore-filename-regex "$COVERAGE_IGNORE" --text > "$REPORT_DIR/coverage"
awk '
    /^ *[0-9]+[|] *[0-9]+[|]/ { lines++ }
    /^ *[0-9]+[|]  *0[|]/ && !/panic!|^[^|]*\|[^|]*\|[[:space:]]*((\}[;,]?)|(\}\);?))[[:space:]]*$|return None;|return;|continue[;,]|\)\?;/ { print }
    END { if (!lines) exit 1 }
' "$REPORT_DIR/coverage" > "$REPORT_DIR/uncovered"
UNCOV="$(awk 'END { print NR }' "$REPORT_DIR/uncovered")"

if [[ "$UNCOV" -ne 0 ]]; then
    info "$UNCOV lines were never executed"
    cat "$REPORT_DIR/uncovered"
    if [[ "$COVERAGE_MODE" == "blocking" ]]; then
        if [[ ! -f "$BASELINE_FILE" ]]; then
            error "Coverage baseline file is missing: $BASELINE_FILE"
            exit 1
        fi
        BASELINE=$(tr -d '[:space:]' < "$BASELINE_FILE")
        if [[ ! "$BASELINE" =~ ^[0-9]+$ ]]; then
            error "Coverage baseline must be an integer: $BASELINE_FILE"
            exit 1
        fi
        if [[ "$UNCOV" -gt "$BASELINE" ]]; then
            error "Coverage regression: $UNCOV uncovered lines exceeds baseline $BASELINE"
            exit 1
        fi
        success "Coverage blocking gate passed: $UNCOV uncovered lines <= baseline $BASELINE."
    fi
    exit 0
fi

success "Coverage report passed with no uncovered lines."
