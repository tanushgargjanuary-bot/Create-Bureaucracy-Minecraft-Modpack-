$ErrorActionPreference = "Stop"

$syncScript = Join-Path $PSScriptRoot "..\sync_pack.ps1"
if (-not (Test-Path -LiteralPath $syncScript -PathType Leaf)) {
    throw "Sync engine was not found: $syncScript"
}

# Dot-sourcing imports rollback functions without starting network/UI work.
. $syncScript

function Assert-True {
    param([bool]$Condition, [string]$Message)
    if (-not $Condition) { throw $Message }
}

function Write-TestFile {
    param([string]$Path, [string]$Value)
    $parent = Split-Path -Parent $Path
    if (-not (Test-Path -LiteralPath $parent -PathType Container)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    [System.IO.File]::WriteAllText($Path, $Value)
}

function Invoke-RollbackScenario {
    param(
        [string]$Label,
        [string[]]$OriginalNames,
        [hashtable]$CurrentGpuFiles,
        [hashtable]$ExpectedGpuFiles
    )

    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-sync-rollback-" + [guid]::NewGuid().ToString("N"))
    $instance = Join-Path $root "instance"
    $snapshot = Join-Path $instance ".bureaucracy_rollback\20261204_000000"
    $mods = Join-Path $instance "mods"

    try {
        foreach ($name in $DeployRoots) {
            $savedRoot = Join-Path $snapshot $name
            $liveRoot = Join-Path $instance $name
            New-Item -ItemType Directory -Path $savedRoot -Force | Out-Null
            New-Item -ItemType Directory -Path $liveRoot -Force | Out-Null
            Write-TestFile (Join-Path $savedRoot "rollback-marker.txt") "snapshot-$name"
            Write-TestFile (Join-Path $liveRoot "rollback-marker.txt") "modified-$name"
        }
        New-Item -ItemType Directory -Path $mods -Force | Out-Null

        foreach ($entry in $CurrentGpuFiles.GetEnumerator()) {
            Write-TestFile (Join-Path $mods $entry.Key) ([string]$entry.Value)
        }

        $metadata = @{
            created_utc = [DateTime]::UtcNow.ToString("o")
            existing_roots = @($DeployRoots)
            gpu_original_names = @($OriginalNames)
            previous_last_sha = "snapshot-sha"
            previous_branch = "stable"
        }
        $metadataPath = Join-Path $snapshot "snapshot_state.json"
        [System.IO.File]::WriteAllText($metadataPath, ($metadata | ConvertTo-Json -Depth 4))

        $script:StatePath = Join-Path $instance ".bureaucracy_sync_state.json"
        $currentState = @{
            instance_dir = $instance
            last_sha = "post-sync-sha"
            branch = "feature"
        }
        [System.IO.File]::WriteAllText($script:StatePath, ($currentState | ConvertTo-Json -Depth 4))

        Restore-Snapshot -InstancePath $instance -SnapshotPath $snapshot

        foreach ($name in $DeployRoots) {
            $restored = Get-Content -LiteralPath (Join-Path $instance "$name\rollback-marker.txt") -Raw
            Assert-True ($restored -eq "snapshot-$name") "$Label did not restore $name contents."
        }

        $actualFiles = @{}
        foreach ($file in (Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar*")) {
            $actualFiles[$file.Name] = [System.IO.File]::ReadAllText($file.FullName)
        }
        Assert-True ($actualFiles.Count -eq $ExpectedGpuFiles.Count) "$Label restored $($actualFiles.Count) GPU files; expected $($ExpectedGpuFiles.Count)."
        foreach ($entry in $ExpectedGpuFiles.GetEnumerator()) {
            Assert-True ($actualFiles.ContainsKey($entry.Key)) "$Label is missing expected GPU file $($entry.Key)."
            Assert-True ($actualFiles[$entry.Key] -eq [string]$entry.Value) "$Label changed contents of $($entry.Key)."
        }

        $restoredState = Get-Content -LiteralPath $script:StatePath -Raw | ConvertFrom-Json
        Assert-True ($restoredState.last_sha -eq "snapshot-sha") "$Label did not restore the previous commit SHA."
        Assert-True ($restoredState.branch -eq "stable") "$Label did not restore the previous branch."
        Write-Output "PASS: $Label"
    } finally {
        if (Test-Path -LiteralPath $root) {
            Remove-Item -LiteralPath $root -Recurse -Force
        }
    }
}

$scenarioCount = 0
try {
    Invoke-RollbackScenario -Label "active filename restored from disabled" -OriginalNames @("nvidium-forge.jar") -CurrentGpuFiles @{ "nvidium-forge.jar.disabled" = "active-before-sync" } -ExpectedGpuFiles @{ "nvidium-forge.jar" = "active-before-sync" }
    $scenarioCount++

    Invoke-RollbackScenario -Label "pre-disabled filename restored from active" -OriginalNames @("nvidium.jar.disabled") -CurrentGpuFiles @{ "nvidium.jar" = "disabled-before-sync" } -ExpectedGpuFiles @{ "nvidium.jar.disabled" = "disabled-before-sync" }
    $scenarioCount++

    Invoke-RollbackScenario -Label "both active and pre-disabled files preserved" -OriginalNames @("nvidium.jar", "nvidium.jar.disabled") -CurrentGpuFiles @{ "nvidium.jar" = "active-original"; "nvidium.jar.disabled" = "disabled-original" } -ExpectedGpuFiles @{ "nvidium.jar" = "active-original"; "nvidium.jar.disabled" = "disabled-original" }
    $scenarioCount++

    Invoke-RollbackScenario -Label "restore collision never overwrites existing active file" -OriginalNames @("nvidium.jar") -CurrentGpuFiles @{ "nvidium.jar" = "active-existing"; "nvidium.jar.disabled" = "stale-disabled" } -ExpectedGpuFiles @{ "nvidium.jar" = "active-existing"; "nvidium.jar.disabled" = "stale-disabled" }
    $scenarioCount++

    Invoke-RollbackScenario -Label "untracked optional jar is left untouched" -OriginalNames @() -CurrentGpuFiles @{ "nvidium-new.jar" = "new-user-file" } -ExpectedGpuFiles @{ "nvidium-new.jar" = "new-user-file" }
    $scenarioCount++

    Write-Output "Sync Nvidium rollback tests passed: $scenarioCount isolated scenarios."
} finally {
    Remove-Variable -Name StatePath -Scope Script -ErrorAction SilentlyContinue
}
