$ErrorActionPreference = "Stop"

$syncScript = Join-Path $PSScriptRoot "..\sync_pack.ps1"
if (-not (Test-Path -LiteralPath $syncScript -PathType Leaf)) {
    throw "Sync engine was not found: $syncScript"
}

# Dot-sourcing imports rollback functions without starting network/UI work.
. $syncScript


$script:TestArchivePath = $null
$script:TestNetworkCalls = 0
$script:InjectCopyFailure = $false
$script:DeployCopyCount = 0

# Replace network and host-sensitive side effects with deterministic fixtures.
function Invoke-GitHubRequest {
    param([string]$Uri,[string]$OutFile)
    $script:TestNetworkCalls++
    if (-not $OutFile) { throw "Unexpected network metadata request in a local deployment test." }
    if (-not $script:TestArchivePath -or -not (Test-Path -LiteralPath $script:TestArchivePath -PathType Leaf)) {
        throw "Test archive was not prepared."
    }
    Copy-Item -LiteralPath $script:TestArchivePath -Destination $OutFile -Force
}
function New-SaveBackup { param([string]$InstancePath) }
function Invoke-GpuGuard { param([string]$InstancePath) }
function Copy-DeploymentRoot {
    param([string]$Source,[string]$Destination)
    $script:DeployCopyCount++
    if ($script:InjectCopyFailure -and $script:DeployCopyCount -eq 2) {
        throw "Injected deployment copy failure."
    }
    if (-not (Test-Path -LiteralPath $Destination -PathType Container)) {
        New-Item -ItemType Directory -Path $Destination -Force | Out-Null
    }
    Get-ChildItem -LiteralPath $Source -Force | Copy-Item -Destination $Destination -Recurse -Force | Out-Null
}

function New-TestSyncInstance {
    param([string]$Root,[string]$Label)
    $instance = Join-Path $Root "instance"
    New-Item -ItemType Directory -Path $instance -Force | Out-Null
    foreach ($name in $DeployRoots) {
        $directory = Join-Path $instance $name
        New-Item -ItemType Directory -Path $directory -Force | Out-Null
        Write-TestFile -Path (Join-Path $directory "version.txt") -Value "before-$Label-$name"
    }
    New-Item -ItemType Directory -Path (Join-Path $instance "mods") -Force | Out-Null
    $script:StatePath = Join-Path $instance ".bureaucracy_sync_state.json"
    $state = @{
        instance_dir = $instance
        last_sha = "old-$Label-sha"
        branch = "stable"
    }
    [System.IO.File]::WriteAllText($script:StatePath, ($state | ConvertTo-Json -Depth 4))
    return $instance
}

function New-TestSyncArchive {
    param([string]$Root)
    $stage = Join-Path $Root "archive-stage"
    $repoRoot = Join-Path $stage "test-repository"
    foreach ($name in $DeployRoots) {
        $directory = Join-Path $repoRoot $name
        New-Item -ItemType Directory -Path $directory -Force | Out-Null
        Write-TestFile -Path (Join-Path $directory "version.txt") -Value "after-$name"
    }
    $questRoot = Join-Path $repoRoot "config\ftbquests\quests"
    New-Item -ItemType Directory -Path $questRoot -Force | Out-Null
    Write-TestFile -Path (Join-Path $questRoot "test.snbt") -Value '{id: "0123456789ABCDEF"}'
    $serverScripts = Join-Path $repoRoot "kubejs\server_scripts"
    New-Item -ItemType Directory -Path $serverScripts -Force | Out-Null
    Write-TestFile -Path (Join-Path $serverScripts "sync_test.js") -Value "// no forbidden gameplay hooks"

    # ZIP member names use forward slashes on every host OS. Create entries
    # explicitly instead of relying on CreateFromDirectory's platform paths.
    $archive = Join-Path $Root "repository.zip"
    $zip = $null
    try {
        $zip = [System.IO.Compression.ZipFile]::Open(
            $archive,
            [System.IO.Compression.ZipArchiveMode]::Create
        )
        $stagePrefix = $stage.TrimEnd([System.IO.Path]::DirectorySeparatorChar, [System.IO.Path]::AltDirectorySeparatorChar) + [System.IO.Path]::DirectorySeparatorChar
        foreach ($file in (Get-ChildItem -LiteralPath $stage -File -Recurse)) {
            $relative = $file.FullName.Substring($stagePrefix.Length)
            $entryName = $relative.Replace([char]92, [char]47)
            $entry = $zip.CreateEntry($entryName)
            $inputStream = $null
            $outputStream = $null
            try {
                $inputStream = [System.IO.File]::OpenRead($file.FullName)
                $outputStream = $entry.Open()
                $inputStream.CopyTo($outputStream)
            } finally {
                if ($outputStream) { $outputStream.Dispose() }
                if ($inputStream) { $inputStream.Dispose() }
            }
        }
    } finally {
        if ($zip) { $zip.Dispose() }
    }
    return $archive
}

function Invoke-AdditionalSyncTests {
    $additional = 0

    # All five launcher roots are resolved from the supplied base path.
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-launcher-roots-" + [guid]::NewGuid().ToString("N"))
    try {
        $relativeRoots = @(
            "curseforge\minecraft\Instances",
            "PrismLauncher\instances",
            "ModrinthApp\profiles",
            "MultiMC\instances",
            "ATLauncher\instances"
        )
        foreach ($relative in $relativeRoots) {
            New-Item -ItemType Directory -Path (Join-Path $root $relative) -Force | Out-Null
        }
        $found = @(Get-LauncherRootPaths -BasePaths @($root))
        Assert-True ($found.Count -eq 5) "Launcher root discovery found $($found.Count) of 5 supported roots."
        foreach ($relative in $relativeRoots) {
            Assert-True ($found -contains (Join-Path $root $relative)) "Launcher root is missing: $relative"
        }
        $additional++
    } finally {
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    }

    # Saved instance path is preferred when it is still a valid Minecraft instance.
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-saved-instance-" + [guid]::NewGuid().ToString("N"))
    try {
        $instance = Join-Path $root "saved-instance"
        New-Item -ItemType Directory -Path (Join-Path $instance "mods") -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $instance "config") -Force | Out-Null
        $script:StatePath = Join-Path $root "state.json"
        $state = [pscustomobject]@{ instance_dir = $instance }
        $resolved = Resolve-InstanceDir -ExplicitPath $null -State $state
        Assert-True ($resolved -eq [System.IO.Path]::GetFullPath($instance)) "Saved instance path was not selected."
        $additional++
    } finally {
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    }


    # Launcher discovery must auto-select only a unique top score. Equal-ranked
    # instances must be passed to the native picker; tests mock that picker and
    # verify the selected path is persisted, without opening UI.
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-discovery-selection-" + [guid]::NewGuid().ToString("N"))
    $originalCandidates = (Get-Item Function:\Get-LauncherCandidates).ScriptBlock
    $originalRecency = (Get-Item Function:\Get-InstanceRecency).ScriptBlock
    $originalDialog = (Get-Item Function:\Select-InstanceWithDialog).ScriptBlock
    try {
        $first = Join-Path $root "Custom-A"
        $second = Join-Path $root "Custom-B"
        $unique = Join-Path $root "Create-Bureaucracy"
        foreach ($candidate in @($first, $second, $unique)) {
            New-Item -ItemType Directory -Path (Join-Path $candidate "mods") -Force | Out-Null
            New-Item -ItemType Directory -Path (Join-Path $candidate "config") -Force | Out-Null
            Write-TestFile -Path (Join-Path $candidate "mods/create-6.0.8-1.20.1.jar") -Value "create"
            Write-TestFile -Path (Join-Path $candidate "mods/kubejs-forge-1.20.1.jar") -Value "kubejs"
        }
        $script:StatePath = Join-Path $root "state.json"
        $script:MockLauncherCandidates = @($first, $second)
        $script:MockDialogChoice = $second
        $script:MockDialogInitial = $null
        $script:MockDialogCount = 0

        Set-Item -Path Function:\Get-LauncherCandidates -Value {
            return @($script:MockLauncherCandidates)
        }
        Set-Item -Path Function:\Get-InstanceRecency -Value {
            param([string]$Path)
            return [datetime]::MinValue
        }
        Set-Item -Path Function:\Select-InstanceWithDialog -Value {
            param([string]$InitialPath)
            $script:MockDialogCount++
            $script:MockDialogInitial = $InitialPath
            if ([string]::IsNullOrWhiteSpace($script:MockDialogChoice)) {
                throw "Mock folder picker was cancelled."
            }
            if (-not (Test-MinecraftInstance $script:MockDialogChoice)) {
                throw "Mock picker selection is not a valid Minecraft instance."
            }
            Save-InstancePath $script:MockDialogChoice
            return $script:MockDialogChoice
        }

        $resolvedTie = Resolve-InstanceDir -ExplicitPath $null -State $null
        Assert-True ($resolvedTie -eq [System.IO.Path]::GetFullPath($second)) "Tied launcher scores did not honor the mocked user selection."
        Assert-True ($script:MockDialogCount -eq 1) "Tied launcher scores did not invoke the folder picker exactly once."
        Assert-True ($script:MockDialogInitial -eq $first) "Folder picker was not seeded with the first discovered candidate."
        $saved = Get-Content -LiteralPath $script:StatePath -Raw | ConvertFrom-Json
        Assert-True ($saved.instance_dir -eq [System.IO.Path]::GetFullPath($second)) "User-selected tied instance was not persisted."
        $additional++

        # A unique stronger match should not show the picker.
        $script:MockLauncherCandidates = @($first, $unique)
        $script:MockDialogCount = 0
        $resolvedUnique = Resolve-InstanceDir -ExplicitPath $null -State $null
        Assert-True ($resolvedUnique -eq [System.IO.Path]::GetFullPath($unique)) "Unique best launcher candidate was not selected."
        Assert-True ($script:MockDialogCount -eq 0) "Unique best launcher candidate unexpectedly opened the picker."
        $additional++

        # Cancelling an ambiguous selection must leave the saved instance state untouched.
        if (Test-Path -LiteralPath $script:StatePath) {
            Remove-Item -LiteralPath $script:StatePath -Force
        }
        $script:MockLauncherCandidates = @($first, $second)
        $script:MockDialogChoice = $null
        $script:MockDialogCount = 0
        $cancelled = $false
        try {
            Resolve-InstanceDir -ExplicitPath $null -State $null | Out-Null
        } catch {
            if ($_.Exception.Message -match "Mock folder picker was cancelled") { $cancelled = $true }
            else { throw }
        }
        Assert-True $cancelled "Cancelled folder selection did not abort instance resolution."
        Assert-True ($script:MockDialogCount -eq 1) "Cancelled tie resolution did not invoke the picker exactly once."
        Assert-True (-not (Test-Path -LiteralPath $script:StatePath)) "Cancelled folder selection persisted an instance path."
        $additional++
    } finally {
        Set-Item -Path Function:\Get-LauncherCandidates -Value $originalCandidates
        Set-Item -Path Function:\Get-InstanceRecency -Value $originalRecency
        Set-Item -Path Function:\Select-InstanceWithDialog -Value $originalDialog
        Remove-Variable -Name MockLauncherCandidates, MockDialogChoice, MockDialogInitial, MockDialogCount -Scope Script -ErrorAction SilentlyContinue
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    }

    # The same-SHA fast path is bypassed only when Force is set.
    Assert-True (Test-SyncFastPath -CurrentSha "same-sha" -LatestSha "same-sha") "Same-SHA path should skip deployment."
    Assert-True (-not (Test-SyncFastPath -CurrentSha "same-sha" -LatestSha "same-sha" -Force)) "Force must bypass the same-SHA fast path."
    Assert-True (-not (Test-SyncFastPath -CurrentSha "old-sha" -LatestSha "new-sha")) "Different SHAs must deploy."
    $additional++

    # Successful deploy writes the new state; manual rollback restores the old
    # snapshot without invoking the GitHub request seam.
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-deploy-success-" + [guid]::NewGuid().ToString("N"))
    try {
        $instance = New-TestSyncInstance -Root $root -Label "success"
        $script:TestArchivePath = New-TestSyncArchive -Root $root
        $script:DeployCopyCount = 0
        $script:InjectCopyFailure = $false
        Invoke-Deployment -InstancePath $instance -TargetBranch "test-branch" -CommitSha "new-success-sha"

        foreach ($name in $DeployRoots) {
            $actual = Get-Content -LiteralPath (Join-Path $instance "$name\version.txt") -Raw
            Assert-True ($actual -eq "after-$name") "Successful deploy did not publish $name."
        }
        $newState = Get-Content -LiteralPath $script:StatePath -Raw | ConvertFrom-Json
        Assert-True ($newState.last_sha -eq "new-success-sha") "Successful deploy did not update SHA."
        Assert-True ($newState.branch -eq "test-branch") "Successful deploy did not update branch."

        Write-TestFile -Path (Join-Path $instance "config\version.txt") -Value "mutated-after-deploy"
        $networkBeforeRollback = $script:TestNetworkCalls
        Invoke-ManualRollback -InstancePath $instance
        Assert-True ($script:TestNetworkCalls -eq $networkBeforeRollback) "Manual rollback unexpectedly called GitHub."
        $restored = Get-Content -LiteralPath (Join-Path $instance "config\version.txt") -Raw
        Assert-True ($restored -eq "before-success-config") "Manual rollback did not restore config."
        $restoredState = Get-Content -LiteralPath $script:StatePath -Raw | ConvertFrom-Json
        Assert-True ($restoredState.last_sha -eq "old-success-sha") "Manual rollback did not restore previous SHA."
        $additional++
    } finally {
        $script:InjectCopyFailure = $false
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    }

    # A copy failure after the first root has been written triggers automatic
    # rollback and restores every previously existing deployment root.
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-deploy-failure-" + [guid]::NewGuid().ToString("N"))
    try {
        $instance = New-TestSyncInstance -Root $root -Label "failure"
        $script:TestArchivePath = New-TestSyncArchive -Root $root
        $script:DeployCopyCount = 0
        $script:InjectCopyFailure = $true
        $failed = $false
        try {
            Invoke-Deployment -InstancePath $instance -TargetBranch "test-branch" -CommitSha "never-commit-sha"
        } catch {
            if ($_.Exception.Message -match "Injected deployment copy failure") { $failed = $true }
            else { throw }
        }
        Assert-True $failed "Injected copy failure did not abort deployment."
        $script:InjectCopyFailure = $false
        foreach ($name in $DeployRoots) {
            $actual = Get-Content -LiteralPath (Join-Path $instance "$name\version.txt") -Raw
            Assert-True ($actual -eq "before-failure-$name") "Automatic rollback did not restore $name."
        }
        $restoredState = Get-Content -LiteralPath $script:StatePath -Raw | ConvertFrom-Json
        Assert-True ($restoredState.last_sha -eq "old-failure-sha") "Automatic rollback did not restore SHA."
        $additional++
    } finally {
        $script:InjectCopyFailure = $false
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    }

    # New-Snapshot retains only the newest three snapshots.
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-snapshot-prune-" + [guid]::NewGuid().ToString("N"))
    try {
        $instance = New-TestSyncInstance -Root $root -Label "prune"
        1..4 | ForEach-Object { New-Snapshot -InstancePath $instance | Out-Null; Start-Sleep -Milliseconds 20 }
        $snapshots = @(Get-SnapshotDirectories -InstancePath $instance)
        Assert-True ($snapshots.Count -eq 3) "Snapshot pruning kept $($snapshots.Count) snapshots instead of 3."
        $additional++
    } finally {
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    }

    # Rollback removes deployment roots that did not exist before the sync.
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-absent-roots-" + [guid]::NewGuid().ToString("N"))
    try {
        $instance = Join-Path $root "instance"
        New-Item -ItemType Directory -Path (Join-Path $instance "config") -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $instance "kubejs") -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $instance "mods") -Force | Out-Null
        Write-TestFile -Path (Join-Path $instance "config\before.txt") -Value "before"
        $snapshot = Join-Path $instance ".bureaucracy_rollback\20261204_010101"
        New-Item -ItemType Directory -Path (Join-Path $snapshot "config") -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $snapshot "kubejs") -Force | Out-Null
        Write-TestFile -Path (Join-Path $snapshot "config\before.txt") -Value "snapshot"
        $metadata = @{
            created_utc = [DateTime]::UtcNow.ToString("o")
            existing_roots = @("config", "kubejs")
            gpu_original_names = @()
            previous_last_sha = "old-absent-sha"
            previous_branch = "stable"
        }
        [System.IO.File]::WriteAllText((Join-Path $snapshot "snapshot_state.json"), ($metadata | ConvertTo-Json -Depth 4))
        New-Item -ItemType Directory -Path (Join-Path $instance "resourcepacks") -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $instance "schematics") -Force | Out-Null
        $script:StatePath = Join-Path $instance ".bureaucracy_sync_state.json"
        Invoke-ManualRollback -InstancePath $instance
        Assert-True (Test-Path -LiteralPath (Join-Path $instance "config\before.txt")) "Existing config root was not restored."
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $instance "resourcepacks"))) "Rollback created a resourcepacks directory that did not exist before sync."
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $instance "schematics"))) "Rollback created a schematics directory that did not exist before sync."
        $additional++
    } finally {
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    }

    return $additional
}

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

function New-TestZipArchive {
    param([string]$Path, [hashtable[]]$Entries)

    $archive = [System.IO.Compression.ZipFile]::Open(
        $Path,
        [System.IO.Compression.ZipArchiveMode]::Create
    )
    try {
        foreach ($spec in $Entries) {
            $entry = $archive.CreateEntry([string]$spec.Name)
            if ($spec.ContainsKey("ExternalAttributes")) {
                $entry.ExternalAttributes = [int]$spec.ExternalAttributes
            }
            if (-not ([string]$spec.Name).EndsWith('/')) {
                $stream = $entry.Open()
                try {
                    $value = if ($spec.ContainsKey("Content")) { [string]$spec.Content } else { "" }
                    $bytes = [System.Text.Encoding]::UTF8.GetBytes($value)
                    $stream.Write($bytes, 0, $bytes.Length)
                } finally {
                    $stream.Dispose()
                }
            }
        }
    } finally {
        $archive.Dispose()
    }
}

function Invoke-ArchiveSafetyTests {
    $root = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-zip-safety-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $root -Force | Out-Null
    $scenarios = 0
    try {
        # Normal GitHub-style one-root archive extracts and remains discoverable.
        $zip = Join-Path $root "valid.zip"
        New-TestZipArchive -Path $zip -Entries @(
            @{ Name = "owner-repo-sha/"; Content = "" },
            @{ Name = "owner-repo-sha/config/"; Content = "" },
            @{ Name = "owner-repo-sha/config/test.txt"; Content = "safe-content" },
            @{ Name = "owner-repo-sha/kubejs/server_scripts/main.js"; Content = "// safe" }
        )
        $destination = Join-Path $root "valid-extract"
        New-Item -ItemType Directory -Path $destination -Force | Out-Null
        Expand-SafeArchive -ArchivePath $zip -DestinationPath $destination
        $repoRoot = Get-ExtractedRepositoryRoot -ExtractionPath $destination
        Assert-True ($repoRoot.Name -eq "owner-repo-sha") "Safe archive root was not identified."
        Assert-True ((Get-Content -LiteralPath (Join-Path $repoRoot.FullName "config/test.txt") -Raw) -eq "safe-content") "Safe archive content was not extracted."
        $scenarios++

        # Parent traversal cannot create files outside the extraction root.
        $zip = Join-Path $root "traversal.zip"
        New-TestZipArchive -Path $zip -Entries @(
            @{ Name = "owner-repo-sha/../../escape.txt"; Content = "escaped" }
        )
        $destination = Join-Path $root "traversal-extract"
        New-Item -ItemType Directory -Path $destination -Force | Out-Null
        $failed = $false
        try { Expand-SafeArchive -ArchivePath $zip -DestinationPath $destination }
        catch { $failed = $true }
        Assert-True $failed "ZIP parent traversal was not rejected."
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $root "escape.txt"))) "Traversal wrote outside the extraction root."
        $scenarios++

        # Drive paths, Windows reserved names and case-only collisions fail closed.
        $unsafeCases = @(
            @{ Label = "drive-rooted entry"; Name = "C:/outside.txt" },
            @{ Label = "backslash entry"; Name = "owner-repo-sha\..\outside.txt" },
            @{ Label = "reserved device entry"; Name = "owner-repo-sha/config/CON.txt" },
            @{ Label = "invalid Windows character"; Name = "owner-repo-sha/config/bad?.txt" }
        )
        foreach ($case in $unsafeCases) {
            $zip = Join-Path $root ("unsafe-" + $scenarios + ".zip")
            New-TestZipArchive -Path $zip -Entries @(
                @{ Name = $case.Name; Content = "must-not-extract" }
            )
            $destination = Join-Path $root ("unsafe-extract-" + $scenarios)
            New-Item -ItemType Directory -Path $destination -Force | Out-Null
            $failed = $false
            try { Expand-SafeArchive -ArchivePath $zip -DestinationPath $destination }
            catch { $failed = $true }
            Assert-True $failed "$($case.Label) was not rejected."
            $scenarios++
        }

        $zip = Join-Path $root "duplicate.zip"
        New-TestZipArchive -Path $zip -Entries @(
            @{ Name = "owner-repo-sha/config/Settings.txt"; Content = "one" },
            @{ Name = "owner-repo-sha/config/settings.TXT"; Content = "two" }
        )
        $destination = Join-Path $root "duplicate-extract"
        New-Item -ItemType Directory -Path $destination -Force | Out-Null
        $failed = $false
        try { Expand-SafeArchive -ArchivePath $zip -DestinationPath $destination }
        catch { $failed = $true }
        Assert-True $failed "Case-insensitive duplicate ZIP paths were not rejected."
        $scenarios++

        # Unix symlink mode in ZIP metadata must not become an extraction link.
        $zip = Join-Path $root "symlink.zip"
        New-TestZipArchive -Path $zip -Entries @(
            @{
                Name = "owner-repo-sha/config/link"
                Content = "external-target"
                ExternalAttributes = -1610612736
            }
        )
        $destination = Join-Path $root "symlink-extract"
        New-Item -ItemType Directory -Path $destination -Force | Out-Null
        $failed = $false
        try { Expand-SafeArchive -ArchivePath $zip -DestinationPath $destination }
        catch { $failed = $true }
        Assert-True $failed "ZIP symbolic-link entry was not rejected."
        $scenarios++

        # A stray top-level file cannot be mistaken for a valid repository archive.
        $zip = Join-Path $root "top-level-file.zip"
        New-TestZipArchive -Path $zip -Entries @(
            @{ Name = "owner-repo-sha/config/test.txt"; Content = "safe" },
            @{ Name = "README-at-root.txt"; Content = "unexpected" }
        )
        $destination = Join-Path $root "top-level-file-extract"
        New-Item -ItemType Directory -Path $destination -Force | Out-Null
        Expand-SafeArchive -ArchivePath $zip -DestinationPath $destination
        $failed = $false
        try { Get-ExtractedRepositoryRoot -ExtractionPath $destination | Out-Null }
        catch { $failed = $true }
        Assert-True $failed "Archive with a stray top-level file was accepted."
        $scenarios++

        return $scenarios
    } finally {
        if (Test-Path -LiteralPath $root) {
            Remove-Item -LiteralPath $root -Recurse -Force
        }
    }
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

    $additionalCount = Invoke-AdditionalSyncTests
    $archiveCount = Invoke-ArchiveSafetyTests
    Write-Output "Sync Nvidium rollback tests passed: $scenarioCount isolated scenarios."
    Write-Output "Sync deployment tests passed: $additionalCount deterministic scenarios."
    Write-Output "Sync archive safety tests passed: $archiveCount isolated scenarios."
} finally {
    Remove-Variable -Name StatePath -Scope Script -ErrorAction SilentlyContinue
}


# An unreadable latest.log must be a warning, not a false post-sync failure.
$logScanRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-log-scan-" + [guid]::NewGuid().ToString("N"))
try {
    $logInstance = Join-Path $logScanRoot "instance"
    $logDirectory = Join-Path $logInstance "logs"
    New-Item -ItemType Directory -Path $logDirectory -Force | Out-Null
    [System.IO.File]::WriteAllText((Join-Path $logDirectory "latest.log"), "test log")
    function Select-String {
        [CmdletBinding()]
        param([string]$LiteralPath, [string]$Pattern, [switch]$CaseSensitive)
        throw "Injected latest.log access failure."
    }
    $script:CapturedLogScanWarning = $null
    function Write-Warning {
        [CmdletBinding()]
        param([Parameter(Position=0)][string]$Message)
        $script:CapturedLogScanWarning = $Message
    }
    Show-LatestLogScan -InstancePath $logInstance
    Assert-True ($script:CapturedLogScanWarning -match "deployment remains complete") "Unreadable latest.log incorrectly aborted post-sync handling."
    Write-Output "PASS: unreadable latest.log is a non-fatal post-sync warning."
} finally {
    Remove-Item Function:\Select-String -ErrorAction SilentlyContinue
    Remove-Item Function:\Write-Warning -ErrorAction SilentlyContinue
    Remove-Variable -Name CapturedLogScanWarning -Scope Script -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath $logScanRoot) {
        Remove-Item -LiteralPath $logScanRoot -Recurse -Force
    }
}
