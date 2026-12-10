[CmdletBinding()]
param([switch]$SkipMcp)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo fmt --all -- --check
    if ($LASTEXITCODE) { throw 'cargo fmt failed' }
    cargo test --locked --workspace
    if ($LASTEXITCODE) { throw 'cargo test failed' }

    $metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'cargo metadata failed' }
    cargo build --locked --release --target wasm32-unknown-unknown
    if ($LASTEXITCODE) { throw 'WASM build failed' }
    $package = Join-Path $root 'plugin/y-zipper'
    $module = Join-Path $package 'y-zipper.wasm'
    $wasm = Join-Path $metadata.target_directory 'wasm32-unknown-unknown/release/yzipper_solidcraft.wasm'
    wasm-tools component new $wasm -o $module
    if ($LASTEXITCODE) { throw 'WASM component encoding failed' }

    solidcraft-cli plugin check $package
    if ($LASTEXITCODE) { throw 'SolidCraft package check failed' }
    solidcraft-cli plugin test $package --require-cases
    if ($LASTEXITCODE) { throw 'SolidCraft plugin integration tests failed' }

    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    $manifest = Join-Path $package 'plugin.json'
    $version = (Get-Content $manifest -Raw | ConvertFrom-Json).version
    $license = Join-Path $root 'LICENSE'
    $notices = Join-Path $root 'THIRD-PARTY-NOTICES.txt'
    $archive = Join-Path $dist "y-zipper-$version.zip"
    Compress-Archive -LiteralPath @($manifest, $module, $license, $notices) -DestinationPath $archive -Force
    solidcraft-cli plugin check $archive
    if ($LASTEXITCODE) { throw 'SolidCraft archive check failed' }
    if (!$SkipMcp) {
        node scripts/verify-mcp.mjs $archive
        if ($LASTEXITCODE) { throw 'SolidCraft MCP integration tests failed' }
    }
    Write-Output $archive
} finally {
    Pop-Location
}
