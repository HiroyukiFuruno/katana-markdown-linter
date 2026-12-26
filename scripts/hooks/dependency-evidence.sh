#!/usr/bin/env bash

issue_reference() {
  local value=""
  local issue_ref=""

  for value in "$@"; do
    issue_ref="$(printf "%s\n" "$value" | sed -nE 's/.*[Ii]ssue[-_\/ ]*([0-9][0-9]*).*/\1/p')"
    if [[ -n "${issue_ref}" ]]; then
      echo "${issue_ref}"
      return 0
    fi

    issue_ref="$(printf "%s\n" "$value" | sed -nE 's/.*#([0-9][0-9]*).*/\1/p')"
    if [[ -n "${issue_ref}" ]]; then
      echo "${issue_ref}"
      return 0
    fi
  done

  return 1
}

has_file_changed() {
  local target="$1"
  shift
  local file
  for file in "$@"; do
    if [[ "${file}" == "${target}" ]]; then
      return 0
    fi
  done
  return 1
}

check_evidence_file() {
  local evidence_file="$1"
  local issue_id="$2"
  if [[ ! -f "${evidence_file}" ]]; then
    echo "Downstream dependency update requires evidence file: ${evidence_file}" >&2
    echo "Create an issue-linked evidence ledger before pushing." >&2
    return 1
  fi

  if ! grep -Eiq '^( |\t)*upstream[[:space:]-]*release[[:space:]]*:' "${evidence_file}"; then
    echo "Evidence file ${evidence_file} missing required marker 'upstream release:'" >&2
    return 1
  fi
  if ! grep -Eiq '^( |\t)*api[[:space:]-]*migration[[:space:]-]*note[[:space:]]*:' "${evidence_file}"; then
    echo "Evidence file ${evidence_file} missing required marker 'api migration note:'" >&2
    return 1
  fi
  if ! grep -Eiq '^( |\t)*verification[[:space:]-]*evidence[[:space:]]*:' "${evidence_file}"; then
    echo "Evidence file ${evidence_file} missing required marker 'verification evidence:'" >&2
    return 1
  fi

  echo "Dependency evidence is present: ${evidence_file}"
  return 0
}
