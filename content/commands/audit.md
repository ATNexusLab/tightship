+++
name = "audit"
description = "Audit a path or the working diff for security, performance, architecture, and maintainability"
argument-hint = "[path, module, or 'diff' — defaults to the work in progress] [--only sec|perf|arch|maint]"
+++

Audit: {{capability:arguments}} (if empty, audit the work in progress as `{{skill:code-audit}}` defines it).

Load `{{skill:code-audit}}` with {{capability:skill-tool}} and follow it. `--only <axis>` restricts the
run to the named axes.

Investigators run only when I ask for them, for a target too large to wait on. Then propose one read-only
{{capability:general-agent}} per area of the ledger, never per axis, each auditing only its areas with
`{{skill:code-audit}}`; show who runs each and the estimated tokens, and wait for my ok. Dispatch them in
one message, and consolidate their results into the ledger before the report.
