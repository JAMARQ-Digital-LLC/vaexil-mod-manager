# Everything CI's `verify` job checks before its smoke tests, as one command
# (`just verify`; agentic-instructions docs/desktop-app-standard.md, section 4).
#
# Scratch-safe by construction: it sets VAEXIL_MOD_MANAGER_SCRATCH=1, the
# network offline and a throwaway folder for each of the data folder, the
# game, Steam and the AI apps, all in a fresh folder in the temp folder, so
# nothing it runs can reach the installed app's data, the real game, Steam
# or the network. -Fresh first clears any VAEXIL_MOD_MANAGER_* variables
# this shell already had (`just verify-scratch`).
#
#   ./scripts/verify.ps1 [-Fresh]
param([switch]$Fresh)

$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

if ($Fresh) {
    Get-ChildItem Env: | Where-Object Name -like 'VAEXIL_MOD_MANAGER_*' | ForEach-Object { Remove-Item "Env:$($_.Name)" }
}

$scratch = Join-Path ([IO.Path]::GetTempPath()) "vaexil-mm-verify-$PID"
$env:VAEXIL_MOD_MANAGER_SCRATCH = '1'
$env:VAEXIL_MOD_MANAGER_NETWORK = 'offline'
foreach ($pair in @(@('DATA_DIR', 'data'), @('GAME', 'game'), @('STEAM', 'steam'), @('AI_APPS', 'ai-apps'))) {
    $name = 'VAEXIL_MOD_MANAGER_' + $pair[0]
    if (-not [Environment]::GetEnvironmentVariable($name)) {
        $dir = Join-Path $scratch $pair[1]
        New-Item -ItemType Directory -Force $dir | Out-Null
        Set-Item "Env:$name" $dir
    }
}

function Step($name, [scriptblock]$run) {
    "== $name"
    & $run
    if ($LASTEXITCODE) { throw "$name failed (exit $LASTEXITCODE)" }
}

try {
    Step 'Format' { cargo fmt --all -- --check }

    # ADR 0003: front ends reach backends only through vmm-engine.
    Step 'Front ends depend on the engine, not on backends' {
        foreach ($front in 'vaexil-mod-manager', 'vmm-cli') {
            $direct = cargo tree -p $front -e normal --depth 1 --locked | Select-String 'vmm-backend-'
            if ($LASTEXITCODE) { return }
            if ($direct) {
                "$front depends on a backend crate directly; go through vmm-engine instead."
                $global:LASTEXITCODE = 1
                return
            }
        }
    }

    Step 'Clippy' { cargo clippy --workspace --all-targets --locked -- -D warnings }
    Step 'Test' { cargo test --workspace --locked }

    # ADR 0003: the JSON contract is committed under schema/ and must match
    # the code. A deliberate change regenerates it with `vmm schema --out schema`.
    Step 'The committed JSON schema matches the code' {
        cargo run --locked -q -p vmm-cli -- schema --out schema | Out-Null
        if ($LASTEXITCODE) { return }
        $changed = git status --porcelain -- schema
        if ($changed) {
            $changed
            git --no-pager diff -- schema
            "schema/ is out of date: run 'cargo run -p vmm-cli -- schema --out schema' and commit it."
            $global:LASTEXITCODE = 1
        }
    }

    Step 'Release check' { & (Join-Path $PSScriptRoot 'release-check.ps1') }
    Step 'Release build' { cargo build --release --locked -p vaexil-mod-manager -p vmm-cli }
} finally {
    Remove-Item -Recurse -Force $scratch -ErrorAction SilentlyContinue
}
"verify passed"
