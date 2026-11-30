# Vaexil Mod Manager: Duplicate mod ids and self-referencing rules (Feature session brief)

Status: carded 2026-11-28 as Next Up item N in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Duplicate mod ids and self-referencing rules
```

**Paste as the first message:**

```
Handle duplicate ids and self rules in the Mods and Load order views. Read vmm-project-state.md (Next Up N) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `write::apply_order` (crates/backend-smf/src/write.rs:129) compares the sorted current `loadOrder` (duplicates kept) with the order the views send, which `list_mods` (lib.rs:597) and `auto_sort` deduplicate, so a config.json with `["A", "B", "A"]` can never be reordered: `order.mismatch` every time.
- `list_mods` (lib.rs:586) and `find_mod` (308) assume ids are unique across folders: rules go to the first match, both folders get the same load position, and nothing flags the clash.
- `order::edges` (crates/core/src/order.rs:27) skips a rule naming the mod itself, but `broken_rules` (46) reports it, so the warning stays after Auto-sort.
- `Engine::start_pass` (crates/engine/src/lib.rs:389) with `from_current` uses `enabled_order`, which includes load-order ids with no mod folder; `apply_setup` then skips them, so the pass baseline and config.json differ. It also doesn't refuse an active pass (the window hides the buttons, setups.slint:148; other callers can still reach it). Low.

Build:
1. Deduplicate `loadOrder` on the next write (keep the first), with a problem line until then.
2. Give a duplicate id a problem line on every folder that has it, and refuse writes for that id until it is unique.
3. Ignore self rules in `broken_rules` too.
4. Build the pass baseline from installed, readable mods only, and refuse `start_pass` while one is active.
5. Tests.

Done when: a duplicated id is shown and fixable, a self rule warns nowhere, and a pass baseline matches config.json, tested, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
