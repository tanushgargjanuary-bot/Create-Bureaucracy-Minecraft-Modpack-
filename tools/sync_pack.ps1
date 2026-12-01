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
    Move-Item -LiteralPath $temporary -Destination $StatePath -Force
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
function Get-LauncherCandidates {
    $list = New-Object System.Collections.Generic.List[string]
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
        } catch { }
    }

    # Search fixed drive roots plus the current Windows user and roaming profile roots.
    $basePaths = New-Object System.Collections.Generic.List[string]
    foreach ($drive in (Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Root -match '^[A-Za-z]:\\$' })) {
        $basePaths.Add($drive.Root)
    }
    if ($env:USERPROFILE) { $basePaths.Add($env:USERPROFILE) }
    if ($env:APPDATA) { $basePaths.Add($env:APPDATA) }

    foreach ($base in ($basePaths | Select-Object -Unique)) {
        foreach ($relative in @(
            "curseforge\minecraft\Instances",
            "PrismLauncher\instances",
            "ModrinthApp\profiles",
            "MultiMC\instances",
            "ATLauncher\instances"
        )) {
            $launcherRoot = Join-Path $base $relative
            if (Test-Path -LiteralPath $launcherRoot -PathType Container) {
                Get-ChildItem -LiteralPath $launcherRoot -Directory -ErrorAction SilentlyContinue |
                    ForEach-Object { & $add $_.FullName }
            }
        }
    }

    $minecraft = Join-Path $env:APPDATA ".minecraft"
    & $add $minecraft
    $profilesPath = Join-Path $minecraft "launcher_profiles.json"
    if (Test-Path -LiteralPath $profilesPath -PathType Leaf) {
        try {
            $profiles = Get-Content -LiteralPath $profilesPath -Raw | ConvertFrom-Json
            if ($profiles.profiles) {
                foreach ($profile in $profiles.profiles.PSObject.Properties) {
                    if ($profile.Value.gameDir) { & $add ([string]$profile.Value.gameDir) }
                }
            }
        } catch {
            Write-Warning "Could not parse launcher_profiles.json; continuing with standard launcher discovery."
        }
    }
    return ,$list.ToArray()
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
        try { $status = [int]$_.Exception.Response.StatusCode } catch { }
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
            Copy-Item -LiteralPath $saved -Destination $destination -Recurse -Force
        }
    }
    $mods = Join-Path $InstancePath "mods"
    if (Test-Path -LiteralPath $mods -PathType Container) {
        $originalNames = @($metadata.gpu_original_names)
        foreach ($file in (Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar*")) {
            if ($originalNames -contains $file.Name) { continue }
            $counterpart = $file.Name
            if ($file.Name.EndsWith(".disabled", [System.StringComparison]::OrdinalIgnoreCase)) {
                $counterpart = $file.Name.Substring(0, $file.Name.Length - 9)
            } else {
                $counterpart = "$($file.Name).disabled"
            }
            if ($originalNames -contains $counterpart) {
                Rename-Item -LiteralPath $file.FullName -NewName $counterpart
            }
        }
    }
    Write-Host "Rollback restored snapshot: $SnapshotPath"
}
function New-Snapshot {
    param([string]$InstancePath)
    $root = Join-Path $InstancePath $SnapshotRootName
    if (-not (Test-Path -LiteralPath $root)) { New-Item -ItemType Directory -Path $root -Force | Out-Null }
    $stamp = Get-Date -Format "yyyyMMdd_HHmmss_fff"
    $snapshot = Join-Path $root $stamp
    New-Item -ItemType Directory -Path $snapshot -Force | Out-Null
    $existing = @()
    foreach ($name in $DeployRoots) {
        $source = Join-Path $InstancePath $name
        if (Test-Path -LiteralPath $source -PathType Container) {
            $existing += $name
            Copy-Item -LiteralPath $source -Destination (Join-Path $snapshot $name) -Recurse -Force
        }
    }
    $gpuNames = @()
    $mods = Join-Path $InstancePath "mods"
    if (Test-Path -LiteralPath $mods -PathType Container) { $gpuNames = @(Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar*" | ForEach-Object { $_.Name }) }
    @{created_utc=[DateTime]::UtcNow.ToString("o");existing_roots=$existing;gpu_original_names=$gpuNames} |
        ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $snapshot "snapshot_state.json") -Encoding UTF8
    $all = @(Get-SnapshotDirectories $InstancePath)
    if ($all.Count -gt 3) { $all | Select-Object -Skip 3 | Remove-Item -Recurse -Force }
    return $snapshot
}
function Test-SnbtBalance {
    param([string]$FilePath)
    $text = [System.IO.File]::ReadAllText($FilePath)
    $stack = New-Object System.Collections.Generic.Stack[char]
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
        foreach ($file in (Get-ChildItem -LiteralPath $kube -Filter "*.js" -File -Recurse | Where-Object { $_.Name -ne "entity_sweeper.js" })) {
            $code=Remove-JavaScriptCommentsAndStrings ([System.IO.File]::ReadAllText($file.FullName))
            if ($code -match '\bLevelEvents\s*\.\s*tick\b') { $unauthorized += $file.FullName }
        }
    }
    if ($unauthorized.Count -gt 0) { throw ("Unauthorized LevelEvents.tick hook(s): " + ($unauthorized -join "; ")) }
    Write-Host "Integrity audit passed: $($snbt.Count) SNBT file(s); no unauthorized LevelEvents.tick hooks."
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
            if (-not (Test-Path -LiteralPath (Join-Path $mods $name))) { Rename-Item -LiteralPath $file.FullName -NewName $name }
        }
    } else {
        foreach ($file in (Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar")) {
            $name="$($file.Name).disabled"
            if (-not (Test-Path -LiteralPath (Join-Path $mods $name))) { Rename-Item -LiteralPath $file.FullName -NewName $name }
        }
    }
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
        $snapshot=New-Snapshot $InstancePath
        try {
            foreach ($name in $DeployRoots) {
                $source=Join-Path $repoRoot.FullName $name; $destination=Join-Path $InstancePath $name
                if (-not (Test-Path -LiteralPath $destination)) { New-Item -ItemType Directory -Path $destination -Force | Out-Null }
                Get-ChildItem -LiteralPath $source -Force | Copy-Item -Destination $destination -Recurse -Force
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

try {
    $state=Read-State
    $target=Resolve-InstanceDir -ExplicitPath $InstanceDir -State $state
    Write-Host "Target instance: $target"
    if ($Rollback) {
        $snapshots=@(Get-SnapshotDirectories $target)
        if ($snapshots.Count -eq 0) { throw "No rollback snapshot exists under $(Join-Path $target $SnapshotRootName)." }
        Restore-Snapshot $target $snapshots[0].FullName
        exit 0
    }
    $script:GitHubToken=Get-GitHubToken
    $latest=Invoke-GitHubRequest -Uri "$ApiRoot/commits/$([Uri]::EscapeDataString($Branch))"
    if (-not $latest.sha) { throw "GitHub returned no commit SHA for branch '$Branch'." }
    if (-not $Force -and $state -and $state.last_sha -eq $latest.sha -and $state.branch -eq $Branch) {
        $short=([string]$latest.sha).Substring(0,7)
        Write-Host "Already up to date (SHA: $short). Use -Force to re-apply."
        exit 0
    }
    Invoke-Deployment -InstancePath $target -TargetBranch $Branch -CommitSha ([string]$latest.sha)
    if (Get-Process -Name javaw -ErrorAction SilentlyContinue) {
        try { Set-Clipboard -Value "/reload"; Write-Host "Minecraft is running. Copied /reload to clipboard; paste it in chat to reload KubeJS." }
        catch { Write-Warning "Minecraft is running, but clipboard access failed. Enter /reload manually." }
    }
} catch {
    Write-Error $_
    exit 1
}
 })) {
        $basePaths.Add($drive.Root)
    }
    if ($env:USERPROFILE) { $basePaths.Add($env:USERPROFILE) }
    if ($env:APPDATA) { $basePaths.Add($env:APPDATA) }
    foreach ($base in ($basePaths | Select-Object -Unique)) {
        foreach ($relative in @("curseforge\minecraft\Instances","PrismLauncher\instances","ModrinthApp\profiles","MultiMC\instances","ATLauncher\instances")) {
            $root = Join-Path $base $relative
            if (Test-Path -LiteralPath $root -PathType Container) {
                Get-ChildItem -LiteralPath $root -Directory -ErrorAction SilentlyContinue | ForEach-Object { & $add $_.FullName }
            }
        }
    }
    $minecraft = Join-Path $env:APPDATA ".minecraft"
    & $add $minecraft
    $profilesPath = Join-Path $minecraft "launcher_profiles.json"
    if (Test-Path -LiteralPath $profilesPath -PathType Leaf) {
        try {
            $profiles = Get-Content -LiteralPath $profilesPath -Raw | ConvertFrom-Json
            foreach ($profile in $profiles.profiles.PSObject.Properties) {
                if ($profile.Value.gameDir) { & $add ([string]$profile.Value.gameDir) }
            }
        } catch { Write-Warning "Could not parse launcher_profiles.json." }
    }
    return ,$list.ToArray()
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
    foreach ($candidate in @((Get-Location).Path,$PSScriptRoot,(Split-Path -Parent $PSScriptRoot) | Select-Object -Unique)) {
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
        try { $status = [int]$_.Exception.Response.StatusCode } catch { }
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
            Copy-Item -LiteralPath $saved -Destination $destination -Recurse -Force
        }
    }
    $mods = Join-Path $InstancePath "mods"
    if (Test-Path -LiteralPath $mods -PathType Container) {
        Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar*" | Remove-Item -Force
        foreach ($original in @($metadata.gpu_original_names)) {
            $disabled = Join-Path $mods "$original.disabled"
            if (Test-Path -LiteralPath $disabled) { Rename-Item -LiteralPath $disabled -NewName ([string]$original) }
        }
    }
    Write-Host "Rollback restored snapshot: $SnapshotPath"
}
function New-Snapshot {
    param([string]$InstancePath)
    $root = Join-Path $InstancePath $SnapshotRootName
    if (-not (Test-Path -LiteralPath $root)) { New-Item -ItemType Directory -Path $root -Force | Out-Null }
    $stamp = Get-Date -Format "yyyyMMdd_HHmmss_fff"
    $snapshot = Join-Path $root $stamp
    New-Item -ItemType Directory -Path $snapshot -Force | Out-Null
    $existing = @()
    foreach ($name in $DeployRoots) {
        $source = Join-Path $InstancePath $name
        if (Test-Path -LiteralPath $source -PathType Container) {
            $existing += $name
            Copy-Item -LiteralPath $source -Destination (Join-Path $snapshot $name) -Recurse -Force
        }
    }
    $gpuNames = @()
    $mods = Join-Path $InstancePath "mods"
    if (Test-Path -LiteralPath $mods -PathType Container) { $gpuNames = @(Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar*" | ForEach-Object { $_.Name }) }
    @{created_utc=[DateTime]::UtcNow.ToString("o");existing_roots=$existing;gpu_original_names=$gpuNames} |
        ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $snapshot "snapshot_state.json") -Encoding UTF8
    $all = @(Get-SnapshotDirectories $InstancePath)
    if ($all.Count -gt 3) { $all | Select-Object -Skip 3 | Remove-Item -Recurse -Force }
    return $snapshot
}
function Test-SnbtBalance {
    param([string]$FilePath)
    $text = [System.IO.File]::ReadAllText($FilePath)
    $curly=0; $square=0; $quoted=$false; $escaped=$false; $comment=$false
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
        if ($ch -eq '{') { $curly++ } elseif ($ch -eq '}') { $curly--; if ($curly -lt 0) { return $false } }
        elseif ($ch -eq '[') { $square++ } elseif ($ch -eq ']') { $square--; if ($square -lt 0) { return $false } }
    }
    return ($curly -eq 0 -and $square -eq 0 -and -not $quoted)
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
        foreach ($file in (Get-ChildItem -LiteralPath $kube -Filter "*.js" -File -Recurse | Where-Object { $_.Name -ne "entity_sweeper.js" })) {
            $code=Remove-JavaScriptCommentsAndStrings ([System.IO.File]::ReadAllText($file.FullName))
            if ($code -match '\bLevelEvents\s*\.\s*tick\b') { $unauthorized += $file.FullName }
        }
    }
    if ($unauthorized.Count -gt 0) { throw ("Unauthorized LevelEvents.tick hook(s): " + ($unauthorized -join "; ")) }
    Write-Host "Integrity audit passed: $($snbt.Count) SNBT file(s); no unauthorized LevelEvents.tick hooks."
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
            if (-not (Test-Path -LiteralPath (Join-Path $mods $name))) { Rename-Item -LiteralPath $file.FullName -NewName $name }
        }
    } else {
        foreach ($file in (Get-ChildItem -LiteralPath $mods -File -Filter "nvidium*.jar")) {
            $name="$($file.Name).disabled"
            if (-not (Test-Path -LiteralPath (Join-Path $mods $name))) { Rename-Item -LiteralPath $file.FullName -NewName $name }
        }
    }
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
        $snapshot=New-Snapshot $InstancePath
        try {
            foreach ($name in $DeployRoots) {
                $source=Join-Path $repoRoot.FullName $name; $destination=Join-Path $InstancePath $name
                if (-not (Test-Path -LiteralPath $destination)) { New-Item -ItemType Directory -Path $destination -Force | Out-Null }
                Copy-Item -Path (Join-Path $source "*") -Destination $destination -Recurse -Force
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

try {
    $state=Read-State
    $target=Resolve-InstanceDir -ExplicitPath $InstanceDir -State $state
    Write-Host "Target instance: $target"
    if ($Rollback) {
        $snapshots=@(Get-SnapshotDirectories $target)
        if ($snapshots.Count -eq 0) { throw "No rollback snapshot exists under $(Join-Path $target $SnapshotRootName)." }
        Restore-Snapshot $target $snapshots[0].FullName
        exit 0
    }
    $script:GitHubToken=Get-GitHubToken
    $latest=Invoke-GitHubRequest -Uri "$ApiRoot/commits/$([Uri]::EscapeDataString($Branch))"
    if (-not $latest.sha) { throw "GitHub returned no commit SHA for branch '$Branch'." }
    if (-not $Force -and $state -and $state.last_sha -eq $latest.sha -and $state.branch -eq $Branch) {
        $short=([string]$latest.sha).Substring(0,7)
        Write-Host "Already up to date (SHA: $short). Use -Force to re-apply."
        exit 0
    }
    Invoke-Deployment -InstancePath $target -TargetBranch $Branch -CommitSha ([string]$latest.sha)
    if (Get-Process -Name javaw -ErrorAction SilentlyContinue) {
        try { Set-Clipboard -Value "/reload"; Write-Host "Minecraft is running. Copied /reload to clipboard; paste it in chat to reload KubeJS." }
        catch { Write-Warning "Minecraft is running, but clipboard access failed. Enter /reload manually." }
    }
} catch {
    Write-Error $_
    exit 1
}
