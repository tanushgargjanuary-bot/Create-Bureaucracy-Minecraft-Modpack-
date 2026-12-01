# Windows GPU compatibility pre-flight guard.
# Disables the optional Nvidium client jar on systems without an NVIDIA adapter.
$ErrorActionPreference = "Stop"

$repoRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot "..\..\.."))
$modsPath = Join-Path $repoRoot "mods"
if (-not (Test-Path -LiteralPath $modsPath -PathType Container)) {
    Write-Host "GPU Guard: mods directory not found; nothing to do."
    exit 0
}

try {
    $adapters = @(Get-CimInstance -ClassName Win32_VideoController -ErrorAction Stop)
} catch {
    Write-Warning "GPU Guard: unable to query video adapters. Leaving Nvidium unchanged. $($_.Exception.Message)"
    exit 1
}

$nvidiaPresent = $adapters | Where-Object {
    (($_.Name -as [string]) -match "NVIDIA") -or
    (($_.AdapterCompatibility -as [string]) -match "NVIDIA")
} | Select-Object -First 1

if ($null -ne $nvidiaPresent) {
    Write-Host "GPU Guard: NVIDIA adapter detected ($($nvidiaPresent.Name)); Nvidium left unchanged."
    exit 0
}

$candidates = @(Get-ChildItem -LiteralPath $modsPath -File -Filter "nvidium*.jar")
if ($candidates.Count -eq 0) {
    Write-Host "GPU Guard: no Nvidium jar found."
    exit 0
}

foreach ($candidate in $candidates) {
    if ($candidate.Name -ieq "nvidium.jar") {
        $destination = Join-Path $modsPath "nvidium.jar.disabled"
    } else {
        $destination = Join-Path $modsPath ($candidate.Name + ".disabled")
    }

    if (Test-Path -LiteralPath $destination) {
        Write-Warning "GPU Guard: destination already exists; leaving '$($candidate.Name)' untouched: $destination"
        continue
    }

    Move-Item -LiteralPath $candidate.FullName -Destination $destination
    Write-Host "GPU Guard: disabled unsupported optional accelerator '$($candidate.Name)'."
}
