# Windows GPU compatibility pre-flight guard.
# Disables the optional Nvidium client jar on systems without an NVIDIA adapter.
$ErrorActionPreference = "Stop"

function Invoke-GpuGuard {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$ModsPath,
        [Parameter(Mandatory = $true)]
        [scriptblock]$AdapterQuery
    )

    if (-not (Test-Path -LiteralPath $ModsPath -PathType Container)) {
        Write-Host "GPU Guard: mods directory not found; nothing to do."
        return 0
    }

    try {
        $adapters = @(& $AdapterQuery)
    } catch {
        Write-Warning "GPU Guard: unable to query video adapters. Leaving Nvidium unchanged. $($_.Exception.Message)"
        return 1
    }

    $nvidiaPresent = $adapters | Where-Object {
        (($_.Name -as [string]) -match "NVIDIA") -or
        (($_.AdapterCompatibility -as [string]) -match "NVIDIA")
    } | Select-Object -First 1

    if ($null -ne $nvidiaPresent) {
        Write-Host "GPU Guard: NVIDIA adapter detected ($($nvidiaPresent.Name)); Nvidium left unchanged."
        return 0
    }

    $candidates = @(Get-ChildItem -LiteralPath $ModsPath -File -Filter "nvidium*.jar")
    if ($candidates.Count -eq 0) {
        Write-Host "GPU Guard: no Nvidium jar found."
        return 0
    }

    foreach ($candidate in $candidates) {
        if ($candidate.Name -ieq "nvidium.jar") {
            $destination = Join-Path $ModsPath "nvidium.jar.disabled"
        } else {
            $destination = Join-Path $ModsPath ($candidate.Name + ".disabled")
        }

        if (Test-Path -LiteralPath $destination) {
            Write-Warning "GPU Guard: destination already exists; leaving '$($candidate.Name)' untouched: $destination"
            continue
        }

        Move-Item -LiteralPath $candidate.FullName -Destination $destination
        Write-Host "GPU Guard: disabled unsupported optional accelerator '$($candidate.Name)'."
    }

    return 0
}

# Dot-sourcing exposes Invoke-GpuGuard for deterministic tests. Direct script
# execution retains the operational behavior and process exit code.
if ($MyInvocation.InvocationName -ne ".") {
    $scriptRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot "..\..\.."))
    $mods = Join-Path $scriptRoot "mods"
    $adapterQuery = { Get-CimInstance -ClassName Win32_VideoController -ErrorAction Stop }
    exit (Invoke-GpuGuard -ModsPath $mods -AdapterQuery $adapterQuery)
}
