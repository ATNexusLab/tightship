$CodexSha256 = ""
$tightshipCodexHome = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { "{{path:home}}" }

function Test-Codex {
    if (-not $FromDir -and -not $ReleaseTag) {
        throw "error: this install.ps1 belongs to no release; run $Repository/releases/latest/download/install.ps1, or pass -FromDir <folder>"
    }
}

function Read-CodexOptions {
    $optionsFile = Join-Path $tightshipCodexHome "tightship/options.toml"
    if (-not (Test-Path -LiteralPath $optionsFile)) {
        return $null
    }
    $options = [ordered]@{}
    Get-Content -LiteralPath $optionsFile | ForEach-Object {
        if ($_ -match '^\s*(contract|memory|status_line|auto_update|subscription_billing)\s*=\s*(true|false)\s*(#.*)?$') {
            $options[$Matches[1]] = $Matches[2]
        }
        if ($_ -match '^\s*vault_folder\s*=\s*"((?:[^"\\]|\\.)*)"\s*$') {
            $options.vault_folder = $Matches[1] -replace '\\(["\\])', '$1'
        }
    }
    $options
}

function Install-Codex {
    $sourceDir = $FromDir
    if (-not $sourceDir) {
        New-Item -ItemType Directory -Force -Path $workDir | Out-Null
        $zipDest = Join-Path $workDir "tightship-codex.zip"
        $downloadUrl = "$Repository/releases/download/$ReleaseTag/tightship-codex.zip"
        Invoke-Step "Downloading tightship-codex.zip $ReleaseTag" {
            Invoke-RestMethod -Uri $downloadUrl -OutFile $zipDest
        }
        $zipSha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $zipDest).Hash.ToLowerInvariant()
        Invoke-Step "Checking the sha256 of tightship-codex.zip" {
            if ($zipSha256 -ne $CodexSha256) {
                throw "error: tightship-codex.zip has sha256 $zipSha256; $ReleaseTag published $CodexSha256"
            }
        }
        $sourceDir = Join-Path $workDir "codex"
        Invoke-Step "Extracting tightship-codex.zip" {
            Expand-Archive -LiteralPath $zipDest -DestinationPath $sourceDir -Force
        }
    }

    $arguments = @("install-local", $sourceDir, $tightshipCodexHome,
        "--contract", $finalContract, "--memory", $finalMemory, "--status-line", $finalStatusLine,
        "--auto-update", $finalAutoUpdate, "--subscription-billing", $finalSubscriptionBilling,
        "--vault-folder=$finalVaultFolder")
    if ($finalInitVault -and $expandedVault) {
        $arguments += "--init-vault=$expandedVault"
    }
    Invoke-Step "Installing tightship for {{install:label}}" {
        if ($env:OS -eq "Windows_NT") {
            & (Join-Path $sourceDir "bin/windows-x64/tightship.exe") @arguments
        } else {
            & sh (Join-Path $sourceDir "bin/tightship") @arguments
        }
    }
    Write-Host "|  Review the Tightship session hook in Codex with /hooks."
    $installedIn["{{install:label}}"] = [System.IO.Path]::GetFullPath((Join-Path $tightshipCodexHome "tightship"))
}
