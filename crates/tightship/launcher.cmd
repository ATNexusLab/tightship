@echo off & setlocal
set "BINARY=%~dp0windows-x64\tightship.exe"
if not exist "%BINARY%" (
  echo error: tightship has no binary for Windows 64-bit >&2
  exit /b 1
)

"%BINARY%" %*
set "STATUS=%ERRORLEVEL%"
if "%STATUS%"=="0" exit /b 0
"%BINARY%" --help >nul 2>&1 || (
  echo tightship: Windows blocked tightship.exe; see https://github.com/ATNexusLab/tightship/blob/main/docs/guides/install/README.md#windows-and-smart-app-control >&2
  exit /b 0
)
exit /b %STATUS%
