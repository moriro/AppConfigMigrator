param(
    [Parameter(Position = 0)]
    [string]$Mode = "dev"
)

$ErrorActionPreference = "Stop"

# Ensure Cargo and MinGW64 (when using GNU toolchain) are on PATH
$extraPaths = @(
    "$env:USERPROFILE\.cargo\bin",
    "D:\Apps\_env\mingw64\bin"
)
foreach ($p in $extraPaths) {
    if ((Test-Path $p) -and ($env:PATH -notlike "*$p*")) {
        $env:PATH = "$p;$env:PATH"
    }
}

# Avoid MinGW windres failure when workspace path contains spaces (e.g. "Config Migrator")
if (-not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "acm-cargo-target"
}

switch ($Mode) {
    "dev" {
        npx tauri dev
    }
    "build" {
        npx tauri build
    }
    "test" {
        $debugDir = Join-Path $env:CARGO_TARGET_DIR "debug"
        if ((Test-Path $debugDir) -and ($env:PATH -notlike "*$debugDir*")) {
            $env:PATH = "$debugDir;$env:PATH"
        }
        cargo test --manifest-path src-tauri/Cargo.toml --test core_tests
    }
    "check" {
        cargo check --manifest-path src-tauri/Cargo.toml
    }
    default {
        Write-Error "Unknown mode: $Mode. Use: dev | build | test | check"
    }
}
