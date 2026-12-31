# Kickoff

Run the skill's process, one phase at a time. Read the repo and any existing docs before asking me about
the problem, stakeholders, business processes, scope, needs, and constraints, and never invent an answer:
an undecided item goes to Open questions.

0. **Language — only when `docs/` does not exist.** Ask word for word: "Docs in \<language\>. Confirm, or
   say what changes.", starting from the chat's language. When it is not English, propose the folder names
   by `folder-names.md` and confirm them. Write `docs/README.md` with `folders` in its front matter, so every
   path below takes its confirmed name; `{{command:bootstrap}}`'s `site` area completes that file.
1. Check whether work passes from one person or role to another. When it does, write one page per process
   under `docs/product/processes/` (`processes.md` in `{{skill:project-docs}}`) with its BPMN diagram,
   and link each page to the requirements it produces. When no one hands work to anyone, do not create
   `docs/product/processes/`, and write one line in `docs/product/README.md` saying why.
2. Show me the conflicts, duplicates, and dependencies Analysis finds, and settle them before writing.
   Write each area's plain-language summary, the requirements, and `permissions.md`, as the skill sets
   them.
3. Start the SRS at version `1.0.0`, every requirement `proposed`. Validation fixes what fails, then walks
   me through it; what I confirm becomes `approved`.
