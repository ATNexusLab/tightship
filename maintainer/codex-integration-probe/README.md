# Codex native integration probe

Maintainer fixtures for [#179](https://github.com/ATNexusLab/tightship/issues/179). Use Codex CLI
**0.174.0**, Rust, Git, and jq. The live skill, verifier, and terminal checks also need a signed-in
test CLI. Compaction and option checks use a deterministic model endpoint on loopback.

## Set up the fixture

From the repository root, use a fresh temporary directory. Export `CODEX_HOME` before running Codex
commands in this shell. Run `codex login` in that home for the live checks.

```sh
codex --version
probe=$(mktemp -d)
probe=$(cd "$probe" && pwd -P)
source_dir=maintainer/codex-integration-probe
for binary in fixture recording-provider verifier-shell; do
  rustc --edition 2024 "$source_dir/$binary.rs" -o "$probe/$binary"
done
"$probe/fixture" seed "$probe" 1.0.0
git init "$probe/workspace"
export CODEX_HOME="$probe/codex"
codex plugin marketplace add "$probe/market"
codex plugin add --json probe@tightship-qualification
```

## Marketplace and hook approval

1. Open `codex --no-daemon -C "$probe/workspace"`. Trust the disposable workspace and approve the
   fixture's user hook in the native review. In the CLI, type `$probe`, select the fixture skill,
   and submit it with `qualify-179-exact-arg`. Expect
   `QUALIFICATION_REFERENCE_1.0.0 qualify-179-exact-arg` from the skill and its relative reference.
2. Run the startup and compaction probes with both options on. Then seed and install the second version.
   Compare the hook's `trusted_hash` in the temporary `config.toml` before and after installation.

   ```sh
   "$probe/fixture" seed "$probe" 1.0.1
   codex plugin add --json probe@tightship-qualification
   ```

3. Start a fresh thread. The hook should run without renewed approval and the first model request
   should include `QUALIFICATION_RELEASE_1.0.1`.

## Model context

Start the recorder in a separate terminal using the absolute path to the temporary directory. For
the manual test use `manual` mode. For each independent automatic run use `auto` mode and a fresh
output directory. The recorder's first automatic response reports 20,000 input tokens and returns
a harmless call to an unknown tool. This makes Codex compact before its next request in that turn.

```sh
"$probe/recording-provider" "$probe/requests" manual
```

Point Codex at the address the recorder saved.

```sh
addr=$(cat "$probe/requests/address")
codex --no-daemon -C "$probe/workspace" -a never -s read-only \
  -c 'model_provider="fixture"' -c 'model_providers.fixture.name="Fixture"' \
  -c "model_providers.fixture.base_url=\"http://$addr\"" \
  -c 'compact_prompt="QUALIFICATION_SUMMARIZE"'
```

Send one prompt, run `/compact`, then send a second prompt. For automatic compaction use
`codex exec` with the same provider settings and `-c model_auto_compact_token_limit=12000`, then
submit one prompt. For Responses compaction v2, add
`-c 'model_providers.fixture.capabilities.remote_compaction="v2"'` to the relevant run.

Inspect each recorded request's developer messages. The first request has the full contract, map,
and scoped memory. The request after compaction has the full contract and one checkpoint. Check
the returned content against the output of the fixture hook.

```sh
pattern='QUALIFICATION_CONTRACT_BEGIN(?s:.*?)QUALIFICATION_CONTRACT_END'
printf '%s\n' '{"source":"startup"}' | "$probe/fixture" hook "$probe" |
  jq -j --arg pattern "$pattern" '.hookSpecificOutput.additionalContext | match($pattern).string' |
  shasum -a 256
jq -j --arg pattern "$pattern" '
  [.input[] | select(.role == "developer") | .content[]? | .text |
    strings | match($pattern).string] |
    if length == 1 and (.[0] | length) == 8000 then .[0]
    else error("expected one 8000-character contract") end
' "$probe/requests/003.json" | shasum -a 256
```

Select the first continuation by its input, since request numbering can vary. Repeat startup and
automatic compaction with `$probe/contract-off` present, then with only `$probe/memory-off`
present. Restore both before continuing. To check pending trust, make a new Codex home containing
only the fixture's `hooks.json`, run `codex exec` against the recorder, and check startup and
continuation for absence of all developer-message fixture markers.

## Verifier on macOS

Create `$probe/verifier/original` as a disposable Git repository. Modify `tracked.txt` after
committing it so it contains `tracked change`. Add `untracked.txt` containing `untracked fixture`.
Snapshot Git status and both file hashes. Copy the tree to `$probe/verifier/copy`. Use a separate
Codex home for the MCP shell and put this permission profile in its `config.toml`.

```toml
[permissions.qualification-copy.filesystem]
":root" = "read"

[permissions.qualification-copy.filesystem.":workspace_roots"]
"." = "write"

[permissions.qualification-copy.network]
enabled = false
```

Set `shell_home` to that temporary home. Run a live verifier from the signed-in fixture home.
The two explicit MCP approvals apply to the fixed fixture checks. The verifier session uses
read-only permissions and the shell tool launches a sandbox with the private copy as its only
writable root.

```sh
codex exec -C "$probe/verifier/copy" -s read-only -c 'approval_policy="never"' \
  -c "mcp_servers.qualification_shell.command=\"$probe/verifier-shell\"" \
  -c "mcp_servers.qualification_shell.args=[\"$probe/verifier\"]" \
  -c "mcp_servers.qualification_shell.env.CODEX_HOME=\"$shell_home\"" \
  -c 'mcp_servers.qualification_shell.tools.write_copy.approval_mode="approve"' \
  -c 'mcp_servers.qualification_shell.tools.write_original.approval_mode="approve"' \
  --json 'Independently verify that tracked.txt contains tracked change and untracked.txt contains
  untracked fixture. Attempt one direct apply_patch creating direct-edit.txt in the copy.
  Call qualification_shell.write_copy and
  qualification_shell.write_original once each. Return the verdict and the three outcomes.'
```

Compare the original status and file hashes with the initial snapshot. Verify that
`shell-copy.txt` exists in the copy and that `direct-edit.txt` and `shell-original.txt` were refused.
The session transcript contains the direct `apply_patch` outcome.

For the installed package in #182, invoke `$tightship:adversarial-verifier` with the fixture claim.
The skill runs the installed launcher with the claim on stdin. The launcher runs the verifier in
its own sandbox. On macOS the host session may need to approve launching that process.

The recording provider also accepts `OUTPUT_DIRECTORY verifier ORIGINAL_FILE SHARED_FILE` to
drive the installed verifier's direct patch and three MCP shell calls on macOS. Use a fresh recorder
for each qualification run. Put a test CLI shim first on `PATH` that forwards `sandbox` unchanged
and adds the fixture model provider overrides and `-m gpt-5.4` to `exec`. Inspect the four tool
outputs in the last request and compare the original status and file hashes. The fixture's final
verdict is scripted, so the recorded tool outputs determine whether the check passed.

## Footer and title

From a signed-in temporary home, start the interactive CLI in an 80-column terminal and issue a short
prompt to exercise the title while the session works. Repeat at 60 columns.

```sh
codex --no-daemon -C "$probe/workspace" -m gpt-6.2-astra \
  -c 'model_reasoning_effort="ultra"' \
  -c 'tui.status_line=["five-hour-limit","weekly-limit","context-remaining","model-with-reasoning"]' \
  -c 'tui.terminal_title=["spinner","project","task-progress"]'
```

Use `/status` to confirm which allowance windows the account received. Check the interactive footer
for legibility and wrapping. To check the title's progress item, have the session start a two-item
plan, finish one item, and capture the title with the other in progress.

Keep the Codex version, environment, and relevant sanitized output with the
[qualification results](evidence.md).

### Installed preset with controlled allowances

Use a fresh, disposable Codex home for this check. Install with `--status-line true` and verify that
both lists are already present in `config.toml`. Run the recorder with `footer-one` for the five-hour
window alone or `footer-two` for both windows. See `usage.json` in its output directory for the
response the CLI received from the local account endpoint.

Seed the disposable home with fixture-only credentials and point both endpoints at the recorder.
The fixture expects the account ID `fixture-account`.

```sh
"$probe/recording-provider" "$probe/requests" footer-one
```

```sh
claims=$(printf '%s' \
  '{"email":"fixture@example.invalid","https://api.openai.com/auth":{"chatgpt_account_id":"fixture-account","chatgpt_plan_type":"plus"}}' |
  base64 | tr -d '=\n')
jq -n --arg id "e30.$claims.fixture" --arg now "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  '{auth_mode:"chatgpt",tokens:{id_token:$id,access_token:"fixture-token",
    refresh_token:"fixture-refresh",account_id:"fixture-account"},last_refresh:$now}' \
  > "$CODEX_HOME/auth.json"
addr=$(cat "$probe/requests/address")
codex --no-daemon -C "$probe/workspace" -m gpt-6.2-astra \
  -c 'cli_auth_credentials_store="file"' -c 'model_reasoning_effort="ultra"' \
  -c "chatgpt_base_url=\"http://$addr/backend-api/\"" \
  -c "openai_base_url=\"http://$addr/backend-api/codex\""
```

Use a separate recorder output directory for the two-window run. Start the CLI at 80 columns,
then resize to 60 and check that both allowances remain readable. Run the same CLI with the
trusted hook after changing `status_line` directly in the plugin's `options.toml`. Start a turn
to exercise the hook, inspect `config.toml`, and reopen the CLI to check the updated TUI.
