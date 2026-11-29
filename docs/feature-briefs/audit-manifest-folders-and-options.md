# Vaexil Mod Manager: Mod manifests: content folders stay inside the mod, and options follow SMF (Feature session brief)

Status: carded 2026-11-28 as Next Up item M in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Mod manifests: content folders stay inside the mod, and options follow SMF
```

**Paste as the first message:**

```
Fix how backend-smf reads content folders, option choices and version ranges. Read vmm-project-state.md (Next Up M) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `read_mod` (crates/backend-smf/src/lib.rs:676) keeps a content folder when `!f.contains("..") && !Path::new(f).is_absolute()`. On Windows `\Users` and `C:foo` are not absolute, and `path.join` with a rooted path replaces the mod folder, so `contentFolders: ["\\"]` walks the drive for "replaced by" markers. Read only, but outside the mod.
- `options::describe` (crates/backend-smf/src/options.rs:90) marks a stored option `chosen` even when `needs` is not empty; `read_mod` (lib.rs:661) then counts its `loadBefore`/`loadAfter` and content folders, although SMF drops the option (options.rs:7).
- `Smf::apply_setup` (lib.rs:250) writes a saved setup's options without `options::validate` against the surviving order, so an option whose required mod is gone is written back and a select group gets no usable choice.
- `npm_set` (lib.rs:473) splits the operator at the first digit or `x`/`*`: `v1.2.0` gives operator `v` and the rule is dropped; a word like `max` gives operator `ma` and an empty version, which becomes `*` and matches everything (npm treats both differently).
- A `modOptions` entry that isn't a list of strings (`null`) counts as present in `enable_defaults` (lib.rs:212) and `write::apply` (write.rs:75), so turning the mod on writes no defaults, while `describe` shows the defaults as chosen. Low.

Build:
1. Keep only plain relative content folders: no root, no prefix, no `..`, checked by components.
2. `chosen` only when `needs` is empty; run setups' options through `options::validate`.
3. Strip a leading `v` (and `=`) after the operator; a word that isn't a version or a wildcard never matches.
4. Treat a non-list entry as absent everywhere (any write replaces it).
5. Tests for each, with manifests in the existing fixtures style.

Done when: each case above has a test and the window's markers and rule warnings match what SMF deploys, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
