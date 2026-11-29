# Vaexil Mod Manager: Window close and Steam Play fallback wait for a deploy (Feature session brief)

Status: carded 2026-11-29 as Next Up item Q in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39, `fronts-app` rerun), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Window close and Steam Play fallback wait for a deploy
```

**Paste as the first message:**

```
Block window close during an active deploy, recheck for an active deploy in the Steam Play fallback chooser, and add unit tests for `steam_launch.rs`. Read vmm-project-state.md (Next Up Q, companion to J) and docs/safety-model.md first.

Facts, checked 2026-11-29 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; all confirmed by reading the code; no fix made):
- `crates/app/src/gui/settings.rs:299-310` only refuses window close when `UPDATE_RUNNING` is set and ignores `state.engine.deploy_progress().0`. Closing the window returns from `gui::run()` to `std::process::exit(code)` (`crates/app/src/main.rs:38`), severing `Deploy.exe`'s pipes and skipping `finish_deploy`.
- `crates/app/src/steam_launch.rs:140-143` calls `play(&command)` on `Choice::PlayNow` after a failed deploy without rechecking `engine.check_no_deploy()`, unlike the primary `Choice::PlayNow` branch at lines 128-134. If another deploy starts while the chooser is open, HITMAN launches during the deploy.
- `crates/app/src/steam_launch.rs` (147 lines) has no unit tests and `crates/app` has no integration tests directory, leaving `--steam-play` argument parsing, active-deploy refusal, and fallback branches untested.

Build:
1. Check `state.engine.deploy_progress().0` in the window close handler (`gui/settings.rs`) alongside `UPDATE_RUNNING`, refusing close with a clear notice in the band while a deploy is active.
2. Call `engine.check_no_deploy()` in the failed-deploy `Choice::PlayNow` branch of `steam_launch.rs` before invoking `play(&command)`, matching lines 128-134.
3. Add unit tests for `steam_launch.rs` covering `--steam-play` argument parsing, active-deploy refusal, and fallback choice handling.

Done when: closing the window during a deploy is refused, the Steam Play fallback branch checks for an active deploy, unit tests cover `steam_launch.rs`, and the PR is open. Work in scratch mode only (`VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`). Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, schema check, both smoke scripts on Windows). One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
