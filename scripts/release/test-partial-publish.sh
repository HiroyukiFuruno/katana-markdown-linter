#!/usr/bin/env bash
set -euo pipefail

source scripts/release/verify-release-common.sh
source scripts/release/verify-release-assets.sh
source scripts/release/verify-release-registries.sh

VERSION_BARE="$1"
TAG="v$VERSION_BARE"
local_target="$(git rev-parse HEAD)"
release_tag="$TAG"
release_title="$TAG"
release_target="$local_target"
release_url="https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/$TAG"
release_draft=false
release_prerelease=false
crate_version="$VERSION_BARE"

# 正常系と個々の失敗理由を分け、別の検査での失敗による誤合格を防ぐ。
validate_release_metadata
validate_crate_version

expect_rejection() {
  local name="$1" expected="$2" validator="$3"
  local output
  if output="$("$validator" 2>&1)"; then
    echo "$name was accepted" >&2
    exit 1
  fi
  if [[ "$output" != *"$expected"* ]]; then
    echo "$name failed at the wrong check: $output" >&2
    exit 1
  fi
  echo "Rejected $name: $output"
}

release_tag="" expect_rejection "missing release" "GitHub Release tag mismatch" validate_release_metadata
release_title="" expect_rejection "missing title" "GitHub Release title mismatch" validate_release_metadata
release_prerelease=true expect_rejection "prerelease" "prerelease state mismatch" validate_release_metadata
release_draft=true expect_rejection "draft" "draft state mismatch" validate_release_metadata
release_target="" expect_rejection "wrong target" "differs from the local tag target" validate_release_metadata
release_url="" expect_rejection "missing URL" "GitHub Release URL missing" validate_release_metadata
crate_version="" expect_rejection "missing crate" "crates.io version mismatch" validate_crate_version
