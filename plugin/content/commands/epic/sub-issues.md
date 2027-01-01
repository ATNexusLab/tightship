# Sub-issues

## Bodies

Parent epic:

```markdown
<One sentence: what this delivers and to whom.>

**Spec:** `<path>`

## Scope
- <Short summary of what the epic delivers.>

## Out of scope
- <Copied concisely from the spec.>

## Execution order
1. <Step 1 title>
2. <Step 2 title>
```

Each sub-issue:

```markdown
**Step <k> of <N>** · <After #<prev> / First step> · **Spec:** `<path>`

## Scope
<2–4 lines: what this step builds and the files/area it touches.>

## Done when
<Observable check that proves this step is green, citing the spec's scenario or rule numbers.>
```

## Publishing

1. Update or create the parent epic using the scenario's native type (GitHub Issue, GitLab Premium Epic, or
   GitLab Free Issue).
2. Create each child item strictly in order `1 → 2 → … → N`, attaching the native parent link and native
   dependency link (`--blocked-by` on GitHub, `blocked by` on GitLab Premium, `relates to` + order in text on
   GitLab Free).
3. When a board is configured, put the epic and its child items in `Todo` and the current sprint, place their
   cards below the work already queued, and check the order, per `{{skill:project-host}}`'s "Execution
   order". Report a host limit that applies, such as an epic or a Task with no card.
