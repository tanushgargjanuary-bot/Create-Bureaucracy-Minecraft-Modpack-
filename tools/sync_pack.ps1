# Create: Bureaucracy — Smart Sync v2
# Windows PowerShell 5.1+; built-in PowerShell/.NET only.
[CmdletBinding()]
param(
    [string]$InstanceDir,
    [string]$Branch = "main",
    [switch]$Force,
    [switch]$Rollback
)
$ErrorActionPreference = "Stop"
$Repository = "tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-"
$ApiRoot = "https://api.github.com/repos/$Repository"
$StatePath = Join-Path $PSScriptRoot ".bureaucracy_sync_state.json"
$DeployRoots = @("config", "kubejs", "resourcepacks", "schematics")
$SnapshotRootName = ".bureaucracy_rollback"
$script:GitHubToken = $null
$script:TokenPrompted = $false

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName System.Windows.Forms

function Write-State {
    param([hashtable]$State)
    $temporary = "$StatePath.tmp"
    [System.IO.File]::WriteAllText($temporary, ($State | ConvertTo-Json -Depth 8), [System.Text.UTF8Encoding]::new($false))
    Move-Item -LiteralPath $temporary -Destination $StatePath -Force | Out-Null
}
function Read-State {
    if (Test-Path -LiteralPath $StatePath -PathType Leaf) {
        try { return (Get-Content -LiteralPath $StatePath -Raw | ConvertFrom-Json) }
        catch { Write-Warning "Sync state is unreadable; continuing without cached state." }
    }
    return $null
}
function Save-InstancePath {
    param([string]$Path)
    $state = Read-State
    $map = @{}
    if ($state) { foreach ($p in $state.PSObject.Properties) { $map[$p.Name] = $p.Value } }
    $map["instance_dir"] = [System.IO.Path]::GetFullPath($Path)
    Write-State $map
}
function Test-MinecraftInstance {
    param([string]$Path)
    return ((Test-Path -LiteralPath (Join-Path $Path "mods") -PathType Container) -and
            (Test-Path -LiteralPath (Join-Path $Path "config") -PathType Container))
}
function Select-InstanceWithDialog {
    param([string]$InitialPath)
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    $dialog.Description = "Select your Create: Bureaucracy Minecraft instance folder"
    $dialog.ShowNewFolderButton = $false
    if ($InitialPath -and (Test-Path -LiteralPath $InitialPath -PathType Container)) { $dialog.SelectedPath = $InitialPath }
    if ($dialog.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK -or [string]::IsNullOrWhiteSpace($dialog.SelectedPath)) {
        throw "No Minecraft instance was selected. Sync cancelled without modifying files."
    }
    $selected = [System.IO.Path]::GetFullPath($dialog.SelectedPath)
    if (-not (Test-MinecraftInstance $selected)) { throw "Selected folder must contain both mods\ and config\ directories." }
    Save-InstancePath $selected
    return $selected
}
function Get-LauncherRootPaths {
    param([string[]]$BasePaths)

    $relativeRoots = @(
        "curseforge\minecraft\Instances",
        "PrismLauncher\instances",
        "ModrinthApp\profiles",
        "MultiMC\instances",
        "ATLauncher\instances"
    )
    foreach ($base in ($BasePaths | Select-Object -Unique)) {
        if ([string]::IsNullOrWhiteSpace($base)) { continue }
        foreach ($relative in $relativeRoots) {
            $launcherRoot = Join-Path $base $relative
            if (Test-Path -LiteralPath $launcherRoot -PathType Container) {
                Write-Output $launcherRoot
            }
        }
    }
}

function Get-LauncherCandidates {
    $list = New-Object 'System.Collections.Generic.List[string]'
    $seen = @{}
    $add = {
        param([string]$candidate)
        if ([string]::IsNullOrWhiteSpace($candidate)) { return }
        try {
            $full = [System.IO.Path]::GetFullPath([Environment]::ExpandEnvironmentVariables($candidate.Trim('"')))
            $key = $full.ToLowerInvariant()
            if ((Test-MinecraftInstance $full) -and -not $seen.ContainsKey($key)) {
                $seen[$key] = $true
                $list.Add($full)
            }
        } catch {
            Write-Verbose ("Ignoring invalid launcher candidate '{0}': {1}" -f $candidate, $_.Exception.Message)
        }
    }

    $basePaths = New-Object 'System.Collections.Generic.List[string]'
    $fixedRoots = @()
    try {
        $fixedRoots = @(Get-CimInstance -ClassName Win32_LogicalDisk -Filter "DriveType = 3" -ErrorAction Stop |
            ForEach-Object { "$($_.DeviceID)\" })
    } catch {
        Write-Warning "Could not query fixed-drive types; falling back to local filesystem PowerShell drives."
        $fixedRoots = @(Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Root -match '^[A-Za-z]:\\$' } | ForEach-Object { $_.Root })
    }

    foreach ($drive in (Get-PSDrive -PSProvider FileSystem | Where-Object { $fixedRoots -contains $_.Root })) {
        $basePaths.Add($drive.Root)
        # Check one and two directory levels below each fixed drive root. This covers
        # user-profile and custom game-library prefixes without recursively crawling disks.
        $firstLevel = @(Get-ChildItem -LiteralPath $drive.Root -Directory -Force -ErrorAction SilentlyContinue)
        foreach ($first in $firstLevel) {
            $basePaths.Add($first.FullName)
            $secondLevel = @(Get-ChildItem -LiteralPath $first.FullName -Directory -Force -ErrorAction SilentlyContinue)
            foreach ($second in $secondLevel) { $basePaths.Add($second.FullName) }
        }
    }
    if ($env:USERPROFILE) { $basePaths.Add($env:USERPROFILE) }
    if ($env:APPDATA) { $basePaths.Add($env:APPDATA) }

    foreach ($launcherRoot in (Get-LauncherRootPaths -BasePaths @($basePaths | Select-Object -Unique))) {
        Get-ChildItem -LiteralPath $launcherRoot -Directory -ErrorAction SilentlyContinue |
            ForEach-Object { & $add $_.FullName }
    }

    $minecraft = Join-Path $env:APPDATA ".minecraft"
    & $add $minecraft
    $profilesPath = Join-Path $minecraft "launcher_profiles.json"
    if (Test-Path -LiteralPath $profilesPath -PathType Leaf) {
        try {
            $profiles = Get-Content -LiteralPath $profilesPath -Raw | ConvertFrom-Json
            if ($profiles.profiles) {
                foreach ($launcherProfile in $profiles.profiles.PSObject.Properties) {
                    if ($launcherProfile.Value.gameDir) { & $add ([string]$launcherProfile.Value.gameDir) }
                }
            }
        } catch {
            Write-Warning "Could not parse launcher_profiles.json; continuing with standard launcher discovery."
        }
    }
    return $list.ToArray()
}
function Get-InstanceRecency {
    param([string]$Path)
    $times = @()
    foreach ($relative in @("logs\latest.log","options.txt")) {
        $file = Join-Path $Path $relative
        if (Test-Path -LiteralPath $file -PathType Leaf) { $times += (Get-Item -LiteralPath $file).LastWriteTimeUtc }
    }
    if ($times.Count -eq 0) { return [datetime]::MinValue }
    return ($times | Sort-Object -Descending | Select-Object -First 1)
}
function Resolve-InstanceDir {
    param([string]$ExplicitPath,$State)
    if (-not [string]::IsNullOrWhiteSpace($ExplicitPath)) {
        $full = [System.IO.Path]::GetFullPath($ExplicitPath)
        if (-not (Test-MinecraftInstance $full)) { throw "InstanceDir must contain mods\ and config\: $full" }
        Save-InstancePath $full
        return $full
    }
    if ($State -and $State.instance_dir -and (Test-MinecraftInstance ([string]$State.instance_dir))) {
        return [System.IO.Path]::GetFullPath([string]$State.instance_dir)
    }
    $localCandidates = @((Get-Location).Path, $PSScriptRoot, (Split-Path -Parent $PSScriptRoot))
    foreach ($candidate in ($localCandidates | Select-Object -Unique)) {
        if ($candidate -and (Test-MinecraftInstance $candidate)) { Save-InstancePath $candidate; return [System.IO.Path]::GetFullPath($candidate) }
    }
    $candidates = @(Get-LauncherCandidates)
    if ($candidates.Count -gt 0) {
        $ranked = foreach ($candidate in $candidates) {
            $mods = Join-Path $candidate "mods"
            $create = [bool](Get-ChildItem -LiteralPath $mods -File -Filter "*create*1.20.1*.jar" -ErrorAction SilentlyContinue | Select-Object -First 1)
            $kube = [bool](Get-ChildItem -LiteralPath $mods -File -Filter "*kubejs*.jar" -ErrorAction SilentlyContinue | Select-Object -First 1)
            [pscustomobject]@{
                Path = $candidate
                NameMatch = [int]([System.IO.Path]::GetFileName($candidate) -like "*Bureaucracy*")
                ModPair = [int]($create -and $kube)
                Recency = Get-InstanceRecency $candidate
            }
        }
        $ordered = @($ranked | Sort-Object NameMatch,ModPair,Recency -Descending)
        $top = $ordered[0]
        $ties = @($ordered | Where-Object { $_.NameMatch -eq $top.NameMatch -and $_.ModPair -eq $top.ModPair -and $_.Recency -eq $top.Recency })
        if ($ties.Count -eq 1) { Save-InstancePath $top.Path; return $top.Path }
        Write-Host "Multiple launcher instances have the same discovery score. Select the intended instance."
    }
    $initial = $null
    if ($candidates.Count -gt 0) { $initial = $candidates[0] }
    elseif (Test-Path -LiteralPath (Join-Path $env:APPDATA ".minecraft")) { $initial = Join-Path $env:APPDATA ".minecraft" }
    return (Select-InstanceWithDialog $initial)
}
function Convert-SecureStringToPlainText {
    param([System.Security.SecureString]$SecureValue)
    $ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($SecureValue)
    try { return [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr) }
    finally { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr) }
}
function Get-GitHubToken {
    if (-not [string]::IsNullOrWhiteSpace($env:GITHUB_TOKEN)) { return $env:GITHUB_TOKEN }
    $user = [Environment]::GetEnvironmentVariable("GITHUB_TOKEN","User")
    if (-not [string]::IsNullOrWhiteSpace($user)) { return $user }
    return $null
}
function Get-GitHubHeaders {
    $headers = @{"Accept"="application/vnd.github+json";"User-Agent"="Create-Bureaucracy-Smart-Sync";"X-GitHub-Api-Version"="2022-11-28"}
    if ($script:GitHubToken) { $headers["Authorization"] = "Bearer $script:GitHubToken" }
    return $headers
}
function Invoke-GitHubRequest {
    param([string]$Uri,[string]$OutFile)
    try {
        if ($OutFile) { Invoke-WebRequest -Uri $Uri -Headers (Get-GitHubHeaders) -OutFile $OutFile -UseBasicParsing; return $null }
        return (Invoke-RestMethod -Uri $Uri -Headers (Get-GitHubHeaders) -Method Get)
    } catch {
        $status = $null
        try { $status = [int]$_.Exception.Response.StatusCode } catch {
            Write-Verbose ("Could not read HTTP response status: {0}" -f $_.Exception.Message)
        }
        if (($status -eq 401 -or $status -eq 404) -and -not $script:TokenPrompted) {
            $script:TokenPrompted = $true
            Write-Host "GitHub access denied (HTTP $status). Enter a repository-read token; it will be saved to your Windows User environment."
            $secure = Read-Host "GitHub token" -AsSecureString
            if ($secure.Length -eq 0) { throw "No GitHub token supplied. Sync cancelled." }
            $script:GitHubToken = Convert-SecureStringToPlainText $secure
            [Environment]::SetEnvironmentVariable("GITHUB_TOKEN",$script:GitHubToken,"User")
            $env:GITHUB_TOKEN = $script:GitHubToken
            return (Invoke-GitHubRequest -Uri $Uri -OutFile $OutFile)
        }
        throw
    }
}
function Get-SnapshotDirectories {
    param([string]$InstancePath)
    $root = Join-Path $InstancePath $SnapshotRootName
    if (-not (Test-Path -LiteralPath $root -PathType Container)) { return @() }
    return @(Get-ChildItem -LiteralPath $root -Directory | Sort-Object Name -Descending)
}
function Restore-NvidiumFilenames {
    param(
        [string]$ModsPath,
        [string[]]$OriginalNames
    )
    if (-not (Test-Path -LiteralPath $ModsPath -PathType Container)) { return }

    foreach ($file in (Get-ChildItem -LiteralPath $ModsPath -File -Filter "nvidium*.jar*")) {
        if ($OriginalNames -contains $file.Name) { continue }

        $counterpart = $file.Name
        if ($file.Name.EndsWith(".disabled", [System.StringComparison]::OrdinalIgnoreCase)) {
            $counterpart = $file.Name.Substring(0, $file.Name.Length - 9)
        } else {
            $counterpart = "$($file.Name).disabled"
        }

        if ($OriginalNames -contains $counterpart) {
            $destination = Join-Path $ModsPath $counterpart
            if (Test-Path -LiteralPath $destination) {
                Write-Warning "Rollback will not overwrite an existing Nvidium file: $destination"
                continue
            }
            Rename-Item -LiteralPath $file.FullName -NewName $counterpart | Out-Null
        }
    }
}

function Restore-Snapshot {
    param([string]$InstancePath,[string]$SnapshotPath)
    $metadataPath = Join-Path $SnapshotPath "snapshot_state.json"
    if (-not (Test-Path -LiteralPath $metadataPath -PathType Leaf)) { throw "Snapshot metadata missing: $metadataPath" }
    $metadata = Get-Content -LiteralPath $metadataPath -Raw | ConvertFrom-Json
    foreach ($name in $DeployRoots) {
        $destination = Join-Path $InstancePath $name
        if (Test-Path -LiteralPath $destination) { Remove-Item -LiteralPath $destination -Recurse -Force }
        if ($metadata.existing_roots -contains $name) {
            $saved = Join-Path $SnapshotPath $name
            if (-not (Test-Path -LiteralPath $saved -PathType Container)) { throw "Snapshot incomplete; missing $name." }
            New-Item -ItemType Directory -Path $destination -Force | Out-Null
            Get-ChildItem -LiteralPath $saved -Force | Copy-Item -Destination $destination -Recurse -Force | Out-Null
        }
    }
    $mods = Join-Path $InstancePath "mods"
    Restore-NvidiumFilenames -ModsPath $mods -OriginalNames @($metadata.gpu_original_names)
    $state = Read-State
    $stateMap = @{}
    if ($state) { foreach ($property in $state.PSObject.Properties) { $stateMap[$property.Name] = $property.Value } }
    if ($metadata.previous_last_sha) { $stateMap["last_sha"] = $metadata.previous_last_sha } else { [void]$stateMap.Remove("last_sha") }
    if ($metadata.previous_branch) { $stateMap["branch"] = $metadata.previous_branch } else { [void]$stateMap.Remove("branch") }
    Write-State $stateMap
    Write-Host "Rollback restored snapshot: $SnapshotPath"
}
function New-Snapshot {
    param([string]$InstancePath)
    $root = Join-Path $InstancePath $SnapshotRootName
    if (-not (Test-Path -LiteralPath $root)) { New-Item -ItemType Directory -Path $root -Force | Out-Null }
    $stamp = Get-Date -Format "yyyyMMdd_HHmmss"
    $snapshot = Join-Path $root $stamp
    if (Test-Path -LiteralPath $snapshot) {
        $stamp = Get-Date -Format "yyyyMMdd_HHmmss_fff"
        $snapshot = Join-Path $root $stamp
    }
    New-Item -ItemType Directory -Path $snapshot -Force | Out-Null
    $existing = @()
    foreach ($name in $DeployRoots) {
        $source = Join-Path $InstancePath $name
        if (Test-Path -LiteralPath $source -PathType Container) {
            $existing += $name
            $snapshotDirectory = Join-Path $snapshot $name
            New-Item -ItemType Directory -Path $snapshotDirectory -Force | Out-Null
            Get-ChildItem -LiteralPath $source -Force | Copy-Item -Destination $snapshotDirectory -Recurse -Force | Out-Null
        }
    }
    $gpuNames = @()
    $mods = Join-Path $InstancePath "mods"
    if (Test-Path -LiteralPath $mods -PathType Container) { $gpuNames = @(Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar*" | ForEach-Object { $_.Name }) }
    $previousState = Read-State
    $previousSha = $null
    $previousBranch = $null
    if ($previousState) {
        $previousSha = $previousState.last_sha
        $previousBranch = $previousState.branch
    }
    @{created_utc=[DateTime]::UtcNow.ToString("o");existing_roots=$existing;gpu_original_names=$gpuNames;previous_last_sha=$previousSha;previous_branch=$previousBranch} |
        ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $snapshot "snapshot_state.json") -Encoding UTF8
    $all = @(Get-SnapshotDirectories $InstancePath)
    if ($all.Count -gt 3) { $all | Select-Object -Skip 3 | Remove-Item -Recurse -Force }
    return $snapshot
}
function New-SaveBackup {
    param([string]$InstancePath)
    $saves = Join-Path $InstancePath "saves"
    if (-not (Test-Path -LiteralPath $saves -PathType Container)) {
        Write-Host "No saves directory found; skipping world-save backup."
        return
    }

    $backupRoot = Join-Path $InstancePath "backups"
    if (-not (Test-Path -LiteralPath $backupRoot -PathType Container)) {
        New-Item -ItemType Directory -Path $backupRoot -Force | Out-Null
    }
    $stamp = Get-Date -Format "yyyyMMdd_HHmmss"
    $archive = Join-Path $backupRoot "saves_$stamp.zip"
    if (Test-Path -LiteralPath $archive) {
        $stamp = Get-Date -Format "yyyyMMdd_HHmmss_fff"
        $archive = Join-Path $backupRoot "saves_$stamp.zip"
    }

    $temporaryArchive = Join-Path $backupRoot ".$([System.IO.Path]::GetFileNameWithoutExtension($archive)).partial.zip"
    if (Get-Process -Name java, javaw -ErrorAction SilentlyContinue) {
        Write-Warning "A Java process is running. A live Minecraft save backup may not represent a consistent point-in-time snapshot; close the game/server before relying on this backup for recovery."
    }

    try {
        [System.IO.Compression.ZipFile]::CreateFromDirectory($saves, $temporaryArchive)
        Move-Item -LiteralPath $temporaryArchive -Destination $archive
    } catch {
        if (Test-Path -LiteralPath $temporaryArchive -PathType Leaf) {
            Remove-Item -LiteralPath $temporaryArchive -Force -ErrorAction SilentlyContinue
        }
        throw
    }

    $archives = @(Get-ChildItem -LiteralPath $backupRoot -File -Filter "saves_*.zip" | Sort-Object LastWriteTimeUtc -Descending)
    if ($archives.Count -gt 10) {
        $archives | Select-Object -Skip 10 | Remove-Item -Force
    }
    Write-Host "World-save backup created: $archive"
}
function Show-LatestLogScan {
    param([string]$InstancePath)
    $log = Join-Path $InstancePath "logs\latest.log"
    if (-not (Test-Path -LiteralPath $log -PathType Leaf)) {
        Write-Host "[INFO] No latest.log found; runtime error scan skipped."
        return
    }
    $pattern = '\[KubeJS/ERR\]|Error loading|SyntaxError|NullPointerException|missing (recipe|quest)'
    $logMatches = @(Select-String -LiteralPath $log -Pattern $pattern -CaseSensitive:$false)
    if ($logMatches.Count -eq 0) {
        Write-Host "[OK] Zero script/quest errors matched in latest.log."
        return
    }
    Write-Host "[WARN] $($logMatches.Count) possible script/quest error line(s) in latest.log:" -ForegroundColor Red
    foreach ($match in ($logMatches | Select-Object -Last 30)) {
        Write-Host ("  " + $match.Line) -ForegroundColor Red
    }
    if ($logMatches.Count -gt 30) {
        Write-Host "  (showing the last 30 matches; inspect latest.log for the complete list)" -ForegroundColor Red
    }
}
function Test-SnbtBalance {
    param([string]$FilePath)
    $text = [System.IO.File]::ReadAllText($FilePath)
    $stack = New-Object 'System.Collections.Generic.Stack[char]'
    $quoted=$false; $escaped=$false; $comment=$false
    for ($i=0; $i -lt $text.Length; $i++) {
        $ch=$text[$i]; $next=[char]0
        if ($i+1 -lt $text.Length) { $next=$text[$i+1] }
        if ($comment) { if ($ch -eq [char]10) { $comment=$false }; continue }
        if ($quoted) {
            if ($escaped) { $escaped=$false; continue }
            if ($ch -eq '\') { $escaped=$true; continue }
            if ($ch -eq '"') { $quoted=$false }
            continue
        }
        if ($ch -eq '/' -and $next -eq '/') { $comment=$true; $i++; continue }
        if ($ch -eq '"') { $quoted=$true; continue }
        if ($ch -eq '{' -or $ch -eq '[') { $stack.Push($ch) }
        elseif ($ch -eq '}' -or $ch -eq ']') {
            if ($stack.Count -eq 0) { return $false }
            $opening = $stack.Pop()
            if (($ch -eq '}' -and $opening -ne '{') -or ($ch -eq ']' -and $opening -ne '[')) { return $false }
        }
    }
    return ($stack.Count -eq 0 -and -not $quoted)
}
function Remove-JavaScriptCommentsAndStrings {
    param([string]$Source)
    $out=New-Object System.Text.StringBuilder
    $state="code"; $quote=[char]0; $escaped=$false
    for ($i=0; $i -lt $Source.Length; $i++) {
        $ch=$Source[$i]; $next=[char]0
        if ($i+1 -lt $Source.Length) { $next=$Source[$i+1] }
        if ($state -eq "line") { if ($ch -eq [char]10) { $state="code"; [void]$out.Append([char]10) } else { [void]$out.Append(" ") }; continue }
        if ($state -eq "block") {
            if ($ch -eq '*' -and $next -eq '/') { [void]$out.Append("  "); $i++; $state="code" }
            else { if ($ch -eq [char]10) { [void]$out.Append([char]10) } else { [void]$out.Append(" ") } }
            continue
        }
        if ($state -eq "string") {
            if ($escaped) { $escaped=$false; [void]$out.Append(" "); continue }
            if ($ch -eq '\') { $escaped=$true; [void]$out.Append(" "); continue }
            if ($ch -eq $quote) { $state="code" }
            if ($ch -eq [char]10) { [void]$out.Append([char]10) } else { [void]$out.Append(" ") }
            continue
        }
        if ($ch -eq '/' -and $next -eq '/') { [void]$out.Append("  "); $i++; $state="line"; continue }
        if ($ch -eq '/' -and $next -eq '*') { [void]$out.Append("  "); $i++; $state="block"; continue }
        if ($ch -eq '"' -or $ch -eq "'" -or $ch -eq [char]96) { $quote=$ch; $state="string"; [void]$out.Append(" "); continue }
        [void]$out.Append($ch)
    }
    return $out.ToString()
}
function Invoke-PostSyncValidation {
    param([string]$InstancePath)
    $questRoot=Join-Path $InstancePath "config\ftbquests\quests"
    if (-not (Test-Path -LiteralPath $questRoot -PathType Container)) { throw "FTB Quests directory missing after sync." }
    $snbt=@(Get-ChildItem -LiteralPath $questRoot -Filter "*.snbt" -File -Recurse)
    foreach ($file in $snbt) { if (-not (Test-SnbtBalance $file.FullName)) { throw "Unbalanced SNBT braces/brackets: $($file.FullName)" } }
    $unauthorized=@()
    $kube=Join-Path $InstancePath "kubejs"
    if (Test-Path -LiteralPath $kube -PathType Container) {
        $forbiddenSweeper = @(Get-ChildItem -LiteralPath $kube -Filter "entity_sweeper.js" -File -Recurse)
        if ($forbiddenSweeper.Count -gt 0) { throw ("Global entity/item sweeper script(s) are forbidden: " + (($forbiddenSweeper | ForEach-Object { $_.FullName }) -join "; ")) }
        foreach ($file in (Get-ChildItem -LiteralPath $kube -Filter "*.js" -File -Recurse)) {
            $code=Remove-JavaScriptCommentsAndStrings ([System.IO.File]::ReadAllText($file.FullName))
            if ($code -match '\b(LevelEvents|PlayerEvents|ServerEvents)\s*\.\s*tick\b|\bTickEvents\b') { $unauthorized += $file.FullName }
        }
    }
    if ($unauthorized.Count -gt 0) { throw ("Unauthorized gameplay tick-polling hook(s): " + ($unauthorized -join "; ")) }
    Write-Host "Integrity audit passed: $($snbt.Count) SNBT file(s); no unauthorized gameplay tick hooks."
}
function Invoke-GpuGuard {
    param([string]$InstancePath)
    try { $controllers=@(Get-CimInstance -ClassName Win32_VideoController -ErrorAction Stop) }
    catch { Write-Warning "GPU detection failed; leaving Nvidium files unchanged."; return }
    $nvidia=[bool]($controllers | Where-Object { $_.Name -match "NVIDIA" })
    $mods=Join-Path $InstancePath "mods"
    if (-not (Test-Path -LiteralPath $mods -PathType Container)) { return }
    if ($nvidia) {
        foreach ($file in (Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar.disabled")) {
            $name=$file.Name.Substring(0,$file.Name.Length-9)
            if (-not (Test-Path -LiteralPath (Join-Path $mods $name))) { Rename-Item -LiteralPath $file.FullName -NewName $name | Out-Null }
        }
    } else {
        foreach ($file in (Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar")) {
            $name="$($file.Name).disabled"
            if (-not (Test-Path -LiteralPath (Join-Path $mods $name))) { Rename-Item -LiteralPath $file.FullName -NewName $name | Out-Null }
        }
    }
}
function Test-SyncFastPath {
    param(
        [string]$CurrentSha,
        [string]$LatestSha,
        [switch]$Force
    )
    return (-not $Force -and
        -not [string]::IsNullOrWhiteSpace($CurrentSha) -and
        -not [string]::IsNullOrWhiteSpace($LatestSha) -and
        $CurrentSha -eq $LatestSha)
}

function Invoke-ManualRollback {
    param([string]$InstancePath)
    $snapshots = @(Get-SnapshotDirectories $InstancePath)
    if ($snapshots.Count -eq 0) {
        throw "No rollback snapshot exists under $(Join-Path $InstancePath $SnapshotRootName)."
    }
    Restore-Snapshot -InstancePath $InstancePath -SnapshotPath $snapshots[0].FullName
}

function Copy-DeploymentRoot {
    param([string]$Source,[string]$Destination)
    if (-not (Test-Path -LiteralPath $Source -PathType Container)) {
        throw "Deployment source directory is missing: $Source"
    }
    if (-not (Test-Path -LiteralPath $Destination -PathType Container)) {
        New-Item -ItemType Directory -Path $Destination -Force | Out-Null
    }
    Get-ChildItem -LiteralPath $Source -Force | Copy-Item -Destination $Destination -Recurse -Force | Out-Null
}

function Expand-SafeArchive {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$ArchivePath,
        [Parameter(Mandatory = $true)]
        [string]$DestinationPath
    )

    if (-not (Test-Path -LiteralPath $ArchivePath -PathType Leaf)) {
        throw "Deployment archive is missing: $ArchivePath"
    }
    if (-not (Test-Path -LiteralPath $DestinationPath -PathType Container)) {
        New-Item -ItemType Directory -Path $DestinationPath -Force | Out-Null
    }

    $root = [System.IO.Path]::GetFullPath($DestinationPath)
    $rootPrefix = $root.TrimEnd([char[]]@('\','/')) + [System.IO.Path]::DirectorySeparatorChar
    $seen = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
    $archive = [System.IO.Compression.ZipFile]::OpenRead($ArchivePath)
    [long]$totalExpandedBytes = 0
    $maximumExpandedBytes = 1GB
    $maximumEntryBytes = 512MB

    try {
        foreach ($entry in $archive.Entries) {
            $entryName = [string]$entry.FullName
            if ([string]::IsNullOrWhiteSpace($entryName) -or
                $entryName.Contains('\') -or
                $entryName.StartsWith('/') -or
                [System.IO.Path]::IsPathRooted($entryName) -or
                $entryName.Contains(':')) {
                throw "Unsafe absolute or platform-specific ZIP entry path: '$entryName'"
            }

            $isDirectory = $entryName.EndsWith('/')
            $relativeName = if ($isDirectory) {
                $entryName.Substring(0, $entryName.Length - 1)
            } else {
                $entryName
            }
            if ([string]::IsNullOrWhiteSpace($relativeName)) {
                throw "ZIP archive contains an empty/root entry."
            }

            $segments = $relativeName.Split('/')
            foreach ($segment in $segments) {
                if ([string]::IsNullOrEmpty($segment) -or $segment -eq '.' -or $segment -eq '..') {
                    throw "Unsafe traversal or empty path segment in ZIP entry: '$entryName'"
                }
                if ($segment.EndsWith('.') -or $segment.EndsWith(' ')) {
                    throw "Windows-ambiguous path segment in ZIP entry: '$entryName'"
                }
                foreach ($character in $segment.ToCharArray()) {
                    if ([int]$character -lt 32 -or '<>:"|?*'.Contains([string]$character)) {
                        throw "Invalid cross-platform path character in ZIP entry: '$entryName'"
                    }
                }
                $stem = ($segment.Split('.')[0]).TrimEnd([char[]]@(' ','.')).ToUpperInvariant()
                if ($stem -in @('CON','PRN','AUX','NUL') -or $stem -match '^(COM|LPT)[1-9]
    $temp=Join-Path $env:TEMP ("bureaucracy_sync_"+[Guid]::NewGuid().ToString("N"))
    $zip=Join-Path $temp "repository.zip"; $extract=Join-Path $temp "extracted"; $snapshot=$null
    New-Item -ItemType Directory -Path $temp -Force | Out-Null
    try {
        $uri="$ApiRoot/zipball/$([Uri]::EscapeDataString($TargetBranch))"
        Invoke-GitHubRequest -Uri $uri -OutFile $zip | Out-Null
        New-Item -ItemType Directory -Path $extract -Force | Out-Null
        Expand-SafeArchive -ArchivePath $zip -DestinationPath $extract
        $repoRoot=Get-ExtractedRepositoryRoot -ExtractionPath $extract
        foreach ($name in $DeployRoots) {
            if (-not (Test-Path -LiteralPath (Join-Path $repoRoot.FullName $name) -PathType Container)) { throw "Archive missing required directory: $name" }
        }
        New-SaveBackup $InstancePath
        $snapshot=New-Snapshot $InstancePath
        try {
            foreach ($name in $DeployRoots) {
                $source=Join-Path $repoRoot.FullName $name; $destination=Join-Path $InstancePath $name
                Copy-DeploymentRoot -Source $source -Destination $destination
            }
            Invoke-PostSyncValidation $InstancePath
            Invoke-GpuGuard $InstancePath
        } catch {
            $failure=$_
            Write-Warning "Deployment or validation failed. Restoring the pre-sync snapshot automatically."
            try { Restore-Snapshot $InstancePath $snapshot }
            catch { throw "Deployment failed: $($failure.Exception.Message). Automatic rollback failed: $($_.Exception.Message). Snapshot retained at $snapshot" }
            throw $failure
        }
        $state=Read-State; $map=@{}
        if ($state) { foreach ($p in $state.PSObject.Properties) { $map[$p.Name]=$p.Value } }
        $map["instance_dir"]=$InstancePath; $map["last_sha"]=$CommitSha; $map["branch"]=$TargetBranch; $map["last_sync_utc"]=[DateTime]::UtcNow.ToString("o")
        Write-State $map
        Write-Host "Sync complete. Branch: $TargetBranch  SHA: $($CommitSha.Substring(0,7))"
        Write-Host "Rollback snapshot: $snapshot"
    } finally {
        if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue }
    }
}

if ($MyInvocation.InvocationName -ne ".") {
try {
    $state=Read-State
    $target=Resolve-InstanceDir -ExplicitPath $InstanceDir -State $state
    Write-Host "Target instance: $target"
    if ($Rollback) {
        Invoke-ManualRollback -InstancePath $target
        exit 0
    }
    $script:GitHubToken=Get-GitHubToken
    $latest=Invoke-GitHubRequest -Uri "$ApiRoot/commits/$([Uri]::EscapeDataString($Branch))"
    if (-not $latest.sha) { throw "GitHub returned no commit SHA for branch '$Branch'." }
    if (Test-SyncFastPath -CurrentSha ([string]$state.last_sha) -LatestSha ([string]$latest.sha) -Force:$Force) {
        $short=([string]$latest.sha).Substring(0,7)
        Write-Host "Already up to date (SHA: $short). Use -Force to re-apply."
        exit 0
    }
    Invoke-Deployment -InstancePath $target -TargetBranch $Branch -CommitSha ([string]$latest.sha)
    Show-LatestLogScan -InstancePath $target
    if (Get-Process -Name javaw -ErrorAction SilentlyContinue) {
        try { Set-Clipboard -Value "/reload"; Write-Host "Minecraft is running. Copied /reload to clipboard; paste it in chat to reload KubeJS." }
        catch { Write-Warning "Minecraft is running, but clipboard access failed. Enter /reload manually." }
    }
} catch {
    Write-Error $_
    exit 1
}
}
) {
                    throw "Reserved Windows device name in ZIP entry: '$entryName'"
                }
            }

            # Unix file-type bits in ZIP external attributes identify symlinks.
            $unixType = ($entry.ExternalAttributes -shr 16) -band 0xF000
            if ($unixType -eq 0xA000) {
                throw "Symbolic links are forbidden in deployment archives: '$entryName'"
            }

            $relativePath = [string]::Join([System.IO.Path]::DirectorySeparatorChar, $segments)
            $destination = [System.IO.Path]::GetFullPath((Join-Path $root $relativePath))
            if (-not $destination.StartsWith($rootPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
                throw "ZIP entry resolves outside the extraction directory: '$entryName'"
            }
            if (-not $seen.Add($relativePath)) {
                throw "Duplicate or case-colliding ZIP entry: '$entryName'"
            }

            if ($isDirectory) {
                if (Test-Path -LiteralPath $destination -PathType Leaf) {
                    throw "ZIP directory entry collides with an existing file: '$entryName'"
                }
                New-Item -ItemType Directory -Path $destination -Force | Out-Null
                continue
            }

            if ($entry.Length -gt $maximumEntryBytes) {
                throw "ZIP entry exceeds the per-file extraction limit: '$entryName'"
            }
            if ($entry.Length -gt ($maximumExpandedBytes - $totalExpandedBytes)) {
                throw "ZIP archive exceeds the total extraction limit."
            }
            $totalExpandedBytes += $entry.Length

            $parent = Split-Path -Parent $destination
            if (-not (Test-Path -LiteralPath $parent -PathType Container)) {
                New-Item -ItemType Directory -Path $parent -Force | Out-Null
            }
            if (Test-Path -LiteralPath $destination) {
                throw "ZIP file entry collides with an existing path: '$entryName'"
            }

            $inputStream = $null
            $outputStream = $null
            try {
                $inputStream = $entry.Open()
                $outputStream = New-Object System.IO.FileStream(
                    $destination,
                    [System.IO.FileMode]::CreateNew,
                    [System.IO.FileAccess]::Write,
                    [System.IO.FileShare]::None
                )
                $inputStream.CopyTo($outputStream)
            } finally {
                if ($outputStream) { $outputStream.Dispose() }
                if ($inputStream) { $inputStream.Dispose() }
            }
        }
    } finally {
        $archive.Dispose()
    }
}

function Get-ExtractedRepositoryRoot {
    param([string]$ExtractionPath)
    $entries = @(Get-ChildItem -LiteralPath $ExtractionPath -Force)
    $directories = @($entries | Where-Object { $_.PSIsContainer })
    $files = @($entries | Where-Object { -not $_.PSIsContainer })
    if ($directories.Count -ne 1 -or $files.Count -ne 0) {
        throw "GitHub archive must contain exactly one repository root directory and no top-level files."
    }
    return $directories[0]
}

function Invoke-Deployment {
    param([string]$InstancePath,[string]$TargetBranch,[string]$CommitSha)
    $temp=Join-Path $env:TEMP ("bureaucracy_sync_"+[Guid]::NewGuid().ToString("N"))
    $zip=Join-Path $temp "repository.zip"; $extract=Join-Path $temp "extracted"; $snapshot=$null
    New-Item -ItemType Directory -Path $temp -Force | Out-Null
    try {
        $uri="$ApiRoot/zipball/$([Uri]::EscapeDataString($TargetBranch))"
        Invoke-GitHubRequest -Uri $uri -OutFile $zip | Out-Null
        New-Item -ItemType Directory -Path $extract -Force | Out-Null
        [System.IO.Compression.ZipFile]::ExtractToDirectory($zip,$extract)
        $repoRoot=Get-ChildItem -LiteralPath $extract -Directory | Select-Object -First 1
        if (-not $repoRoot) { throw "GitHub archive contains no repository root." }
        foreach ($name in $DeployRoots) {
            if (-not (Test-Path -LiteralPath (Join-Path $repoRoot.FullName $name) -PathType Container)) { throw "Archive missing required directory: $name" }
        }
        New-SaveBackup $InstancePath
        $snapshot=New-Snapshot $InstancePath
        try {
            foreach ($name in $DeployRoots) {
                $source=Join-Path $repoRoot.FullName $name; $destination=Join-Path $InstancePath $name
                Copy-DeploymentRoot -Source $source -Destination $destination
            }
            Invoke-PostSyncValidation $InstancePath
            Invoke-GpuGuard $InstancePath
        } catch {
            $failure=$_
            Write-Warning "Deployment or validation failed. Restoring the pre-sync snapshot automatically."
            try { Restore-Snapshot $InstancePath $snapshot }
            catch { throw "Deployment failed: $($failure.Exception.Message). Automatic rollback failed: $($_.Exception.Message). Snapshot retained at $snapshot" }
            throw $failure
        }
        $state=Read-State; $map=@{}
        if ($state) { foreach ($p in $state.PSObject.Properties) { $map[$p.Name]=$p.Value } }
        $map["instance_dir"]=$InstancePath; $map["last_sha"]=$CommitSha; $map["branch"]=$TargetBranch; $map["last_sync_utc"]=[DateTime]::UtcNow.ToString("o")
        Write-State $map
        Write-Host "Sync complete. Branch: $TargetBranch  SHA: $($CommitSha.Substring(0,7))"
        Write-Host "Rollback snapshot: $snapshot"
    } finally {
        if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue }
    }
}

if ($MyInvocation.InvocationName -ne ".") {
try {
    $state=Read-State
    $target=Resolve-InstanceDir -ExplicitPath $InstanceDir -State $state
    Write-Host "Target instance: $target"
    if ($Rollback) {
        Invoke-ManualRollback -InstancePath $target
        exit 0
    }
    $script:GitHubToken=Get-GitHubToken
    $latest=Invoke-GitHubRequest -Uri "$ApiRoot/commits/$([Uri]::EscapeDataString($Branch))"
    if (-not $latest.sha) { throw "GitHub returned no commit SHA for branch '$Branch'." }
    if (Test-SyncFastPath -CurrentSha ([string]$state.last_sha) -LatestSha ([string]$latest.sha) -Force:$Force) {
        $short=([string]$latest.sha).Substring(0,7)
        Write-Host "Already up to date (SHA: $short). Use -Force to re-apply."
        exit 0
    }
    Invoke-Deployment -InstancePath $target -TargetBranch $Branch -CommitSha ([string]$latest.sha)
    Show-LatestLogScan -InstancePath $target
    if (Get-Process -Name javaw -ErrorAction SilentlyContinue) {
        try { Set-Clipboard -Value "/reload"; Write-Host "Minecraft is running. Copied /reload to clipboard; paste it in chat to reload KubeJS." }
        catch { Write-Warning "Minecraft is running, but clipboard access failed. Enter /reload manually." }
    }
} catch {
    Write-Error $_
    exit 1
}
}
