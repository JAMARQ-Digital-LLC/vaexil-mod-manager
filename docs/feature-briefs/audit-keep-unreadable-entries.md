# Vaexil Mod Manager: Keep what the app can't read in its own files (Feature session brief)

Status: carded 2026-11-28 as Next Up item I in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Keep what the app can't read in its own files
```

**Paste as the first message:**

```
Make the app's own files keep, or refuse to overwrite, entries it can't read. Read vmm-project-state.md (Next Up I) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `Setups::load` (crates/engine/src/setups.rs:150) reads `setups` only when it is an array, drops each setup `read_setup` can't read (no string `name`, 187), and drops each batch whose `status` `BatchStatus::from_key` doesn't know (`read_pass`, 213), with no error. `Setups::save` (159) writes back only what was read, so the next save of any setup or pass step deletes those entries. setups.json has no backups, unlike config.json. A hand edit, or a file from a newer version with a new batch status, triggers it.
- `deploy::Record::load` (crates/engine/src/deploy.rs:42) turns any `store::load` error into an empty record, so an unreadable deploy-state.json shows as "not deployed yet" and the next deploy overwrites it, against store.rs:3 ("a file that can't be read is an error, and is then never overwritten").
- `Engine::plan_game` (crates/engine/src/contract.rs:703) maps a read or parse error on `plans\<id>.json` to `plan.not_found` ("It may have been applied already").
- `Engine::settings_problem` (crates/engine/src/lib.rs:250) reads the cached settings, refreshed only by `kind_overrides()`, so it can report a stale state. Low.

Build:
1. Make `Setups::load` return `settings.unreadable` (or keep unknown entries verbatim in `rest` and write them back) instead of dropping them; prefer refusing writes, as settings.json does.
2. Make `Record::load` return the error to `diagnose` and refuse to overwrite an unreadable record; make `plan_game` report `io` / `settings.unreadable` for a file that exists.
3. Tests: a setups.json with a setup without a name and a batch with an unknown status survives a save byte for byte (or the save is refused); an unreadable deploy-state.json is not overwritten.

Done when: no save of setups.json or deploy-state.json can delete what it couldn't read, tested, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
