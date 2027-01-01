+++
name = "handoff"
description = "Release this session's work as a handoff, or claim the one waiting — to reset a long session or switch machine, OS, or harness mid-task"
argument-hint = "release | claim"
invocation = "user"
+++

Run the handoff step for this project: {{capability:arguments}}

A handoff is the one vault note that carries a session's state to a fresh session — on this machine (to clear
a heavy context instead of compacting repeatedly) or on another machine, OS, or harness. One per project
scope, replaced on release and removed on claim. `tightship vault handoff` writes and removes it,
`tightship vault sync` carries it across machines, and this command writes its text and checks the
repository.

Memory is `{{option:memory}}` for this plugin. When that reads exactly `false`, tell the user "Memory is off,
so this project has no vault to hand off through. Turn the memory option on and start a new session to use
it." and stop. When the argument is neither `release` nor `claim`, tell the user "Run the handoff command with
`release` or `claim`." and stop.

The project's repository is only read, never changed: no commit, push, stash, or checkout. Its approval
stays with the user.

## release

Read [`release.md`](handoff/release.md) and follow it.

## claim

Read [`claim.md`](handoff/claim.md) and follow it.
