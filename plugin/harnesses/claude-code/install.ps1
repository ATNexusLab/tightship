function Read-ClaudeCodeOptions {
    try {
        $parsed = & claude plugin configure tightship@tightship --json 2>$null | Out-String | ConvertFrom-Json
    } catch {
        return $null
    }
    if (-not $parsed.inputs) {
        return $null
    }
    $options = [ordered]@{ contract = $null; memory = $null; status_line = $null; auto_update = $null; subscription_billing = $null; vault_folder = $null }
    foreach ($name in "contract", "memory", "status_line", "auto_update", "subscription_billing") {
        if ($null -ne $parsed.inputs.$name) { $options[$name] = ([string]$parsed.inputs.$name).ToLowerInvariant() }
    }
    if ($null -ne $parsed.inputs.vault_folder) { $options.vault_folder = [string]$parsed.inputs.vault_folder }
    $options
}

function Invoke-ClaudeCodeTightship([string]$root) {
    if ($env:OS -eq "Windows_NT") {
        & (Join-Path $root "bin\tightship.cmd") @args
    } else {
        & sh (Join-Path $root "bin/tightship") @args
    }
}

function Install-ClaudeCode {
    if ($FromDir) {
        try { & claude plugin marketplace add $FromDir *> $null } catch {}
    } else {
        try { & claude plugin marketplace add ($Repository -replace '^https://github.com/', '') *> $null } catch {}
    }

    $listed = try { & claude plugin list --json 2>$null | Out-String } catch { "" }
    if ($listed -match '"tightship@tightship"') {
        try { & claude plugin marketplace update tightship *> $null } catch {}
        Invoke-Step "Updating tightship for {{install:label}}" { & claude plugin update tightship@tightship }
        $values = [ordered]@{
            contract    = $finalContract
            memory      = $finalMemory
            status_line = $finalStatusLine
            auto_update = $finalAutoUpdate
            subscription_billing = $finalSubscriptionBilling
        }
        if ($finalVaultFolder) {
            $values["vault_folder"] = $finalVaultFolder
        }
        $json = $values | ConvertTo-Json -Compress
        Invoke-Step "Applying the options to {{install:label}}" { $json | & claude plugin configure tightship@tightship --values-stdin }
    } else {
        $claudeArgs = @(
            "plugin", "install", "tightship@tightship",
            "--config", "contract=$finalContract",
            "--config", "memory=$finalMemory",
            "--config", "status_line=$finalStatusLine",
            "--config", "auto_update=$finalAutoUpdate",
            "--config", "subscription_billing=$finalSubscriptionBilling"
        )
        if ($finalVaultFolder) {
            $claudeArgs += @("--config", "vault_folder=$finalVaultFolder")
        }
        Invoke-Step "Installing tightship for {{install:label}}" { & claude @claudeArgs }
    }

    $installed = try { & claude plugin list --json 2>$null | Out-String | ConvertFrom-Json } catch { @() }
    $claudeRoot = @($installed | Where-Object { $_.id -eq "tightship@tightship" })[0].installPath
    if (-not $claudeRoot) {
        throw "error: claude plugin list does not show where tightship@tightship is installed"
    }
    $claudeConfig = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $userProfile ".claude" }
    $claudeData = Join-Path $claudeConfig "plugins/data/tightship-tightship"
    New-Item -ItemType Directory -Force -Path $claudeData | Out-Null
    $env:TIGHTSHIP_STATUS_LINE = $finalStatusLine
    $env:TIGHTSHIP_SETTINGS = Join-Path $claudeConfig "settings.json"
    $env:TIGHTSHIP_DATA = $claudeData
    $env:TIGHTSHIP_ROOT = $claudeRoot
    Invoke-Step "Removing the plugins tightship replaces" { Invoke-ClaudeCodeTightship $claudeRoot hook clean }
    Invoke-Step "Applying the status line option" { Invoke-ClaudeCodeTightship $claudeRoot hook status-line }

    if ($finalInitVault -and $finalVaultFolder -and -not (Test-Path -LiteralPath $expandedVault -ErrorAction Ignore)) {
        Invoke-Step "Creating the vault at $expandedVault" { Invoke-ClaudeCodeTightship $claudeRoot vault init $expandedVault }
    }
    $installedIn["{{install:label}}"] = "tightship@tightship, listed by claude plugin list"
}
