# The fleet's script names (agentic-instructions docs/desktop-app-standard.md,
# section 4), as just recipes. A recipe name can't hold a colon, so the
# standard's `verify:scratch` and `release:check` are `verify-scratch` and
# `release-check` here, as in the other Slint and native apps. Windows only:
# every recipe runs in PowerShell 7.

set windows-shell := ["pwsh", "-NoLogo", "-NoProfile", "-Command"]
set shell := ["pwsh", "-NoLogo", "-NoProfile", "-Command"]

default:
    @just --list

# Everything CI's verify job checks before its smoke tests, in scratch.
verify:
    ./scripts/verify.ps1

# verify from a fresh scratch folder, then both smoke tests on a fake game.
verify-scratch:
    ./scripts/verify.ps1 -Fresh
    ./scripts/smoke-minimize-restore.ps1
    ./scripts/smoke-mouse-clicks.ps1

# The window as a debug build, which is always a dev build with its own data.
dev:
    cargo run -p vaexil-mod-manager

# Release builds of the window and vmm.exe.
build-desktop:
    cargo build --release --locked -p vaexil-mod-manager -p vmm-cli

# The portable zip and the Inno Setup installer, as release.yml makes them.
package-desktop:
    ./scripts/package.ps1

# The version agrees in Cargo.toml, every member crate and Cargo.lock.
release-check:
    ./scripts/release-check.ps1
