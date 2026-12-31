# Close the sprint

1. Check for stale board cards (merges made on the site) and the execution order, and fix them via
   `{{skill:project-host}}`. List the sprint's items from the host: done — Staging or Done (on GitLab with an
   integration branch, read Staging from MRs already merged into it) — and not done. An item in Staging is
   done for the sprint; the release closes it.
2. For each item not done: why, and whether it carries over to the next sprint or returns to Backlog —
   I decide.
3. Write the dated result into `docs/product/roadmap/sprints/sprint-NN.md`. On scenarios with native product
   milestones, close the host milestone once every issue in it is closed; on GitLab Free, close the sprint
   milestone.
4. Measure the estimates. Sum the points planned, delivered, and carried. For each item, propose its
   actual size in points from its diff and its days in progress, and I confirm it. Each item whose actual
   size is more than half over or under its estimate gets one line with its cause: scope grew, a
   dependency, underestimated, or overestimated. Append the sprint's row and those lines to
   `docs/product/roadmap/estimation.md`, with the average of the last three sprints recomputed.
5. Run `tightship docs check`, and read each doc under `docs/system/` against the code its `covers` lists:
   does it still hold? Each finding, and each doc that no longer holds, is proposed as an item of the next
   sprint, to be realigned by `{{command:docs}}` with its group; it becomes one at my word.
6. A requirement or architecture change the sprint revealed → report it here, naming
   `{{command:requirements}}` for the user to run, or the ADR to write.
7. Then run `plan` for the next sprint.
