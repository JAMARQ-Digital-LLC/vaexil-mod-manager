# Vaexil Mod Manager: Edits and Play wait for a deploy, an SMF update or the game (Feature session brief)

Status: carded 2026-11-28 as Next Up item J in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Edits and Play wait for a deploy, an SMF update or the game
```

**Paste as the first message:**

```
Gate every config.json write and every launch on the same busy check. Read vmm-project-state.md (Next Up J) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `Engine::set_enabled`, `set_options`, `set_load_order` (crates/engine/src/lib.rs:218-235), `use_setup` and `pass_step` (372) write SMF's config.json with no Deploy.exe or `smf-updating` check, and the window's switch (crates/app/src/gui/mod.rs:83) isn't disabled during a deploy. So a switch flipped while the app's own or a terminal's deploy runs rewrites config.json under Deploy.exe.
- `apply_plan_inner` (crates/engine/src/contract.rs:804) checks Deploy.exe but not `smf_update::updating`.
- `Engine::launch_as_is` (lib.rs:566) calls `check_no_deploy` (586), which checks the SMF update and Deploy.exe but not HITMAN3.exe, then writes the play-as-is marker and opens `steam://rungameid/1659040`. README.md:23 says Deploy and Play refuse while the game runs; `deploy::BLOCKERS` (deploy.rs:24) includes HITMAN3.exe for Deploy.
- `Engine::blocker` (lib.rs:457) ignores `deploy_progress()`. `deploy::start` (deploy.rs:117) returns silently when a deploy is already running, so a second `start_deploy` returns Ok, logs a second `deploy.started`, drops `then_play`, and reruns `set_aside_stale_thumbs` during the deploy (between the worker starting and Deploy.exe showing in the process list).

Build:
1. One engine check used by every config.json write, plan apply, `launch_as_is` and `start_deploy`: the SMF update marker, the app's own deploy in progress, Deploy.exe, and (for launches) HITMAN3.exe, with the existing error codes.
2. Disable the window's switches, Save order, Use and pass buttons while that check fails, with the reason in the band.
3. Tests through the engine with a fake running deploy and a fresh marker.

Done when: no config.json write or launch goes through while a deploy, an SMF update or (for launches) the game is running, tested, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
