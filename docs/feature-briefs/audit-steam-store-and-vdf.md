# Vaexil Mod Manager: Steam: the right store for --game, an honest Play-button state, and VDF edge cases (Feature session brief)

Status: carded 2026-11-28 as Next Up item O in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Steam: the right store for --game, an honest Play-button state, and VDF edge cases
```

**Paste as the first message:**

```
Fix Steam detection and VDF handling in core and the engine. Read vmm-project-state.md (Next Up O) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `Engine::pick_game` (crates/engine/src/contract.rs:131) returns `Store::Folder` for any `--game` folder, even one `installs()` found under Steam, so `vmm play --game <steam folder>` refuses with `launch.unsupported`.
- `steam_play_view` (crates/engine/src/steam_play.rs:172) sets `connected` from `is_ours`, which checks only the file name and `--steam-play`, so launch options naming a moved or old `vaexil-mod-manager.exe` still read as connected with no problem.
- `read_vdf` (crates/core/src/steam/library.rs:39) keeps a UTF-8 BOM, and `vdf::tokenize` doesn't skip it, so a BOM-prefixed file reads as no Steam library (the JSON readers strip it).
- Plausible, not run: `set_launch_options` (crates/core/src/steam/launch_options.rs:67, 80) inserts before the opening brace when an app's braces share one line (Steam's own writer never does that); `Value::get` (vdf.rs:36) takes the first case-insensitive match, so a file with both `software` and `Software` sections is refused; `vdf::escape` (172) escapes only `\` and `"` while `tokenize` decodes `\n` and `\t`.

Build:
1. In `pick_game`, use the found install (and its store) when the folder matches one.
2. In `steam_play_view`, compare the program in the launch options with this app's exe and report a problem when they differ.
3. Skip a BOM in `read_vdf`; insert after the opening brace; search all case-insensitive matches in `path`; escape newline and tab.
4. Tests for each.

Done when: vmm play --game on a Steam folder starts through Steam, a stale Play hook shows a problem, and the VDF cases are tested, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
