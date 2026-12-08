# Vaexil Mod Manager: Undo and confirm for one-click actions (Feature session brief)

Status: carded from the 2026-11-14 QA tour as Next Up item B in `vmm-project-state.md`; moved into this brief on 2026-12-07. Not started.

**Title line:**

```
Vaexil Mod Manager: Undo and confirm for one-click actions
```

**Paste as the first message:**

```
Read vmm-project-state.md (Next Up B) and docs/safety-model.md first.

The tour's U1, its first priority because it protects mod setups. S1 Delete setup removes it at once (confirm, or an Undo notice; `crates/app/src/gui/wire.rs`). S3 Use replaces the current mods without a word (offer to save them as a setup first). P1 "Start with every mod off" can't be undone (save the mods that were on when a pass starts, offer to put them back when it ends). P2 End pass hides what the pass found (show which batches were good and bad; not in the tour's grouping, added here). ST3 "Put Steam's launch options back" acts at once (the same confirm panel as Connect). X1 A broken `config.json` has no way back (offer "Restore the copy from <time>" from `config-backups`). Any new write updates `docs/safety-model.md` in the same PR. Source: QA tour, 2026-11-14.

The findings are from the QA tour of 2026-11-14 and have not been rechecked since: confirm each against current main before changing it.

Done when: each finding above is fixed or shown to be gone, with a test or smoke check, and the PR is open. Work in scratch mode only (CONTRIBUTING.md), never against the installed app, the real HITMAN folder or Steam, and run CONTRIBUTING.md's checks. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
