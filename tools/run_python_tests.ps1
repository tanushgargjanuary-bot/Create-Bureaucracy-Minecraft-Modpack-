$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
  $pythonLauncher = Get-Command py -ErrorAction SilentlyContinue
  if ($pythonLauncher) {
    $pythonExecutable = $pythonLauncher.Source
    $pythonPrefix = @("-3")
  } else {
    $pythonCommand = Get-Command python -ErrorAction SilentlyContinue
    if (-not $pythonCommand) {
      throw "Python 3.11+ is required for runtime inventory tests"
    }
    $pythonExecutable = $pythonCommand.Source
    $pythonPrefix = @()
  }

  & $pythonExecutable @pythonPrefix -c 'import sys; sys.exit(0 if sys.version_info >= (3, 11) else 1)'
  if ($LASTEXITCODE -ne 0) { throw "Python 3.11+ is required for runtime inventory tests" }

  & $pythonExecutable @pythonPrefix -m py_compile tools/runtime_inventory.py tools/test_runtime_inventory.py
  if ($LASTEXITCODE -ne 0) { throw "Runtime inventory Python compilation failed" }

  & $pythonExecutable @pythonPrefix -m unittest discover -s tools -p "test_*.py" -v
  if ($LASTEXITCODE -ne 0) { throw "Runtime inventory Python tests failed" }
} finally {
  Pop-Location
}
