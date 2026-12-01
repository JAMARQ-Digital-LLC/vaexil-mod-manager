# Contributing

Bug reports and pull requests are welcome. Vaexil Mod Manager drives the official Simple Mod Framework and never changes it, so most of the work is in reading SMF's files carefully and showing them clearly.

## Before you start

- For anything bigger than a fix, open an issue first so we can agree on the approach.
- Read the [safety model](docs/safety-model.md). Changes must keep its promises:
  - never change SMF's own code or the files it ships, and never send anything to SMF's authors ([ADR 0001](docs/adr/0001-drive-official-smf.md));
  - write only what the safety model lists, and update it in the same pull request as any new write;
  - make no network connections beyond what the safety model lists (GitHub, through WinHTTP, for update checks and downloads);
  - need no admin rights.
- Design decisions are recorded in [docs/adr](docs/adr). The look comes from the Vaexil theme in `crates/app/ui/theme.slint`, which is copied unchanged from Modlist Launcher (ADR 0002). Use its components and `Theme` tokens rather than new colours, and do not edit that file here; change it in Modlist Launcher and copy it again.
- The workspace is split by job (ADR 0003): `crates/core` (`vmm-core`) is the shared contract (the `Backend` trait in `backend.rs`, `VmmError` and its stable codes in `error.rs`, game discovery, load-order logic); `crates/backend-smf` (`vmm-backend-smf`) is the SMF backend; `crates/engine` (`vmm-engine`) is every operation front ends share; `crates/app` is the window. The window calls the engine, never a backend's own functions for its behaviour.

## Working on it

You need Rust through rustup (MSVC; `rust-toolchain.toml` pins the version, with clippy and rustfmt), Visual Studio Build Tools, PowerShell 7 and [`just`](https://just.systems). A debug build, or any build from a worktree, is a dev build: its data folder is `%LOCALAPPDATA%\Vaexil Mod Manager Dev`, it finds no game, Steam or AI app except the folders named below, and it never checks for or installs updates. Run it in scratch mode: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway folders in `VAEXIL_MOD_MANAGER_DATA_DIR`, `VAEXIL_MOD_MANAGER_GAME`, `VAEXIL_MOD_MANAGER_STEAM` and `VAEXIL_MOD_MANAGER_AI_APPS` (`scripts/smoke-minimize-restore.ps1` shows how to make a fake game). Scratch refuses, rather than warns, a folder that is missing or inside `%LOCALAPPDATA%\Vaexil Mod Manager` (or `... Dev`), `%APPDATA%`, the real Steam or an AI app's own folders (and a data folder anywhere in `%LOCALAPPDATA%` but `Temp`, in `~/.config/jamarq` or in any folder named `Vaexil Mod Manager`), refuses the network, PATH changes and `steam://` links, and makes the data folder private to you. The engine's own tests always run as scratch; `cargo test --workspace` and both smoke scripts set it. Never run a test against the installed app's data, the real game or Steam.

```powershell
just verify           # format check, the engine-only check, clippy -D warnings, tests, schema, release-check, release build
just verify-scratch   # the same from a fresh scratch folder, then both smoke tests
cargo fmt --all
cargo run -p vmm-cli -- schema --out schema   # after changing a --json shape; commit the result
```

The recipes are the fleet's script names (`justfile`; agentic-instructions `docs/desktop-app-standard.md`, section 4), with `-` for the standard's `:`: also `dev`, `build-desktop`, `package-desktop` and `release-check`. `just verify` sets scratch mode and four throwaway folders itself. The scratch rules shared with the other JAMARQ apps come from the app kit's `scratch-guard`, copied unchanged into `crates/engine/src/scratch_guard/` with its record `crates/engine/scratch-guard.sha256`; its own test fails if the copy is edited, so change it in `jamarq-app-kit` and copy it again.

CI's `verify` job runs `just verify` and both smoke tests on every pull request, and uploads the smoke tests' screenshots; its `security` job runs `cargo deny check`. `verify` fails when `schema/` doesn't match the code. A change to a `--json` shape that could break a reader bumps `SCHEMA_VERSION` in `crates/core/src/schema.rs`. The command line's golden files are in `crates/cli/tests/golden/`; to accept a deliberate change, run its tests with `VMM_UPDATE_GOLDEN=1` and review the diff. Test clicks with the mouse, not only with UI Automation's Invoke, which skips the mouse path. `cargo deny` bans HTTP and TLS crates and rejects yanked or vulnerable ones. Both CI checks (`verify` and `security`) must pass before a pull request can merge. A pull request that changes only root Markdown, Markdown under `docs/` or `LICENSE` skips both checks, which then pass as skipped; a `.github/` change always runs them.

- Keep each pull request to one change.
- Add tests for behaviour that can be tested. Logic belongs in the crate that owns it (core, a backend, or the engine), where it is unit tested; the window only turns the engine's answers into what it shows.
- For UI changes:
  - check light and dark mode;
  - check keyboard use: Tab, Space/Enter;
  - check that controls have screen-reader labels, and that a long mod list stays reachable, since only rows scrolled into view are exposed to screen readers.
- Update the README or docs when behaviour changes.

## License

By contributing you agree that your work is licensed under [GPL-3.0-only](LICENSE), like the rest of the project.
