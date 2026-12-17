# AGENTS — SigmaOS-atomic-root

- Preserve `#![forbid(unsafe_code)]` on all Rust files.
- Never add a "revert freeze" or "undo atomic_switch_root" API — operations are intentionally one-way until a new switch.
- cargo test --offline before every commit.
- Keep SlotManager serializable (serde) for persistence across reboots.

## Repository Skill

- Read `.agents/skills/sigmaos-atomic-root-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
