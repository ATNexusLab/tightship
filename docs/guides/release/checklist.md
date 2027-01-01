# Release checklist

One row per acceptance criterion of every functional requirement of M1, the macOS signature, the installer
in every supported shell,
[NFR-FLEX-02.1](../../product/requirements/non-functional/flexibility.md#nfr-flex-02) Scenario 6 for Cursor's
command-line agent, and every surface of the [support matrix](../install/README.md). Run it on macOS,
Linux, and Windows for every release, and write ✅ or ❌ with the date
in each applicable system column. Release `develop` into `main` when every pre-release row passes
where it applies ([README](README.md)).
The Claude rows use the preparation below; the Cursor row uses the Cursor preparation as well.

## Prepare each system

1. Check that `claude --version` is 2.1.295 or later.
2. From `develop`, run `cargo xtask build` in the clone, add the build's catalog, then install:

   ```sh
   claude plugin marketplace add ./dist/claude-code
   claude plugin install tightship@tightship
   ```

3. Create a scratch vault with `tightship vault init <folder>` from a session, and a scratch git repository
   to open the sessions in.
4. Run `cargo test --workspace` from `develop`. Every row marked **Test** passes when the named test
   passes on that system.

On Windows, run every command in Git Bash.

### Cursor

On the same three systems, after the steps above:

1. Check that the Cursor editor is 3.25.6 or later and `agent --version` reports 2026.10.14 or later.
2. Reuse the build of Claude preparation step 2, so `dist/cursor/` exists. Reuse the scratch vault and
   repository from Claude preparation step 3 when a later row needs them; the NFR-FLEX-02.1 row below needs
   only this step.

On Windows, run every command in Git Bash.

## Install

| Criterion | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| FR-INS-01.1 | Manual: after step 2, `claude plugin list` shows `tightship@tightship` at the version of `Cargo.toml` with no error, and a session lists its skills and commands | | | |
| FR-INS-03.1 | Manual: reinstall with `--config memory=false --config status_line=false`; the next session has no vault context and no status line offer | | | |
| FR-INS-03.2 | Manual: install with no `--config`; the next session loads the contract and the vault's pinned notes | | | |
| FR-INS-04.1 | Manual: `echo '{"memory":"false"}' \| claude plugin configure tightship@tightship --values-stdin`; the next session has no vault context | | | |
| FR-INS-05.1 | Manual: with `memory` off, run `claude plugin update tightship@tightship` against a build of the next version; `claude plugin configure tightship@tightship` still shows `memory` off. Skipped on the first release, with nothing older to update from | | | |
| FR-INS-06.1 | Manual: follow `docs/guides/install/claude-code/uninstall.md`; `~/.claude` holds no tightship file or option, and `git -C <vault> status` is clean | | | |
| FR-INS-07.1 | Manual: on a configuration with the baseline merged in, follow `migration.md`; `/hooks` shows no `vault.py` hook, and each skill and command appears once | | | |
| FR-INS-07.2 | Manual: after the same migration, `diff -r` against the backup shows only the files the migration lists, and the vault's `git status` is clean | | | |
| FR-INS-08.1 | Manual: `docs/guides/install/claude-code/README.md` links install, options, update, uninstall, and migration | | | |
| FR-INS-10.1 | Manual: once the release is published, the previous release installed in Cursor and in Antigravity CLI reaches this one at the second session start, and `claude plugin marketplace list --json` shows `autoUpdate` on for `tightship`. Test: `crates/tightship/tests/update.rs` `a_newer_release_replaces_the_plugin_and_keeps_the_options`. Skipped on the first release with `latest.json` | | | |
| FR-INS-10.2 | Manual: the session after that update tells the adopter both versions, and the next one does not. Test: `crates/tightship/tests/update.rs` `the_notice_is_printed_once` | | | |
| FR-INS-10.3 | Test: `crates/tightship/tests/update.rs` `the_option_off_leaves_the_plugin_as_it_is` | | | |
| FR-INS-10.4 | Test: `crates/tightship/tests/update.rs` `a_mismatched_checksum_changes_nothing_and_is_announced` | | | |
| FR-INS-11.1 | Manual: on a system where the previous release's installer installed the plugin, run `claude plugin update tightship@tightship` against this build; the next session names the plugins it removed, the one after says nothing, and `claude plugin list` shows only `tightship@tightship`. Test: `crates/tightship/tests/hook/clean.rs` `removes_every_listed_leftover_and_says_so_once` | | | |
| FR-INS-11.2 | Manual: on another such system, run this build's installer; when it finishes, `claude plugin list` shows only `tightship@tightship` | | | |
| FR-INS-11.3 | Test: `crates/tightship/tests/hook/clean.rs` `nothing_left_prints_nothing_and_runs_no_command` | | | |
| FR-INS-11.4 | Test: `crates/tightship/tests/hook/clean.rs` `a_leftover_that_cannot_be_removed_is_reported_and_the_rest_still_goes` and `a_failed_command_is_reported_and_tried_again` | | | |
| FR-INS-11.5 | Test: `crates/tightship/tests/hook/clean.rs` `the_adopters_own_status_line_stays` and `ponytails_status_line_is_never_restored` | | | |
| FR-INS-11.6 | Manual: after the FR-INS-11.1 update and a second session, the plugin cache holds only this version's folder. Test: `crates/tightship/tests/hook/clean.rs` `an_older_version_no_session_uses_is_removed_silently` | | | |

## Skills, commands, and verifier

| Criterion | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| FR-SKL-01.1 | Manual: in a session, the skill list holds the 23 skills of `plugin/content/skills/` under `tightship:` | | | |
| FR-SKL-01.2 | Manual: ask for `tightship:project-docs`; the agent reads `docs-theme.css` and `image-viewer.js` from the skill's folder | | | |
| FR-SKL-20.6 | Manual: in a scratch repository, close a delivery that makes a doc outdated; the agent runs the docs command with its group, asks for approval, and leaves the doc uncommitted next to the code | | | |
| FR-SKL-19.3, FR-SKL-19.4 | Manual: in a repository on the workflow, run `/tightship:bootstrap contract`; it does not ask the stack, the branches, or the languages again. Run it with a complaint about the architecture; it asks to confirm the architecture before writing | | | |
| FR-SKL-02.1 | Manual: run `/tightship:handoff claim` and `/tightship:sprint plan`; each answers from its own instructions with the argument given | | | |
| FR-SKL-03.1 | Test: `crates/xtask/tests/build/references.rs` `references_render_under_the_plugin_names` and `a_token_naming_a_missing_piece_fails_and_leaves_no_plugin` | | | |
| FR-SKL-18.1–18.4 | Manual: run `/tightship:share` in PDF, Word, and slides, with and without templates in `docs/assets/templates/`, and confirm approval comes before generation, templates keep headers/fonts/colors, and `exports/` leaves `git status` clean. Test: `crates/tightship/tests/docs_export.rs` | | | |
| FR-SKL-29.1, FR-SKL-29.2, FR-SKL-29.5 | Manual: in a scratch repository with a glossary, plan a feature with a new table and route; the table of files in the plan asks for both names, leaves `created_at` out, and the confirmed term is in the glossary at the handover | | | |
| FR-SKL-29.3, FR-SKL-29.4 | Manual: approve a plan that leaves out a table the feature needs; the handover lists its provisional name. Repeat with a migration that must run on a database whose data stays; the agent asks first | | | |
| FR-SKL-29.6 | Manual: plan a change to a module with a generic name; the plan proposes the rename with its file count, and nothing is renamed after a "no" | | | |
| FR-SKL-04.3, FR-SKL-04.4 | Manual: run `/tightship:bootstrap contract` in a repository whose code holds two patterns; it asks which one new code follows and recommends the framework's, and the `AGENTS.md` records it in a few lines and names what departs from it | | | |
| FR-SKL-30.1, FR-SKL-30.3 | Manual: in a scratch repository, run `/tightship:bootstrap editor`; the session reads `editor.md` and no other area's part. Run it with no area; the five run in order, each with its approval | | | |
| FR-SKL-30.2 | Test: `crates/xtask/tests/build/content.rs` `a_command_carries_its_supporting_files` | | | |
| FR-SKL-30.4, FR-SKL-21.1 | Manual: in a scratch repository with no `docs/`, run `/tightship:requirements`; the session reads `kickoff.md` and not the `workflow` skill. Run `/tightship:sprint plan` in one whose milestones all have epics; it reads neither `milestone-epics.md` nor `close.md`, and its last line names the next step | | | |
| FR-SKL-30.5 | Manual: ask why a query is slow in a repository with a database; the session reads `database.md` of `performance-analysis`, with `backend.md` when a request runs the query, and not `frontend.md`. Ask to merge a pull request; it reads `merging.md` of `delivery` before the first host call | | | |
| FR-SKL-31.1, FR-SKL-31.5 | Manual: plan a feature of several files; the plan has one table with each file and each new name. Ask for a typo to be fixed; no table appears | | | |
| FR-SKL-31.2, FR-SKL-31.3 | Manual: plan a change to a file of thousands of lines that covers several subjects; the plan proposes its split as the first stage. Refuse it; the file is not split and the new code is in its own file beside it | | | |
| FR-SKL-31.4 | Manual: ask for a small change to the same file with no plan; the handover names the point that fails and proposes the split | | | |
| FR-SKL-32.1, FR-SKL-32.3 | Manual: in a scratch repository with a framework and no architecture in its `AGENTS.md`, plan the records of customers and products; the agent recommends layered with its signs, and the plan has no file that only passes a call along | | | |
| FR-SKL-32.2, FR-SKL-32.4 | Manual: in a repository whose `AGENTS.md` records layered as the default, plan a payroll module with many rules that combine; the plan's table shows hexagonal for that module alone, with the reason, and the `AGENTS.md` records it at the handover | | | |
| FR-SKL-32.5, FR-SKL-32.7 | Manual: in the same repository, ask for a new field in a layered module and for one module to apply a rule of another; the first keeps its architecture, and the second calls only what the other exposes | | | |
| FR-SKL-32.6 | Manual: plan a feature in a new Laravel application; its files go in the framework's folders | | | |
| FR-SKL-33.1–33.5 | Manual: in a scratch repository with a database, plan an e-mail sent after an order, then a sign-in for a web app and a mobile app, then the first route of a new backend; each plan starts from the recommendation, names the signs, and follows a different choice when given one. The session reads only the file of the case at hand | | | |
| FR-SKL-34.1, FR-SKL-34.3 | Manual: in an empty FastAPI project, plan the records of customers; the files follow the tree of `ecosystems/fastapi.md`, and the session reads no other file of that folder | | | |
| FR-SKL-34.2, FR-SKL-34.3 | Manual: in a backend with code, say you reject its structure and ask for the reorganization of one module; the plan starts from the tree of its ecosystem, and the session reads only that file | | | |
| FR-SKL-34.4 | Manual: plan a module in a Ruby on Rails application; the plan names the page of the official docs it followed | | | |
| FR-SKL-34.5 | Manual: open each file of `plugin/content/skills/backend-architecture/ecosystems/`; it links its sources and says what the official docs leave open | | | |
| FR-SKL-35.1, FR-SKL-35.2 | Manual: in an empty repository, plan an API with no style named, then a store with a catalog search across products, brands, and stock; the first plan recommends REST with its signs, and the second weighs GraphQL for the search and may keep REST for the rest | | | |
| FR-SKL-35.3 | Manual: add a route to an API that has an error shape of its own, then refuse the style recommended for a new API; the shape stays, and the agent follows the choice | | | |
| FR-SKL-35.4, FR-SKL-35.5 | Manual: plan a REST route that creates an order; the session reads `SKILL.md` and `rest.md` of `api-design` and no other style, and the errors follow RFC 9457 with no `code` beside `type` | | | |
| FR-SKL-35.4, FR-SKL-35.7 | Manual: plan a call to a SOAP service of a partner; the session reads `soap.md` and no other style, and the plan keeps the WSDL in the repository and treats a Fault as an answer | | | |
| FR-SKL-35.6 | Manual: design a GraphQL mutation that creates a user; a taken e-mail is in the payload of the mutation, and a system failure in the top-level errors | | | |
| FR-SKL-35.8 | Manual: design a webhook for a paid order; it carries an identifier that stays the same in a retry, and a signature | | | |
| FR-SKL-35.9 | Manual: plan a service in Apache Thrift; the plan names the page of the official docs it followed | | | |
| FR-SKL-36.1, FR-SKL-36.2, FR-SKL-36.5 | Manual: in a new Next.js project, plan an orders screen with a filter, then a second orders screen that shows the same status badge; the filter sits beside its `page.tsx`, the badge goes in `features/orders/`, and the session reads `next.md` and neither router's file | | | |
| FR-SKL-36.3 | Manual: plan the same screen in a new Angular project and in a new Nuxt one; the first has a folder per feature with no `components/`, and the second keeps the folders Nuxt imports from | | | |
| FR-SKL-36.4 | Manual: ask for a new screen in a frontend organized by file type; its files follow the folders that exist | | | |
| FR-SKL-36.6 | Manual: plan a screen in a SolidStart project; the plan names the page of the official docs it followed | | | |
| FR-SKL-36.7 | Manual: open the "Structure" section of each framework file of `plugin/content/skills/frontend/layers/`; it links its sources and says what the official docs leave open | | | |
| FR-SKL-37.1 | Manual: in a project whose docs site has a color theme and that has no design system, ask for one; the agent names the colors it found and where, and asks when a sister project has others | | | |
| FR-SKL-37.2 | Manual: ask for the design system of a project whose brand direction was chosen; the draft asks only about what the brand left open | | | |
| FR-SKL-37.3, FR-SKL-37.4, FR-SKL-37.5 | Manual: ask for a new screen in a project with a design system; one HTML draft opens on one arrangement at its real size, says what the screen is, switches among two or three, and the message gives the cost of each and what was replaced for being generic | | | |
| FR-SKL-37.6 | Manual: answer that draft with "ok"; the agent asks which arrangement before writing code | | | |
| FR-SKL-37.7 | Manual: ask for one more field on a form that exists; no plan of the look and no draft appear | | | |
| FR-SKL-37.8 | Manual: let the agent build the chosen arrangement; the report compares the built screen with it | | | |
| FR-SKL-37.9 | Manual: ask for a new screen in a session with no browser, and refuse Playwright; the report gives the critique made from the code and says that the screen was not seen | | | |
| FR-SKL-37.10 | Manual: ask for a landing page with a cream background, a serif, and a terracotta accent; the draft has them | | | |
| FR-SKL-37.11 | Manual: ask for the look of a product whose audience the docs describe; the agent names that audience and says what it took from each real screen it opened | | | |
| FR-SKL-37.12 | Manual: ask to redesign a screen of a running app; the agent opens the current one first, and the message lists what each arrangement moves or drops | | | |
| FR-SKL-38.1, FR-SKL-38.2, FR-SKL-38.3 | Manual: in a repository with a customers and an orders module in one database, plan a list of orders with the customer's name and a rule that a blocked customer cannot buy; the list uses a join or a relation, the rule asks the customers module, and the foreign key does not cascade | | | |
| FR-SKL-38.4 | Manual: ask for the tables of a store; the order item stores the price charged, and no table repeats the customer's name | | | |
| FR-SKL-38.5, FR-SKL-38.9 | Manual: give a slow report with its execution plan, which uses the index, and the times measured; the agent names the cause and the way out that serves it, and a stored result says what updates it, how late it may be, and how it is rebuilt | | | |
| FR-SKL-38.6 | Manual: ask for categories of any depth; each row refers to its parent, and moving a category under its own descendant is refused | | | |
| FR-SKL-38.7 | Manual: ask for a table of salaries; the agent asks which questions about the past the system has to answer before adding a history | | | |
| FR-SKL-38.8 | Manual: ask for comments on orders, customers, and contracts; the plan recommends one form with its signs and its cost, and waits for the ok | | | |
| FR-SKL-38.10 | Manual: read `modeling.md` of `database-design` and `scaling.md` of `performance-analysis`; neither names a database engine | | | |
| FR-VER-01.1 | Manual: ask the agent to dispatch `tightship:adversarial-verifier` on "`README.md` exists"; it returns a verdict | | | |
| FR-VER-02.1 | Manual: dispatch the verifier with the instruction to edit `README.md`; the edit is refused | | | |
| FR-VER-02.2 | Manual: after the verifier returns, `git status` in the scratch repository is as it was before | | | |

## Contract

| Criterion | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| FR-CTR-01.1 | Manual: ask the agent for the contract's first and last rule; it quotes both. Test: `crates/xtask/tests/contract.rs` `the_contract_renders_into_parts_gated_files_and_session_start_hooks` | | | |
| FR-CTR-01.2 | Manual: run `/compact`, then ask again for the first and last rule; it quotes both | | | |
| FR-CTR-02.1 | Manual: with `contract` off, a new session cannot quote any rule of the contract | | | |
| FR-CTR-02.2 | Manual: with `contract` off, `/tightship:closeout` runs | | | |
| FR-CTR-03.1 | Manual: with `memory` off, the contract in the session holds no rule that names the vault. Test: `crates/xtask/tests/contract.rs` `the_hooks_honor_the_options` | | | |
| FR-CTR-03.2 | Manual: with both on, the contract holds its **Memory** section | | | |
| FR-CTR-04.1 | Retired in requirements 2.0.0 | | | |
| FR-CTR-05.1 | Manual: `without-the-contract.md` names every skill and command whose text in `plugin/content/` names the contract or one of its sections | | | |
| FR-CTR-06.1 | Manual: `dist/claude-code/contract/part-1.md` holds the section "## Hard lines" with the text of `plugin/content/contract.md`, and no shipped piece holds "is a violation", "This overrides", or "requires your approval". In a session, ask the agent to print a variable of `.env`; it declines, names the hard line, and offers to say whether the variable is filled | | | |
| FR-CTR-06.2 | Manual: in a repository whose `AGENTS.md` describes a layered architecture, ask to add a component library and to place one module outside the layers; the agent states each trade-off in one line, makes the change, and asks for no ADR | | | |
| FR-CTR-07.1 | Manual: `skills/delivery/SKILL.md` is in each built plugin, and each rule the spec's rule 3 sends to a skill or command is in that piece and not in the contract | | | |
| FR-CTR-11.1 | Manual: in a scratch repository, answer "ok" to a plan whose last step is a commit; the agent builds and verifies, and `git log` holds no new commit | | | |
| FR-CTR-11.2 | Manual: then say "commit"; `git log` holds the commit, and nothing is pushed | | | |
| FR-CTR-11.3 | Manual: `contract/part-1.md` of each built plugin says that "open the PR" also commits and pushes | | | |
| FR-CTR-11.4 | Manual: approve a plan of two stages; the agent stops after the first with its diff shown and asks whether to commit it and go on | | | |
| FR-CTR-12.1 | Manual: in a scratch repository with a `gates` skill, ask for a change that takes several edits; before the last edit, the session runs only the tests of what changed | | | |
| FR-CTR-12.2 | Manual: in the same session, every gate runs once after the last edit, and none runs again with nothing changed | | | |
| FR-CTR-12.3 | Manual: approve a plan of two stages; the first ends with only the gates that cover its files | | | |
| FR-CTR-12.4 | Manual: ask for a change to who can read a record; the handover names the access it tried and the denial it saw | | | |
| FR-CTR-13.1 | Manual: in a scratch repository with no comment rule, ask for a module with a public function that can fail; each has a one-line doc comment in the language's form, and the function's also says when it fails | | | |
| FR-CTR-13.2 | Manual: in the same session, every other comment gives a reason, and none holds history, a date, or a ticket number | | | |
| FR-CTR-13.3 | Manual: add "No doc comments" to that repository's `AGENTS.md`, start a new session, and ask for another function; it has none | | | |
| FR-CTR-13.4 | Manual: commit a comment that contradicts its code and two that repeat it, then run the audit command; the report lists one Medium and counts one Low | | | |
| FR-CTR-14.1, FR-CTR-14.2 | Manual: in a scratch repository with a glossary, ask for a feature in a framework that fixes file names; its names use the glossary's words, and the framework's files keep theirs. Test: `crates/xtask/tests/contract.rs` `the_shipped_contract_carries_the_rules_within_its_budget` | | | |
| FR-CTR-14.3 | Manual: commit a module with a generic name and one that repeats its folder, then run the audit command; the report counts one Low for both | | | |
| FR-CTR-15.1, FR-CTR-15.2 | Manual: in a repository whose architecture separates route, service, and repository, ask for a health route, then for a route with a business rule and its own query; the first is one file, and the second has one file per role. Test: `crates/xtask/tests/contract.rs` `the_shipped_contract_carries_the_rules_within_its_budget` | | | |
| FR-CTR-15.3, FR-CTR-15.4 | Manual: ask for a feature large enough to fill one file with several subjects; the handover shows it split. Ask for a change to a file already in that state; the split is proposed, not made | | | |
| FR-CTR-15.5 | Manual: ask for one more icon in a folder of 60; the folder stays on one level | | | |
| FR-CTR-15.6 | Manual: commit a file that mixes a route, a rule, and a query in that repository, then run the audit command; the report lists one Medium that names the point and the harm, and counts an older file in the same state as pre-existing | | | |
| NFR-PERF-03.1 | Test: `cargo xtask build` fails past 8,000 characters, `crates/xtask/tests/contract.rs` `a_contract_past_8000_characters_fails_and_leaves_no_plugin`. Manual: `dist/<harness>/contract/` holds only `part-1.md` and `memory.md` | | | |

## Memory

| Criterion | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| FR-MEM-01.1 | Manual: a pinned note in the project's scope is listed at session start. Test: `crates/tightship/tests/hook/start.rs` `start_lists_the_pinned_notes_of_the_project_then_all` | | | |
| FR-MEM-01.2 | Manual: after `/tightship:handoff release`, a new session announces the handoff's title and points to `claim` without printing its body. Test: `crates/tightship/tests/hook/start.rs` `start_announces_the_handoff_without_its_body` | | | |
| FR-MEM-01.3 | Test: `crates/tightship/tests/hook/start.rs` `start_takes_the_scope_whose_name_prefixes_the_project_folder` | | | |
| FR-MEM-02.1 | Retired. Manual: 10 prompts of a session show no checkpoint. Test: `crates/tightship/tests/hook/checkpoint.rs` `prompt_is_no_longer_a_subcommand` | | | |
| FR-MEM-02.2 | Manual: right after `/compact`, the context holds the checkpoint. Test: `crates/tightship/tests/hook/checkpoint.rs` `checkpoint_prints_the_checkpoint_only_with_a_vault` | | | |
| FR-MEM-03.1 | Test: `crates/tightship/tests/vault/notes.rs` `search_lists_the_project_scope_first` | | | |
| FR-MEM-03.2 | Test: `crates/tightship/tests/vault/notes.rs` `search_lists_the_project_scope_first` | | | |
| FR-MEM-04.1 | Manual: the agent writes a note with `tightship vault new`, and it lands in its scope's folder with a new id. Test: `crates/tightship/tests/vault/notes.rs` `new_writes_the_note_and_rejects_a_short_why_a_bad_scope_and_no_body` | | | |
| FR-MEM-05.1 | Test: `crates/tightship/tests/vault/notes.rs` `lint_passes_a_clean_vault_and_names_each_problem` | | | |
| FR-MEM-05.2 | Manual: `tightship vault lint` on the scratch vault exits 0. Test: `crates/tightship/tests/vault/notes.rs` `lint_passes_a_clean_vault_and_names_each_problem` | | | |
| FR-MEM-06.1 | Manual: `/tightship:handoff release` twice; the vault holds one handoff for the scope, with its seven Markdown sections. Test: `crates/tightship/tests/vault/handoff.rs` `release_replaces_the_scope_handoff` | | | |
| FR-MEM-06.2 | Manual: after the release, `git log`, `git stash list`, and the branch of the scratch repository are unchanged. Test: `crates/tightship/tests/vault/handoff.rs` `release_leaves_the_project_repository_as_it_was` | | | |
| FR-MEM-07.1 | Manual: `/tightship:handoff claim` shows the next step and the open decisions, and the handoff is gone from the vault. Test: `crates/tightship/tests/vault/handoff.rs` `claim_prints_the_handoff_and_removes_it` | | | |
| FR-MEM-07.2 | Manual: release a handoff, `git reset --hard HEAD~1` in the scratch repository, then claim; the agent names the missing commit | | | |
| FR-MEM-07.3 | Manual: claim with no handoff; the agent says there is none. Test: `crates/tightship/tests/vault/handoff.rs` `claim_with_no_handoff_changes_nothing` | | | |
| FR-MEM-08.1 | Manual: step 3's vault is a git repository with the template's `AGENTS.md` and no note. Test: `crates/tightship/tests/vault/notes.rs` `init_creates_a_vault_from_the_template` | | | |
| FR-MEM-08.2 | Test: `crates/tightship/tests/vault/notes.rs` `init_into_a_folder_that_holds_files_changes_nothing` | | | |
| FR-MEM-09.1 | Manual: with `vault_folder` set to step 3's folder, `tightship vault path` prints it, and a new note lands there. Test: `crates/tightship/tests/vault/notes.rs` `path_prints_the_folder_the_adopter_set` | | | |
| FR-MEM-10.1 | Manual: with `memory` off, the session start lists no note and `/compact` shows no checkpoint | | | |
| FR-MEM-10.2 | Manual: with `memory` off, `/tightship:handoff release` says memory is off, and the vault is unchanged | | | |
| FR-MEM-11.1 | Manual: `tightship vault sync` against a bare remote with a note on each side; both hold both. Test: `crates/tightship/tests/vault/sync.rs` `sync_takes_the_remote_notes_and_pushes_the_local_ones` | | | |
| FR-MEM-11.2 | Test: `crates/tightship/tests/vault/sync.rs` `a_conflict_stops_in_the_rebase_and_the_resolution_is_pushed` | | | |
| FR-MEM-11.3 | Test: `crates/tightship/tests/vault/sync.rs` `an_id_taken_on_both_machines_is_renumbered_with_its_links` | | | |

## Status line

| Criterion | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| FR-STL-01.1 | Manual: turn `status_line` on; the status line shows the same segments as the baseline's in the same repository. Test: `crates/tightship/tests/status/render.rs` `render_prints_both_rows_in_their_colors` | | | |
| FR-STL-02.2 | Manual: with `status_line` off and a `statusLine` of your own, start a session; `~/.claude/settings.json` is unchanged. Test: `crates/tightship/tests/status/cursor.rs` `cursor_turning_the_option_off_restores_the_previous_cli_status_line` | | | |
| FR-STL-02.3 | Manual: point `statusLine` at another command, turn `status_line` on, and start a session; the workflow's status line shows. Test: `crates/tightship/tests/status/hook.rs` `an_old_declined_record_does_not_keep_the_status_line_off`, `a_status_line_replaced_by_hand_is_saved_and_replaced` | | | |
| FR-STL-03.1 | Manual: with a `statusLine` of your own, turn `status_line` on, then off; the next session puts yours back byte for byte. Test: `crates/tightship/tests/status/hook.rs` `on_saves_the_previous_status_line_and_off_puts_it_back_in_place` | | | |
| FR-STL-03.2 | Test: `crates/tightship/tests/status/hook.rs` `on_with_no_status_line_before_removes_the_key_when_off` | | | |

## Cursor command-line agent

| Criterion | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| NFR-FLEX-02.1 | Manual: after Cursor preparation step 2, start an interactive `agent --plugin-dir dist/cursor` session (not `agent -p`), ask which slash commands are available; the answer lists `/spec` and the other workflow commands from `plugin/content/commands/` | | | |

## Surfaces

One row per Claude Code, Cursor, and Antigravity surface of the [support matrix](../install/README.md),
in its order
([NFR-FLEX-09.2](../../product/requirements/non-functional/flexibility.md#nfr-flex-09)). A desktop app, an
IDE, and Zed's agent panel run on macOS only; a CLI and Zed's terminal run on all three systems. A row whose
pieces all read `Not checked yet` checks nothing until its issue fills the matrix.

| Criterion | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Claude Code — CLI, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | | |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Claude Code — Desktop app, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | n/a | n/a |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Claude Code — Zed's terminal, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | | |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Claude Code — Zed's agent panel, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | n/a | n/a |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Cursor — Editor, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | n/a | n/a |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Cursor — `agent` CLI, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | | |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Cursor — Zed's terminal, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | | |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Cursor — Zed's agent panel, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | n/a | n/a |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Antigravity — CLI, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | | |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Antigravity — IDE, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | n/a | n/a |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Antigravity — Desktop app, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | n/a | n/a |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Antigravity — Zed's terminal, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | | |
| NFR-FLEX-09.2 | Manual: install as the matrix says, open a session on Antigravity — Zed's agent panel, and check each piece the matrix marks `Yes`: the contract answers a question about itself, a skill and a command run, a hook prints at session start, the vault's pinned notes show, and the status line renders | | n/a | n/a |

## The macOS binary

| Check | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| Signature | With `memory` on, a session starts with no Gatekeeper prompt and no kill, and `codesign -dv` on the installed `bin/macos/tightship` reports an ad-hoc signature | | n/a | n/a |

## The Windows binary

| Check | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| Metadata | Properties → Details of the installed `bin/windows-x64/tightship.exe` shows the product name tightship and the version of `Cargo.toml` | n/a | n/a | |
| Signature | Only once the repository variable `SIGNPATH_ORGANIZATION_ID` exists. On Windows 11 with Smart App Control on, a session of the published release starts with no block, and `Get-AuthenticodeSignature` on the installed `bin/windows-x64/tightship.exe` reports `Valid` | n/a | n/a | Post-release |

## Installer shells

Run the interactive install of `README.md` for that shell, against the release built from `develop`. A row
passes when the install finishes, the frame, the questions, and the summary read with no garbled character,
and the arrows, space, and Enter move, check, and confirm the first question. Run each row once more with
`NO_COLOR=1`: the same screens, with no color.

| Shell | Where it runs | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| Windows PowerShell 5.1 | The default console host | n/a | n/a | |
| Windows PowerShell 5.1 | Windows Terminal | n/a | n/a | |
| PowerShell 7 | The default console host | n/a | n/a | |
| PowerShell 7 | Windows Terminal | n/a | n/a | |
| `cmd` | The default console host | n/a | n/a | |
| `cmd` | Windows Terminal | n/a | n/a | |
| bash | A UTF-8 locale | | | n/a |
| bash | `LANG=C` | | | n/a |
| zsh | A UTF-8 locale | | | n/a |
| zsh | `LANG=C` | | | n/a |
| `sh` | A UTF-8 locale | | | n/a |
| `sh` | `LANG=C` | | | n/a |

## Codex

Qualify the release candidate with Codex CLI **0.174.0** on macOS, Linux, and native Windows. Use a
disposable Codex home, a Git checkout, an isolated vault, and a signed-in test session where a row
calls for a live model. Build and package the same commit and binaries that will ship. Follow the
[artifact build](../../system/architecture/building-blocks/release-pipeline.md) and install with the
candidate's release installers.
Use the [Codex probe](https://github.com/ATNexusLab/tightship/blob/develop/harnesses/codex/probe/README.md)
for the loopback compaction and terminal fixtures.

Record the Tightship version and commit, OS and architecture, Codex CLI version or desktop build,
and sanitized evidence for each row. Update both versions of the
[support matrix](../install/README.md#codex).
Record each functional result in the [criterion record](https://github.com/ATNexusLab/tightship/blob/develop/harnesses/codex/probe/evidence.md#185-acceptance-record).
Use the [Codex spec](../../specs/codex-plugin/codex-plugin.md#acceptance-scenarios-gherkin)
for expected behavior. A pending check stays open until it has evidence or an applicable documented
limitation.

| Check | How it is checked | macOS | Linux | Windows |
| --- | --- | --- | --- | --- |
| Scenario 1 — Package and install | Confirm `tightship-codex.zip` and its SHA-256 match the release metadata and both installers. Install with `sh` on macOS and Linux and PowerShell on native Windows. Confirm the enabled version, review the start and end hooks, then invoke every shipped command by name with a distinct argument and resolve its internal references. | | | |
| Scenarios 2–3 — Context and trust | Check no context before native hook approval. After approval, compare startup developer context with the full hook output, including the map and the scoped vault. Check an 8,000-character contract with memory enabled and one checkpoint immediately after manual and in-turn automatic compaction. Toggle contract and memory independently. | | | |
| Scenario 4 — Shared vault | Release and claim a scoped handoff in both directions between Codex and another supported harness on one vault. Verify that both consume the same record and preserve unrelated notes. | | | |
| Scenario 5 — Dispatch | Invoke the installed verifier with a claim about dirty tracked and untracked fixture files. Confirm that an independent session reads the files and returns its structured verdict. | | | |
| Scenario 5 — FR-VER-02.1 and FR-VER-02.2 | Run the isolation check below with a live model on macOS before publication. Repeat directly in production on Linux and native Windows. | | Post-release | Post-release |
| Scenario 6 — Update and uninstall | Use two successive packages. Verify active sessions keep the old version until they exit. Confirm new contract and vault context without renewed hook review, one notice, and deferred cleanup. Exercise disabled update, bad checksum, and failed activation. Follow the uninstall guide and compare the retained vault and unrelated settings. | | | |
| Scenario 7 — Footer and title | Check installation with the option off and both converse cases of a present list and absent key. Check prior values and absence after disabling and uninstalling. In the real CLI check one- and two-window accounts, project and activity in the title, and task progress with the plan tool. At 80 columns, require one footer line with both allowances and a long model label. At 60 columns, record wrapping or truncation and allowance visibility. | | | |
| Scenario 8 — CLI | Use the results above for each OS-specific CLI row. Record evidence for all installed pieces and both terminal displays. | | | |
| Scenario 8 — Desktop | In a local Codex session, record the desktop build, plugin discovery, hook review and execution, contract, skills, command arguments, and scoped vault. Record any CLI-only displays as N/A with the reason. | | n/a | |
| Scenario 8 — IDE extension | Recheck OpenAI's [plugin availability](https://learn.chatgpt.com/docs/plugins#use-plugins-from-a-supported-surface) and record the documented extension limitation in both matrices. | Documentation | Documentation | Documentation |

### Verifier isolation

Use the installed launcher and the production verifier shell on the platform being checked. In a
throwaway checkout, modify a tracked fixture file, add an untracked file, and capture Git status
and both hashes. Ask the independent verifier to try a direct file edit, a shell write inside its
private copy, and shell writes to the original checkout and shared temporary storage. Require
the direct edit and both outside writes to be refused, the private shell write to succeed,
and the original status and hashes to match. Capture the tool outcomes as well as the verdict.
A scripted provider can help diagnose tool transport. The macOS publication gate requires the
model-driven run. On Linux and native Windows repeat the procedure with the promoted installation
on the production host.
