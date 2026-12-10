[CmdletBinding()]
param([string]$Source3mf)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ($Source3mf) { $Source3mf = (Resolve-Path -LiteralPath $Source3mf).Path }
Push-Location $root
try {
    cargo fmt --all -- --check
    if ($LASTEXITCODE) { throw 'cargo fmt failed' }
    cargo test --locked -p yzipper-reference
    if ($LASTEXITCODE) { throw 'Reference geometry tests failed' }
    cargo build --locked --release -p yzipper-reference --target wasm32-unknown-unknown --lib
    if ($LASTEXITCODE) { throw 'Reference WASM build failed' }
    $metadata = cargo metadata --locked --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'cargo metadata failed' }
    $module = 'plugin/y-zipper-original/y-zipper-original.wasm'
    $wasm = Join-Path $metadata.target_directory 'wasm32-unknown-unknown/release/yzipper_reference.wasm'
    wasm-tools component new $wasm -o $module
    if ($LASTEXITCODE) { throw 'WASM component encoding failed' }

    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    $manifest = 'plugin/y-zipper-original/plugin.json'
    $version = (Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json).version
    $notices = Join-Path $dist 'ORIGINAL-THIRD-PARTY-NOTICES.txt'
    $dependencies = cargo tree --locked -p yzipper-reference --target wasm32-unknown-unknown --edges normal --prefix none --format '{p}'
    if ($LASTEXITCODE) { throw 'cargo tree failed' }
    $sections = foreach ($package in $metadata.packages) {
        if (!$package.source -or !($dependencies -match "^$([regex]::Escape($package.name)) v$([regex]::Escape($package.version))( |$)")) { continue }
        "$($package.name) $($package.version) ($($package.license))"
        $directory = Split-Path -Parent $package.manifest_path
        foreach ($license in Get-ChildItem -LiteralPath $directory -File | Where-Object Name -Match '^(LICEN[CS]E|COPYING|NOTICE)') {
            $license.Name
            Get-Content -LiteralPath $license.FullName -Raw
        }
    }
    $sections | Set-Content -LiteralPath $notices -Encoding utf8
    $archive = Join-Path $dist "y-zipper-original-$version.zip"
    Compress-Archive -LiteralPath @($manifest, $module, 'LICENSE', 'THIRD-PARTY-NOTICES.txt', $notices) -DestinationPath $archive -Force
    solidcraft-cli plugin check $archive
    if ($LASTEXITCODE) { throw 'SolidCraft package check failed' }
    if ($Source3mf) {
        $env:YZIPPER_ORIGINAL_3MF = $Source3mf
        try {
            cargo test --locked --release -p yzipper-reference -- --ignored
            if ($LASTEXITCODE) { throw 'Author model comparison failed' }
            node scripts/verify-original.mjs $archive $Source3mf
            if ($LASTEXITCODE) { throw 'SolidCraft reference importer verification failed' }
        } finally {
            Remove-Item Env:YZIPPER_ORIGINAL_3MF -ErrorAction SilentlyContinue
        }
    }
    Write-Output $archive
} finally {
    Pop-Location
}
