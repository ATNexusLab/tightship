# The epics of a milestone

- Split the next unplanned milestone of `docs/product/requirements/` into epics. An epic is one
  capability a user can observe, sized to be specced as one `{{command:spec}}`.
- The requirement coverage of `roadmap.md` holds before anything is written: a requirement with no
  epic, or with two, is fixed first.
- Run a `{{skill:grilling}}` session over the split: the epics, their order, and what each covers. Nothing is
  created before it closes.
- On scenarios with native product milestones (GitHub, GitLab Premium), create the milestone `M<N> — <name>`
  on the host if it does not exist. On GitLab Free, milestones serve sprints, so product milestones live only
  in `docs/product/roadmap/`.
- Create each epic on the host via `{{skill:project-host}}` (in Backlog, with its `area:*` label, and the
  product milestone when native). Body:

  ```markdown
  <One sentence: what the user can do when this epic is done.>

  **Covers:** FR-<AREA>-NN, NFR-<CHAR>-NN
  **Spec:** pending — written when the epic enters a sprint.
  ```

- Write `docs/product/roadmap/README.md`: the milestone (with its host link when native), its epics with
  issue/epic numbers, and the requirement coverage table.
