# Vaexil Mod Manager: CLI and MCP plan lookup, flag parsing, error reporting and deploy tests (Feature session brief)

Status: carded 2026-11-29 as Next Up item S in `vmm-project-state.md`, from the 2026-11 second-opinion audit (credit job 39, `fronts-cli-scripts` rerun), every finding checked against the code at be44e32. Not started.

**Title line:**

```
Vaexil Mod Manager: CLI and MCP plan lookup, flag parsing, error reporting and deploy tests
```

**Paste as the first message:**

```
Fix CLI and MCP front-end bugs in `crates/cli` (`apply_plan` game resolution, boolean flag `=value` handling, `--help` on subcommands, and swallowed `pick_game` errors) and add tests for CLI/MCP deploy and update commands. Read vmm-project-state.md (Next Up S) first.

Facts, checked 2026-11-29 by reading main at be44e32 (the 2026-11 second-opinion audit, credit job 39; all confirmed by reading the code; no fix made):
- MCP `apply_plan` (`crates/cli/src/mcp.rs:356`) always calls `e.pick_game(folder.as_deref())` instead of `e.plan_game(&a.plan_id)` when `game` is omitted, unlike `vmm apply` (`crates/cli/src/main.rs:554-557`) and contradicting `INSTRUCTIONS` (`mcp.rs:41-42`), which tell clients to pass only `planId` and `request`.
- `parse()` (`crates/cli/src/main.rs:141-166`) splits `--flag=value` for every long flag but only rejects inline values on `--json` and `--yes` (`150`), silently ignoring `=false` on `--deploy`, `--no-deploy`, `--from-current`, `--help`, and `--version`.
- `parse()` (`main.rs:155-156`) inserts `"help"` or `"version"` at index 0 of `args.words`, while `run()` (`248-249`) only matches single-word `["help"]` and `["version"]`, so `vmm plan --help` or `vmm help plan` fails at line 572 with `Unknown command "help"`.
- `vmm setups` (`main.rs:332-337`) and MCP tools `get_smf_update` (`mcp.rs:275`), `get_setups` (`288`), and `get_deploy_status` (`323`) call `e.pick_game(...).ok()`, silently swallowing `game.not_found` errors even when an explicit invalid `--game` or `game` path is passed (unlike `diagnose` and `status`).
- `crates/cli/tests/golden.rs:18, 166-171` uses a 0-byte `Deploy.exe` and only tests argument-refusal cases; `vmm deploy --yes` (`main.rs:513-533`) and `vmm play --deploy --yes` (`485-507`, including exit code 6 / aborting launch on deploy failure) are untested.
- `crates/cli/tests/mcp.rs:177-180` only tests `start_deploy` with `aiChanges` off (`ai.changes_off`) and never calls `get_deploy_status` or tests `start_deploy` with `aiChanges` on, leaving `self.progress` sharing (`mcp.rs:300-325`) untested.
- Neither `golden.rs` nor `mcp.rs` tests `vmm update` (`main.rs:393-461`) or `vmm smf` (`338-392`), including their `--yes` confirmation checks.

Build:
1. Resolve `e.plan_game(&a.plan_id)` in MCP `apply_plan` when `game` is omitted, matching `vmm apply`.
2. Reject inline `=value` on all boolean flags (`--deploy`, `--no-deploy`, `--from-current`, `--help`, `--version`) in `parse()`.
3. Handle `--help` / `help <subcommand>` cleanly instead of failing with `Unknown command "help"`.
4. Return `game.not_found` (or the `pick_game` error) in `vmm setups` and MCP `get_smf_update`/`get_setups`/`get_deploy_status` whenever an explicit `--game`/`game` argument was supplied.
5. Add golden/MCP tests covering `vmm deploy --yes`, `vmm play --deploy --yes` (including failure abort/exit 6), MCP `start_deploy` (enabled) + `get_deploy_status`, and `vmm update`/`vmm smf` `--yes` checks using `fake-deploy` / offline fixtures.

Done when: all four CLI/MCP bugs are fixed, the new tests pass in `cargo test --workspace`, `schema/` stays in sync, and the PR is open. Work in scratch mode only (`VAEXIL_MOD_MANAGER_SCRATCH=1` with throwaway `_DATA_DIR`, `_GAME`, `_STEAM` and `_AI_APPS`). Run CONTRIBUTING.md's checks (fmt, clippy `-D warnings`, `cargo test --workspace`, schema check, both smoke scripts on Windows). One PR from your own worktree; don't install anything. Remove this item from `## Next Up` in vmm-project-state.md and update the plan page https://claude.ai/artifact/HBDVnjvCrkyQsY7Bak28Dm before finishing.
```
