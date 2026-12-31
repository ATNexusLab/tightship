# The project area

Load `{{skill:project-host}}` with {{capability:skill-tool}} before diagnosing or applying this area.

## Diagnose and ask

Detect the host and plan (`GitHub`, `GitLab Free`, or `GitLab Premium`) by `{{skill:project-host}}`, and
look before creating: existing boards or Projects, labels, and `git branch -r`. Never create a second board
or Project when one already serves this repo. The decisions here are the project host scenario, the branch
model (an integration branch plus `main`, or `main` alone), the sprint length, and the label set;
`{{skill:grilling}}` says which of those already in place to confirm.

## Apply

- **Host record** — write or update `Project host: <GitHub | GitLab Free | GitLab Premium>` in root
  `AGENTS.md` under **Branches** (in this area's change list).
- **Board, sprint, and estimate** — set up the native resources of the confirmed scenario per
  `{{skill:project-host}}` (GitHub: linked Project with six-option `Status`, `Sprint` iteration, and
  `Estimate` number field; GitLab Premium: native statuses, iterations, epics, weight; GitLab Free: board
  with label `In progress` and sprint milestones). Never improvise with labels what the plan provides
  natively.
- **Labels** — `epic` (when used by the scenario), one per commit change type (`feat`, `fix`, `chore`,
  `docs`, …), `security-debt`, `tech-debt`, `requirement-change`, and one `area:<module>` per module in
  Architecture. Reuse what exists and create only what was agreed.
- **Branches** — create the integration branch from `main` if missing, and push it.

Report any host workflow settings the API cannot edit (per `{{skill:project-host}}`).

## Validate

Confirm via `{{skill:project-host}}` that the board, sprint setup, agreed labels, and remote integration
branch are in place, and that root `AGENTS.md` records `Project host: <scenario>`. Commit only if root
`AGENTS.md` changed.
