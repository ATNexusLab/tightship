ANTIGRAVITY_CLI_SHA256=""
ANTIGRAVITY_CLI_DATA="${TIGHTSHIP_DATA:-${PLUGIN_DATA:-{{path:data}}}}"

check_antigravity_cli() {
  if [ -z "$FROM_DIR" ] && [ -z "$RELEASE_TAG" ]; then
    fail "this install.sh belongs to no release; run $REPOSITORY/releases/latest/download/install.sh, or pass --from-dir <folder>"
  fi
}

read_options_antigravity_cli() {
  _options="$ANTIGRAVITY_CLI_DATA/options.toml"
  [ -f "$_options" ] || return 0
  existing_contract=$(grep -E '^[[:space:]]*contract[[:space:]]*=' "$_options" | sed -E 's/^[[:space:]]*contract[[:space:]]*=[[:space:]]*//' | tr -d '"'\'' ' | tr '[:upper:]' '[:lower:]' || true)
  existing_memory=$(grep -E '^[[:space:]]*memory[[:space:]]*=' "$_options" | sed -E 's/^[[:space:]]*memory[[:space:]]*=[[:space:]]*//' | tr -d '"'\'' ' | tr '[:upper:]' '[:lower:]' || true)
  existing_status_line=$(grep -E '^[[:space:]]*status_line[[:space:]]*=' "$_options" | sed -E 's/^[[:space:]]*status_line[[:space:]]*=[[:space:]]*//' | tr -d '"'\'' ' | tr '[:upper:]' '[:lower:]' || true)
  existing_auto_update=$(grep -E '^[[:space:]]*auto_update[[:space:]]*=' "$_options" | sed -E 's/^[[:space:]]*auto_update[[:space:]]*=[[:space:]]*//' | tr -d '"'\'' ' | tr '[:upper:]' '[:lower:]' || true)
  existing_subscription_billing=$(grep -E '^[[:space:]]*subscription_billing[[:space:]]*=' "$_options" | sed -E 's/^[[:space:]]*subscription_billing[[:space:]]*=[[:space:]]*//' | tr -d '"'\'' ' | tr '[:upper:]' '[:lower:]' || true)
  existing_vault_folder=$(grep -E '^[[:space:]]*vault_folder[[:space:]]*=' "$_options" | sed -E 's/^[[:space:]]*vault_folder[[:space:]]*=[[:space:]]*//' | sed -E -e 's/^[[:space:]]*"((\\.|[^"\\])*)"[[:space:]]*$/\1/' -e 's/\\(.)/\1/g' || true)
}

install_antigravity_cli() {
  source_dir=""
  if [ -n "$FROM_DIR" ]; then
    source_dir="$FROM_DIR"
  else
    download_dir="$WORK_DIR/antigravity-cli"
    mkdir -p "$download_dir"
    zip_dest="$download_dir/tightship-antigravity-cli.zip"
    download_url="$REPOSITORY/releases/download/$RELEASE_TAG/tightship-antigravity-cli.zip"
    if ! run_step "Downloading tightship-antigravity-cli.zip $RELEASE_TAG" download_file "$download_url" "$zip_dest"; then
      fail "failed to download tightship-antigravity-cli.zip from $download_url" \
        "if you are running in a local repository clone, run cargo xtask build and pass --from-dir dist/antigravity-cli"
    fi
    zip_sha256=$(sha256_of "$zip_dest") || exit 1
    if ! run_step "Checking the sha256 of tightship-antigravity-cli.zip" [ "$zip_sha256" = "$ANTIGRAVITY_CLI_SHA256" ]; then
      fail "tightship-antigravity-cli.zip has sha256 $zip_sha256; $RELEASE_TAG published $ANTIGRAVITY_CLI_SHA256"
    fi
    unzip -q "$zip_dest" -d "$download_dir/extracted"
    source_dir="$download_dir/extracted"
  fi

  step "Installing tightship for {{install:label}}" agy plugin install "$source_dir"
  plugin_target="{{path:plugins}}/tightship"
  if [ -f "$plugin_target/hooks.windows.json" ]; then
    case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*) mv -f "$plugin_target/hooks.windows.json" "$plugin_target/hooks.json" ;;
    *) rm -f "$plugin_target/hooks.windows.json" ;;
    esac
  fi

  mkdir -p "$ANTIGRAVITY_CLI_DATA"
  {
    printf "contract = %s\n" "$CONTRACT"
    printf "memory = %s\n" "$MEMORY"
    printf "status_line = %s\n" "$STATUS_LINE"
    printf "auto_update = %s\n" "$AUTO_UPDATE"
    printf "subscription_billing = %s\n" "$SUBSCRIPTION_BILLING"
    if [ -n "$VAULT_FOLDER" ]; then
      printf "vault_folder = \"%s\"\n" "$(printf '%s' "$VAULT_FOLDER" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')"
    fi
  } > "$ANTIGRAVITY_CLI_DATA/options.toml"

  export TIGHTSHIP_DATA="$ANTIGRAVITY_CLI_DATA"
  step "Removing the plugins tightship replaces" "$plugin_target/bin/tightship" hook clean
  step "Applying the status line option" "$plugin_target/bin/tightship" hook status-line

  if [ "$INIT_VAULT" = "true" ] && [ -n "$VAULT_FOLDER" ] && [ ! -d "$expanded_vault" ]; then
    step "Creating the vault at $expanded_vault" "$plugin_target/bin/tightship" vault init "$expanded_vault"
  fi
  installed_in "{{install:label}}" "$plugin_target"
}
