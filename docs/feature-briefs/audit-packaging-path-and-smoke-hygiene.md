# Vaexil Mod Manager: Packaging, PATH quoting and smoke-script hygiene (Feature session brief)

Status: carded 2026-11-29 as Next Up item T in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39, `fronts-app` and `fronts-cli-scripts` reruns), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Packaging, PATH quoting and smoke-script hygiene
```

**Paste as the first message:**

```
Fix low-severity packaging, installer rollback, smoke-script, docs, and HKCU PATH hygiene issues found in the front-ends audit. Read vmm-project-state.md (Next Up T) first.

Facts, checked 2026-11-29 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; all confirmed by reading the code; no fix made):
- `SetAsideIfInUse` (`packaging/installer.iss:102-114`) calls `DeleteFile(Path)` during `CurStep = ssInstall` before Inno Setup's `[Files]` phase backs up existing binaries, permanently deleting idle `vmm.exe` and `vaexil-mod-manager.exe` so rollback cannot restore them if extraction fails or is cancelled.
- `scripts/package.ps1:67` calls `[System.IO.Compression.ZipFile]::OpenRead($zip)` without disposing the returned `ZipArchive`, leaving the zip file handle open until .NET GC runs and risking `Remove-Item` failure at line 62 on a second run in the same session.
- `scripts/smoke-mouse-clicks.ps1:151-164` launches `vaexil-mod-manager.exe --version` before setting `VAEXIL_MOD_MANAGER_SCRATCH=1` and the four throwaway override folders (`191-205`), failing if the caller's environment has scratch set without all four vars (`scratch::check` runs before `--version` at `crates/app/src/main.rs:17`).
- `CONTRIBUTING.md:24-27` and `README.md:59-64` omit `--example fake-deploy` before `./scripts/smoke-mouse-clicks.ps1`, whereas `smoke-mouse-clicks.ps1:173-174` throws if `target\release\examples\fake-deploy.exe` has not been built.
- `crates/app/src/cli_path.rs:15-36` splits `HKCU\Environment\Path` on `;` without handling quoted entries containing `;` or stripping surrounding quotes during comparison; lines 142-165 test only `with_folder`/`without_folder`/`contains` on simple paths and omit tests for `on_user_path` and `change_user_path` (including `scratch::check_real_settings`).

Build:
1. In `packaging/installer.iss`, only rename an actually in-use binary (never `DeleteFile` an idle one before `[Files]`) so Inno Setup rollback keeps existing binaries intact.
2. Dispose the `ZipArchive` in a `try { ... } finally { $archive.Dispose() }` block in `scripts/package.ps1`.
3. Set the scratch env vars before running `--version` in `scripts/smoke-mouse-clicks.ps1`, and add `--example fake-deploy` to the smoke-test instructions in `CONTRIBUTING.md` and `README.md`.
4. Handle quoted `;` entries in `crates/app/src/cli_path.rs` and add unit tests covering quoted paths and `scratch::check_real_settings` refusal in `change_user_path`.

Done when: all five hygiene items are fixed, tests and smoke scripts pass, and the PR is open. Work in scratch mode only (`VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`). Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, schema check, both smoke scripts on Windows). One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
