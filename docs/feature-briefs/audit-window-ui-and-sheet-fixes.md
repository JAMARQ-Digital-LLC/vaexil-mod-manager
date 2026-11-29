# Vaexil Mod Manager: Window UI fixes for options, Copy buttons, AI checks, passes and Setups scroll (Feature session brief)

Status: carded 2026-11-29 as Next Up item R in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39, `fronts-app` rerun), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Window UI fixes for options, Copy buttons, AI checks, passes and Setups scroll
```

**Paste as the first message:**

```
Fix confirmed UI state and Slint layout bugs in `crates/app`: option picker selection/dirty tracking, zero-width Copy fields, AI check note clobbering, stale pass picks, Setups sheet scrolling, and two minor drag/note bugs. Read vmm-project-state.md (Next Up R, companion to M) first.

Facts, checked 2026-11-29 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; all confirmed by reading the code; no fix made):
- `Select::enabled()` (`crates/app/src/gui/sheet.rs:44-46`) enables the ComboBox whenever any option in the group is usable; `gui/mod.rs:294-300` lets the user pick an unusable `(needs ... on)` entry, and `EditSheet::chosen()` (`sheet.rs:133-137`) silently drops that group on Save, erasing the prior valid choice.
- `EditSheet::new` (`crates/app/src/gui/sheet.rs:95-101, 124`) initializes `Select.index` to 0 even when no option has `o.chosen == true` (or option 0 is unusable) and computes `original_chosen` from `sheet.chosen()`, so `options_changed()` returns false when saving the displayed default option.
- `RequestRow`'s hidden `TextInput` (`crates/app/ui/settings.slint:412-421`) sets `width: 0px` alongside `wrap: word-wrap` (the exact Slint limitation documented on `diag-field` at lines 756-766: "A zero-width field doesn't copy"), causing Copy buttons in "Requests to try" to fail silently.
- In `crates/app/src/gui/ai_apps.rs:212-220`, `on_ai_confirm` saves and restores the connect/disconnect result note when starting `check(ui, i)`, but when `check`'s background call finishes with `Ok(c)` (`ai_apps.rs:133-136`), `refresh(i, "", false)` overwrites and erases that note (including connect/remove errors).
- `state.pass_picked` (`crates/app/src/gui/wire.rs:226-234`) is only cleared on a successful `on_begin`, never in `on_start` (207), `on_end` (245), or `refresh_extras` (370-390), leaving stale or baseline-promoted mod IDs stuck in `pass_picked` where they cannot be unticked and fail `Pass::begin` (`crates/engine/src/setups.rs:100-102`).
- `SetupsSheet` (`crates/app/ui/setups.slint:52-88`) puts the saved setups list in an unscrollable `VerticalLayout` inside `Sheet` (`crates/app/ui/theme.slint:448, 458`), which clamps panel height to `root.height - 48px` with `clip: true`, clipping lower setups, errors, and Close on overflow.
- `OrderRowView`'s drag `TouchArea` (`crates/app/ui/order.slint:114-126`) resets `root.drag = 0px` on `PointerEventKind.up` only and ignores `PointerEventKind.cancel`, leaving a row displaced if capture is cancelled mid-drag.
- In `crates/app/src/gui/mod.rs:187-197`, when Auto-sort restores an unsaved draft back to the saved order on disk, `set_draft` (`250-253`) clears `state.draft` to `None` (disabling Save), yet `order_note` still appends "Save to keep it."

Build:
1. Prevent `EditSheet` from accepting unusable `(needs ... on)` select options or dropping a valid prior choice on Save, and fix `Select.index` / `original_chosen` initialization when no option is stored as chosen.
2. Give `RequestRow`'s hidden copy `TextInput` non-zero width (matching `diag-field` in `settings.slint`) so Copy works.
3. Preserve connect/disconnect result notes across the follow-up `check()` refresh in `ai_apps.rs`.
4. Clear or prune `state.pass_picked` on `on_start`, `on_end`, and `refresh_extras` (removing any ID no longer eligible for a batch).
5. Wrap the setups list in `SetupsSheet` in a `ScrollView` so errors and Close stay reachable when many setups exist.
6. Reset `root.drag = 0px` on `PointerEventKind.cancel` in `order.slint`, and omit "Save to keep it." when `state.draft` is `None`.
7. Add unit tests for `sheet.rs` and `wire.rs` state transitions; verify `settings.slint` Copy and `SetupsSheet` scroll in scratch mode.

Done when: all eight UI defects are fixed and tested, and the PR is open. Do not modify `theme.slint` unless coordinating with Modlist Launcher and Keeplight. Work in scratch mode only (`VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`). Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, schema check, both smoke scripts on Windows). One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
