## Context

A benchmark report must remain available after the last use of the CLI.

## Goals / Non-Goals

Separate the report and build directories. Preserve explicit output settings and all thresholds.

## Decisions

Use a private Cargo target for each two-round verification. Check the report files before removing an idle target. Keep per-step exit status and logs. Start remote smoke servers in a separate process group on POSIX so that stopping a wrapper also stops its server.

## Risks / Trade-offs

If a busy output directory cannot be ruled out, retain it and report the failed cleanup.
