# Vaexil Mod Manager agent notes

## What this is

A Windows-native mod manager for HITMAN World of Assassination that drives the official Simple Mod Framework without changing it. Rust and Slint: `crates/core`, `crates/backend-smf`, `crates/engine`, `crates/cli` (`vmm.exe`, with `vmm mcp`) and `crates/app` (the window). Public repository, GPL-3.0-only.

## Rules

- The fleet rules in agentic-instructions `AGENTS.md` apply, the PR workflow included.
- Read `vmm-project-state.md` first and keep it current; its `Plan artifact:` line names the plan page.
- It follows agentic-instructions `docs/desktop-app-standard.md` (ADR-A01).
- Read `CONTRIBUTING.md` (scratch mode, recipes) and `docs/safety-model.md` before changing behaviour; decisions are in `docs/adr/`.
- Front ends call the engine, never a backend's own functions.

## Verify

Windows only: every recipe runs in PowerShell 7, with the Rust pinned in `rust-toolchain.toml`.

Format, front-end dependency check, clippy, tests, committed schema, release check and release build, in scratch:

```bash
just verify
```

The same from a fresh scratch folder, then both smoke tests on a fake game:

```bash
just verify-scratch
```

After changing a `--json` shape, regenerate the schema and commit it:

```bash
cargo run -p vmm-cli -- schema --out schema
```

CI's required checks are `verify` and `security` (cargo-deny). A docs-only pull request skips both by design.

## Danger list

- **Never change Simple Mod Framework's code or the files it ships** (`docs/adr/0001-drive-official-smf.md`), and never send anything to its authors.
- Any new write goes into `docs/safety-model.md` in the same pull request.
- Test only in scratch mode (`CONTRIBUTING.md`), never against the installed app's data, the real game or Steam.
- AI changes stay off by default: never turn on "Let AI tools make changes".
- `crates/app/ui/theme.slint` is copied unchanged from Modlist Launcher, and `crates/engine/src/scratch_guard/` from the app kit: edit neither here.
- Releases happen only when the owner asks. Never start `release.yml` or install a build from a session.
- Vaexil Simple Mod Framework, which this app replaced, is archived: never clone or build it.
