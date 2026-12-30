for %%I in ("%~dp0..") do set "PLUGIN_DIR=%%~fI"
if not defined TIGHTSHIP_ROOT set "TIGHTSHIP_ROOT=%PLUGIN_DIR%"
if not defined TIGHTSHIP_DATA (
  if defined CODEX_HOME (
    set "TIGHTSHIP_DATA=%CODEX_HOME%\tightship"
  ) else (
    set "TIGHTSHIP_DATA={{path:home}}\tightship"
  )
)
if not defined TIGHTSHIP_MANIFEST set "TIGHTSHIP_MANIFEST=%TIGHTSHIP_ROOT%\.codex-plugin\plugin.json"
if not defined TIGHTSHIP_HARNESS set "TIGHTSHIP_HARNESS=codex"
