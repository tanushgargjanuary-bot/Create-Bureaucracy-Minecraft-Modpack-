$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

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

cargo fmt --manifest-path tools/meta_chain/Cargo.toml -- --check
if ($LASTEXITCODE -ne 0) { throw "cargo fmt failed" }

cargo clippy --manifest-path tools/meta_chain/Cargo.toml --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }

cargo test --manifest-path tools/meta_chain/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }

cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --audit
if ($LASTEXITCODE -ne 0) { throw "Meta-Chain audit failed" }

cargo fmt --manifest-path tools/validator/Cargo.toml -- --check
if ($LASTEXITCODE -ne 0) { throw "Validator formatting check failed" }

cargo clippy --manifest-path tools/validator/Cargo.toml --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "Validator Clippy failed" }

cargo test --manifest-path tools/validator/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "Validator tests failed" }

cargo run --manifest-path tools/validator/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "Offline repository validator failed" }

cargo fmt --manifest-path tools/native_kernel/Cargo.toml -- --check
if ($LASTEXITCODE -ne 0) { throw "Native kernel formatting check failed" }

cargo clippy --manifest-path tools/native_kernel/Cargo.toml --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "Native kernel Clippy failed" }

cargo test --manifest-path tools/native_kernel/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "Native kernel tests failed" }

if (Get-Command npx -ErrorAction SilentlyContinue) {
  npx --yes @biomejs/biome@2.6.10 check kubejs/ config/
  if ($LASTEXITCODE -ne 0) { throw "Biome check failed" }
} else {
  Write-Warning "npx unavailable; Biome skipped locally"
}

if (Get-Command taplo -ErrorAction SilentlyContinue) {
  taplo check
  if ($LASTEXITCODE -ne 0) { throw "Taplo check failed" }
} else {
  Write-Warning "taplo unavailable; Taplo skipped locally"
}
