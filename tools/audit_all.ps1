$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

cargo fmt --manifest-path tools/meta_chain/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "cargo fmt failed" }

cargo fmt --manifest-path tools/meta_chain/Cargo.toml -- --check
if ($LASTEXITCODE -ne 0) { throw "cargo fmt failed" }

cargo clippy --manifest-path tools/meta_chain/Cargo.toml --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }

cargo test --manifest-path tools/meta_chain/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }

cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --audit
if ($LASTEXITCODE -ne 0) { throw "Meta-Chain audit failed" }

cargo fmt --manifest-path tools/validator/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "Validator formatting failed" }

cargo fmt --manifest-path tools/validator/Cargo.toml -- --check
if ($LASTEXITCODE -ne 0) { throw "Validator formatting check failed" }

cargo clippy --manifest-path tools/validator/Cargo.toml --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "Validator Clippy failed" }

cargo test --manifest-path tools/validator/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "Validator tests failed" }

cargo run --manifest-path tools/validator/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "Offline repository validator failed" }

cargo fmt --manifest-path tools/native_kernel/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw "Native kernel formatting failed" }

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
