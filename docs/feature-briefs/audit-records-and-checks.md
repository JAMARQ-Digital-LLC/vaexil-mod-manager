# Vaexil Mod Manager: AI deploys are journaled, and status checks say what they mean (Feature session brief)

Status: carded 2026-11-28 as Next Up item P in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: AI deploys are journaled, and status checks say what they mean
```

**Paste as the first message:**

```
Close small gaps between what the app records or shows and what happened. Read vmm-project-state.md (Next Up P) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `Engine::start_deploy_as` (crates/engine/src/contract.rs:953-969) requires the AI caller's `request` and then drops it: `start_deploy` logs "Started a deploy." and nothing goes to journal.jsonl. README.md:46 says each change from an AI tool is recorded with the request.
- Plausible, not run: `read_check` (crates/engine/src/ai_apps.rs:318-340) never looks at `out.success` for Gemini CLI, so a failing `gemini mcp list` that still names the server reads as listed or connected.
- `diagnose::tilde` (crates/engine/src/diagnose.rs:28) replaces the profile path anywhere, with no separator boundary, so with `C:\Users\Al` the path `C:\Users\Alice` becomes `~ice`; a trailing separator on USERPROFILE stops any match.
- `deploy::quick_key` (crates/backend-smf/src/deploy.rs:94) leaves out Deploy.exe, which `fingerprint` (163) includes, so the status line can show a stale "up to date" for up to 30 s after an SMF update (Play and Deploy take it fresh). Low.

Build:
1. Journal an AI deploy with caller and request (and log the request in the event).
2. Check `out.success` for Gemini before reading its lines.
3. Match the profile only when followed by a separator or the end, after trimming its trailing separator.
4. Add Deploy.exe's size and time to `quick_key`.
5. Tests for each.

Done when: an MCP deploy shows in journal.jsonl with its request, and the three checks are tested, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
