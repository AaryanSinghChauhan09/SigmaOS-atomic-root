# AGENTS — SigmaOS-atomic-root

- Preserve `#![forbid(unsafe_code)]` on all Rust files.
- Never add a "revert freeze" or "undo atomic_switch_root" API — operations are intentionally one-way until a new switch.
- cargo test --offline before every commit.
- Keep SlotManager serializable (serde) for persistence across reboots.

## Repository Skill

- Read `.agents/skills/sigmaos-atomic-root-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
