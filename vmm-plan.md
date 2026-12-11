<!-- This is Vaexil Mod Manager's Atlas plan: Atlas generates the facts; update this file together with vmm-project-state.md. -->

# Atlas Plan

## Now

Vaexil Mod Manager is a Windows app that manages mods for HITMAN through the official Simple Mod Framework, without ever changing the framework itself. It updates itself from the JAMARQ releases feed. Recent work was housekeeping: builds on the fleet's pinned tools, the repo instructions, and a yanked dependency fix.

### Your next steps

1. Nothing is waiting on you right now.
2. When you are ready for the next feature work, say go on card B (undo and confirm for one-click actions). It comes first because it protects your mod setups.

### Open decisions

- **Order of the next cards:** you chose "current defaults" on 2026-11-18: B, C and D first, then E to H alongside the next release work. Default: keep that order.

## Next

The first three cards come from the QA tour: undo and confirm for one-click actions, handling big mod libraries, and fixing look and layout problems. After them come plain words, screen-reader support, command-line polish and a warning when the deploy goes quiet. The later cards (I to U) are fixes from the November second-opinion audit and build hygiene.

## Roadmap

The app is still growing toward a manager that any assistant can drive, but that part of the plan is built. What is left is polish and hardening.

## Reference

- It uses only the framework's config file, the Mods folder and its deploy program. It never patches or replaces the framework.
- Its look is shared with Modlist Launcher, so a theme change is made in both repos.
- This plan holds only plain words. Versions, cards, history and the stack are shown from their own sources.
