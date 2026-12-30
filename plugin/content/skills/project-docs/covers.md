# What a doc covers

A doc that describes code lists that code in its front matter, as paths or globs from the repository's
root (`*` within one folder, `**` across folders):

```yaml
---
covers: [src/billing/**, src/main.rs]
---
```

Every doc under `system/` except a folder's `README.md` has one, and so does every page under
`presentation/` except `manual/README.md`: it lists the requirements, the architecture pages, or the code
it was written from. A guide that describes code may have one. `tightship docs affected` reads it to name
the docs a diff touches, and `tightship docs check` reports what drifted:

- a link to a file or an anchor that does not exist, in every doc;
- in a doc with `covers`, a path, symbol, or subcommand in a code span that its covered code no longer
  names, and a pattern that matches no file;
- a doc under `system/` or a page of `presentation/` with no `covers`;
- a link in `presentation/` that leaves the folder;
- an entry of `folders`, in `docs/README.md`, that names no path of the structure or nothing under `docs/`
  ([`folder-names.md`](folder-names.md));
- a `TODO`, `FIXME`, or `TBD` outside code, anywhere but `specs/` and `product/roadmap/sprints/`, which are
  history and get only the link check.

It reads `docs/`, and exits 1 on any finding. A finding is fixed in the doc, or in the
code when the doc is the one that is right.
