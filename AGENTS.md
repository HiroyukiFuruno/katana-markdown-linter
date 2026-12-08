# Project Rules

- `README.md` and public Markdown under `docs/` must be written in English.
- Do not add Japanese prose or Japanese status labels to user-facing documentation.
- When updating public documentation, run `just ast-lint` before reporting completion, except for README-only modifications validated by `scripts/hooks/docs-gate.py`.
- Use `scripts/openspec` instead of calling a bare `openspec` command from
  agent instructions or local workflow docs.
