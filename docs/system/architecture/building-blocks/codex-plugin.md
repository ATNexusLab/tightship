---
covers:
  - plugin/harnesses/codex/**
  - crates/xtask/src/build/harnesses/codex.rs
  - crates/tightship/src/install/**
  - crates/tightship/src/verifier/**
---

# Codex plugin

**Lives in:** `dist/codex/`, generated and ignored by git · **Milestone:** M4, epic #142

The `tightship` plugin as Codex loads it: `.codex-plugin/plugin.json`, `skills/<name>/` (skills, commands
as skills, `contract`, and `adversarial-verifier`), `contract/`, `terminal-displays.toml`, `verifier.toml`,
and `bin/`. Codex discovers commands and skills under `$tightship:<name>`.

A command only the adopter starts also gets `skills/<name>/agents/openai.yaml` with
`policy.allow_implicit_invocation: false`, so Codex does not pick it by itself and the adopter still calls it
with `$` ([Codex docs](https://learn.chatgpt.com/docs/build-skills), #224).

The installer verifies `tightship-codex.zip`, unpacks it into a versioned release store under
`${CODEX_HOME}/tightship/releases/<version>/`, registers a local marketplace in `${CODEX_HOME}/tightship/`,
enables `tightship@tightship` through `codex plugin add`, and registers two user-level hooks (session start
and session end) that the adopter reviews in `/hooks` or **Settings → Hooks**.

[Options](../concepts/options.md) live in `${CODEX_HOME}/tightship/options.toml`, read by the hooks and
the skill launchers. The session-start hook sends the [contract](../concepts/contract.md), the scoped
[memory](../concepts/memory.md) context, and the compaction checkpoint once trusted; the session-end hook
releases the session's claim on the installed version. With `status_line` on, tightship configures Codex's
native CLI footer and terminal title from `terminal-displays.toml` and restores prior values when turned off.

Because Codex has no read-only subagent with its own tool list, `$tightship:adversarial-verifier` invokes
`tightship verifier`, which starts an independent ephemeral Codex session with networking disabled and
writes confined to a private copy of the repository.

With `auto_update` on, a background check verifies and stages a newer release; the first eligible session
start activates it once prior sessions release the active version, keeping the previous version available
until then.

Codex has two [overrides](../concepts/overrides.md), each adding one section (#227). Both answer what Codex did
with `gpt-6.3-astra` in December 2026. `closeout` asks for its block in the final message, because Codex
summarized the closeout in prose in 5 of 5 runs. `grilling` gives every option a line for what it costs,
because Codex left the cost out of 14 of 15 options.

**It never** gets edited. Every change goes to the canonical content or to `plugin/harnesses/codex/`, then
through the build.

**To install it:** follow `docs/guides/install/codex/`.
