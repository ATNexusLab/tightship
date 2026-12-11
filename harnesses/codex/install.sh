CODEX_SHA256=""
TIGHTSHIP_CODEX_HOME="${CODEX_HOME:-{{path:home}}}"

check_codex() {
  if [ -z "$FROM_DIR" ] && [ -z "$RELEASE_TAG" ]; then
    fail "this install.sh belongs to no release; run $REPOSITORY/releases/latest/download/install.sh, or pass --from-dir <folder>"
  fi
}

read_options_codex() {
  _options="$TIGHTSHIP_CODEX_HOME/tightship/options.toml"
  [ -f "$_options" ] || return 0
  for _option in contract memory status_line auto_update subscription_billing; do
    _value=$(sed -nE "s/^[[:space:]]*${_option}[[:space:]]*=[[:space:]]*(true|false)[[:space:]]*(#.*)?$/\1/p" "$_options")
    case "$_option:$_value" in
      contract:true|contract:false) existing_contract=$_value ;;
      memory:true|memory:false) existing_memory=$_value ;;
      status_line:true|status_line:false) existing_status_line=$_value ;;
      auto_update:true|auto_update:false) existing_auto_update=$_value ;;
      subscription_billing:true|subscription_billing:false) existing_subscription_billing=$_value ;;
    esac
  done
  _vault=$(sed -nE 's/^[[:space:]]*vault_folder[[:space:]]*=[[:space:]]*"(([^"\\]|\\.)*)"[[:space:]]*$/\1/p' "$_options" | sed -E 's/\\(["\\])/\1/g')
  [ -z "$_vault" ] || existing_vault_folder=$_vault
}

install_codex() {
  _source="$FROM_DIR"
  if [ -z "$_source" ]; then
    _zip="$WORK_DIR/tightship-codex.zip"
    _url="$REPOSITORY/releases/download/$RELEASE_TAG/tightship-codex.zip"
    step "Downloading tightship-codex.zip $RELEASE_TAG" download_file "$_url" "$_zip"
    _checksum=$(sha256_of "$_zip") || exit 1
    if ! run_step "Checking the sha256 of tightship-codex.zip" [ "$_checksum" = "$CODEX_SHA256" ]; then
      fail "tightship-codex.zip has sha256 $_checksum; $RELEASE_TAG published $CODEX_SHA256"
    fi
    _source="$WORK_DIR/codex"
    step "Extracting tightship-codex.zip" unzip -q "$_zip" -d "$_source"
  fi

  set -- install-local "$_source" "$TIGHTSHIP_CODEX_HOME" --contract "$CONTRACT" \
    --memory "$MEMORY" --status-line "$STATUS_LINE" --auto-update "$AUTO_UPDATE" \
    --subscription-billing "$SUBSCRIPTION_BILLING" "--vault-folder=$VAULT_FOLDER"
  if [ "$INIT_VAULT" = "true" ] && [ -n "$expanded_vault" ]; then
    set -- "$@" "--init-vault=$expanded_vault"
  fi
  case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*)
      step "Installing tightship for {{install:label}}" "$_source/bin/windows-x64/tightship.exe" "$@" ;;
    *) step "Installing tightship for {{install:label}}" sh "$_source/bin/tightship" "$@" ;;
  esac
  printf '%s\n' "|  Review the Tightship session hook in Codex with /hooks."
  installed_in "{{install:label}}" "$TIGHTSHIP_CODEX_HOME/tightship"
}
