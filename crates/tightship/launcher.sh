#!/bin/sh
system=$(uname -s)
machine=$(uname -m)
case "$system $machine" in
Darwin\ *) platform=macos ;;
Linux\ x86_64) platform=linux-x64 ;;
Linux\ aarch64 | Linux\ arm64) platform=linux-arm64 ;;
MINGW*\ x86_64 | MSYS*\ x86_64 | CYGWIN*\ x86_64) platform=windows-x64 ;;
MINGW*\ aarch64 | MSYS*\ aarch64 | CYGWIN*\ aarch64) platform=windows-x64 ;;
MINGW*\ arm64 | MSYS*\ arm64 | CYGWIN*\ arm64) platform=windows-x64 ;;
*) platform=unknown ;;
esac
binary="$(dirname "$0")/$platform/tightship"
[ "$platform" = windows-x64 ] && binary="$binary.exe"
if [ ! -f "$binary" ]; then
  echo "error: tightship has no binary for $system $machine" >&2
  exit 1
fi
[ -x "$binary" ] || chmod +x "$binary" "$0"
[ "$platform" = windows-x64 ] || exec "$binary" "$@"
"$binary" "$@"
status=$?
if [ "$status" -ne 0 ] && ! "$binary" --help >/dev/null 2>&1; then
  echo "tightship: Windows blocked tightship.exe; see https://github.com/ATNexusLab/tightship/blob/main/docs/guides/install/README.md#windows-and-smart-app-control" >&2
  exit 0
fi
exit "$status"
