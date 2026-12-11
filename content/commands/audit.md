+++
name = "audit"
description = "Audit a path or the working diff for security, performance, architecture, and maintainability"
argument-hint = "[path, module, or 'diff' — defaults to the working diff] [--only sec|perf|arch|maint]"
+++

Audit: {{capability:arguments}} (if empty, audit the working tree via `git diff HEAD` plus untracked
files in scope).

Load `{{skill:code-audit}}` with {{capability:skill-tool}} and follow it. `--only <axis>` restricts the
run to the named axes; otherwise inspect the target first and run only the axes with touched surfaces.

## Optional parallel delegation

Audit in this session by default. Propose read-only parallel investigators (one per active axis, using
{{capability:general-agent}}) only when the target is large enough to repay the extra context cost, per
the contract's subagent rule. On approval, dispatch them **in parallel, in one message**; each loads
`{{skill:code-audit}}` and its axis lens skill with {{capability:skill-tool}}. If the harness limits
concurrent subagents, run in waves and consolidate once all delegated axes return; if dispatch is
blocked, audit in this session.

## After the report

Nothing is fixed or filed until I decide (a comment on an existing issue counts as filing):

- **fix now** → follow `{{skill:delivery}}`, loaded with {{capability:skill-tool}} (tests first where it
  matters).
- **issue** → search existing issues via `gh` only for findings chosen to file, to avoid duplicates.
  Security findings → label `security-debt`; other axes → label `tech-debt` (surface · risk · fix ·
  severity).
- **deliberate trade-off** (with mitigations) → record in an ADR via `{{command:spec}}` (architectural)
  or in `AGENTS.md` / the governing doc, never as debt.

Once every selected finding has a call, summarize: fixed vs deferred (with issue numbers), per axis.
