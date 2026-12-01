# The version agrees everywhere it is written (`just release-check`;
# agentic-instructions docs/desktop-app-standard.md, section 4): the
# workspace version is MAJOR.MINOR.PATCH, every member crate takes it, the
# path entries in [workspace.dependencies] name it, and Cargo.lock records it
# for every member. release.yml tags main's head as v<that version>.
#
# Installers stay unsigned until the owner takes up Authenticode (ADR-A04),
# so there is no signature to check here.
#
#   ./scripts/release-check.ps1
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$problems = @()

$members = (cargo metadata --no-deps --format-version 1 --locked --manifest-path (Join-Path $root 'Cargo.toml') | ConvertFrom-Json).packages
if ($LASTEXITCODE -ne 0) { throw 'cargo metadata --locked failed: Cargo.lock is out of date or unreadable.' }
$version = $members | Where-Object name -eq 'vaexil-mod-manager' | Select-Object -ExpandProperty version
if ($version -notmatch '^\d+\.\d+\.\d+$') { $problems += "The workspace version $version is not MAJOR.MINOR.PATCH." }

foreach ($m in $members) {
    if ($m.version -ne $version) { $problems += "$($m.name) is $($m.version), not the workspace's $version." }
    $text = [IO.File]::ReadAllText($m.manifest_path)
    if ($text -notmatch '(?m)^version\.workspace = true\r?$') { $problems += "$($m.name) does not take version.workspace." }
}

$toml = [IO.File]::ReadAllText((Join-Path $root 'Cargo.toml'))
foreach ($entry in [regex]::Matches($toml, '(?m)^(vmm-[a-z-]+) = \{ path = "[^"]+", version = "([^"]+)" \}')) {
    if ($entry.Groups[2].Value -ne $version) {
        $problems += "[workspace.dependencies] $($entry.Groups[1].Value) names $($entry.Groups[2].Value), not $version."
    }
}

$lock = [IO.File]::ReadAllText((Join-Path $root 'Cargo.lock'))
foreach ($m in $members) {
    $at = [regex]::Match($lock, '(?m)^name = "' + [regex]::Escape($m.name) + '"\r?\nversion = "([^"]+)"')
    if (-not $at.Success) { $problems += "Cargo.lock has no entry for $($m.name)." }
    elseif ($at.Groups[1].Value -ne $version) { $problems += "Cargo.lock records $($m.name) $($at.Groups[1].Value), not $version." }
}

if ($problems) {
    $problems | ForEach-Object { "release-check: $_" }
    exit 1
}
"release-check: $version agrees in Cargo.toml, every member crate and Cargo.lock"
exit 0
