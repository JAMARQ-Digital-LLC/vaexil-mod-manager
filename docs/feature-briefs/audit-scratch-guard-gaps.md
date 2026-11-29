# Vaexil Mod Manager: Scratch mode refuses parent folders, plan files for real games and the desktop Claude folder (Feature session brief)

Status: carded 2026-11-28 as Next Up item K in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Scratch mode refuses parent folders, plan files for real games and the desktop Claude folder
```

**Paste as the first message:**

```
Tighten `crates/engine/src/scratch.rs` and the plan path so scratch runs can't touch real folders. Read vmm-project-state.md (Next Up K) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `check_path` (scratch.rs:202) refuses a folder only when it is inside a forbidden one, never when it contains one. With `VAEXIL_MOD_MANAGER_DATA_DIR=%LOCALAPPDATA%` (or `%USERPROFILE%`) the check passes, and `check()` (271) calls `host::prepare_data_dir` on it, which sets a protected DACL with one entry for the current user (no SYSTEM or Administrators) on that whole folder. Read, not run; it needs a developer's typo, which is exactly what scratch is for.
- `Engine::plan_game` (crates/engine/src/contract.rs:705) takes the game from the plan file and never calls `host::game_allowed`, unlike `pick_game` (119), so `vmm apply <id>` in scratch writes to whatever game a plan file names. Plans made in scratch go through `pick_game`, so only a copied or hand-made plan file reaches it.
- `Real::forbidden` (scratch.rs:154) lists `%LOCALAPPDATA%\AnthropicClaude`, but `ai_apps::desktop_claude` (crates/engine/src/ai_apps.rs:156) finds the desktop app's claude.exe under `%LOCALAPPDATA%\Claude-Data`, which isn't forbidden, so `_AI_APPS` pointed there passes and Connect would run the real `claude mcp add --scope user`. (The audit also said the PATH check is missing; it isn't: `check_with`, 255, does it.)

Build:
1. Refuse a scratch folder that is a forbidden folder's parent (or the profile, `%LOCALAPPDATA%` or a drive root), not only one inside it.
2. Call `host::game_allowed` in `plan_game` and in `apply_plan` before anything is read.
3. Add `Claude-Data` to the forbidden list (keep `AnthropicClaude`).
4. Tests in scratch.rs's table for each.

Done when: scratch refuses each of the three cases, tested in scratch.rs, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
