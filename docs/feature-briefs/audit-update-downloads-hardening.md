# Vaexil Mod Manager: Self-update URL check and tests for both downloaders (Feature session brief)

Status: carded 2026-11-28 as Next Up item L in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: Self-update URL check and tests for both downloaders
```

**Paste as the first message:**

```
Harden the release-feed URL check and cover the download paths with tests. Read vmm-project-state.md (Next Up L) and docs/safety-model.md first.

Facts, checked 2026-11-28 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; each was found by the audit and confirmed by reading the code unless marked plausible, which means read but not run; no fix made):
- `app_update::parse` (crates/engine/src/app_update.rs:87) accepts any URL that starts with `https://github.com/JAMARQ-Digital-LLC/jamarq-releases/releases/download/vaexil-mod-manager-v` and ends in `-setup.exe`, so `.../vaexil-mod-manager-v0.2.0/../../../../../other/repo/releases/download/v1/x-setup.exe` passes. Plausible, not run: whether WinHTTP collapses the segments wasn't tried. It needs a tampered release.json, which also names the SHA-256, so this is defence in depth, not a hole by itself.
- `app_update::download` (142: SHA-256 check, delete on mismatch, old installers removed) has no test; the tests cover parse, is_newer, check_with and installer_args only. `scratch::check_self_update` refuses in every test, and there is no injectable fetch, as `check_with` has.
- `smf_update::run` (crates/engine/src/smf_update.rs:192: zip SHA-256, delete on mismatch, the marker, learned hashes) has no test. backend-smf's update.rs tests do cover choosing the release with the hold, applying with backups, rollback and zip-slip.
- `Engine::set_aside_stale_thumbs` (crates/engine/src/lib.rs:483: copy to smf-backups, then delete from SMF's folder) has no test; thumbs.rs tests cover only reading and the stale decision.

Build:
1. In `parse`, parse the URL's path, refuse `.`/`..` segments, `%2e`, `?` and `#`, and require exactly `<TRUSTED><X.Y.Z>/VaexilModManager-<X.Y.Z>-setup.exe` with the manifest's own version.
2. Split `download` and `smf_update::run` into a fetch-injected inner function (as `check_with`) and test match, mismatch-deletes and old-file cleanup with a local file.
3. Test `set_aside_stale_thumbs` with a fake older cleanThumbs.dat (the h6xtea read can be faked through a seam).

Done when: a dot-segment URL is refused, and both downloaders' mismatch paths and the thumbs set-aside are tested, all without network, and the PR is open. Work in scratch mode only (CONTRIBUTING.md: `VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`), never against the installed app, the real HITMAN folder or Steam. Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, the schema check, both smoke scripts on Windows). Any new write updates `docs/safety-model.md` in the same PR. One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
