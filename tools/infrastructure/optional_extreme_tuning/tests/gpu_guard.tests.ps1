$ErrorActionPreference = "Stop"

$guardPath = Join-Path $PSScriptRoot "..\gpu_guard.ps1"
if (-not (Test-Path -LiteralPath $guardPath -PathType Leaf)) {
    throw "GPU guard script was not found: $guardPath"
}
. $guardPath

function New-TestModsDirectory {
    $path = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-gpu-guard-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $path -Force | Out-Null
    return $path
}

function Assert-True {
    param([bool]$Condition, [string]$Message)
    if (-not $Condition) { throw $Message }
}

$scenarios = 0
try {
    # NVIDIA: preserve the optional accelerator.
    $mods = New-TestModsDirectory
    try {
        Set-Content -LiteralPath (Join-Path $mods "nvidium.jar") -Value "nvidia-test" -NoNewline
        $query = { @([pscustomobject]@{ Name = "NVIDIA GeForce Test"; AdapterCompatibility = "NVIDIA" }) }
        $code = Invoke-GpuGuard -ModsPath $mods -AdapterQuery $query
        Assert-True ($code -eq 0) "NVIDIA scenario returned exit code $code"
        Assert-True (Test-Path -LiteralPath (Join-Path $mods "nvidium.jar")) "NVIDIA scenario moved Nvidium"
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $mods "nvidium.jar.disabled"))) "NVIDIA scenario created a disabled file"
        $scenarios++
    } finally { Remove-Item -LiteralPath $mods -Recurse -Force }

    # Intel-only: disable Nvidium without deleting it.
    $mods = New-TestModsDirectory
    try {
        Set-Content -LiteralPath (Join-Path $mods "nvidium.jar") -Value "intel-test" -NoNewline
        $query = { @([pscustomobject]@{ Name = "Intel Graphics Test"; AdapterCompatibility = "Intel Corporation" }) }
        $code = Invoke-GpuGuard -ModsPath $mods -AdapterQuery $query
        Assert-True ($code -eq 0) "Intel scenario returned exit code $code"
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $mods "nvidium.jar"))) "Intel scenario left the active Nvidium file"
        Assert-True (Test-Path -LiteralPath (Join-Path $mods "nvidium.jar.disabled")) "Intel scenario did not preserve Nvidium as disabled"
        $scenarios++
    } finally { Remove-Item -LiteralPath $mods -Recurse -Force }

    # AMD-only: treat it like every non-NVIDIA system.
    $mods = New-TestModsDirectory
    try {
        Set-Content -LiteralPath (Join-Path $mods "nvidium-forge.jar") -Value "amd-test" -NoNewline
        $query = { @([pscustomobject]@{ Name = "AMD Radeon Test"; AdapterCompatibility = "Advanced Micro Devices, Inc." }) }
        $code = Invoke-GpuGuard -ModsPath $mods -AdapterQuery $query
        Assert-True ($code -eq 0) "AMD scenario returned exit code $code"
        Assert-True (Test-Path -LiteralPath (Join-Path $mods "nvidium-forge.jar.disabled")) "AMD scenario did not disable the versioned Nvidium jar"
        $scenarios++
    } finally { Remove-Item -LiteralPath $mods -Recurse -Force }

    # Query failure: fail closed and leave all jars untouched.
    $mods = New-TestModsDirectory
    try {
        Set-Content -LiteralPath (Join-Path $mods "nvidium.jar") -Value "query-failure-test" -NoNewline
        $query = { throw "Simulated CIM query failure" }
        $code = Invoke-GpuGuard -ModsPath $mods -AdapterQuery $query
        Assert-True ($code -eq 1) "CIM failure scenario should return 1, got $code"
        Assert-True (Test-Path -LiteralPath (Join-Path $mods "nvidium.jar")) "CIM failure scenario changed the active Nvidium file"
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $mods "nvidium.jar.disabled"))) "CIM failure scenario created a disabled file"
        $scenarios++
    } finally { Remove-Item -LiteralPath $mods -Recurse -Force }

    # A pre-existing destination must not be overwritten.
    $mods = New-TestModsDirectory
    try {
        Set-Content -LiteralPath (Join-Path $mods "nvidium.jar") -Value "original" -NoNewline
        Set-Content -LiteralPath (Join-Path $mods "nvidium.jar.disabled") -Value "pre-existing" -NoNewline
        $query = { @([pscustomobject]@{ Name = "Intel Graphics Test"; AdapterCompatibility = "Intel" }) }
        $code = Invoke-GpuGuard -ModsPath $mods -AdapterQuery $query
        Assert-True ($code -eq 0) "Pre-existing destination scenario returned exit code $code"
        Assert-True ((Get-Content -LiteralPath (Join-Path $mods "nvidium.jar") -Raw) -eq "original") "Pre-existing destination scenario modified the source jar"
        Assert-True ((Get-Content -LiteralPath (Join-Path $mods "nvidium.jar.disabled") -Raw) -eq "pre-existing") "Pre-existing destination scenario overwrote the disabled backup"
        $scenarios++
    } finally { Remove-Item -LiteralPath $mods -Recurse -Force }

    # Missing mods directory is a no-op.
    $missing = Join-Path ([System.IO.Path]::GetTempPath()) ("bureaucracy-gpu-guard-missing-" + [guid]::NewGuid().ToString("N"))
    $query = { @() }
    $code = Invoke-GpuGuard -ModsPath $missing -AdapterQuery $query
    Assert-True ($code -eq 0) "Missing mods directory should be a no-op"
    $scenarios++

    Write-Output "GPU Guard tests passed: $scenarios mocked scenarios."
} finally {
    # Every scenario owns and cleans up its own isolated temporary directory.
}
