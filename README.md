# SigmaOS-atomic-root

**Immutable root filesystem management with A/B boot slots.**

SigmaOS maintains two root filesystem slots (A and B). The inactive slot is
updated atomically; the active pointer is flipped in a single rename operation.
On failure, the system boots from the previous slot automatically — no manual
rollback required.

## Architecture

```
 ┌─────────────────────────────────────────────┐
 │              SlotManager                    │
 │  slot_a: RootSpec { hash, path }            │
 │  slot_b: RootSpec { hash, path }  ← update │
 │  active: A  ──atomic_switch──▶  active: B   │
 └─────────────────────────────────────────────┘
```

## See Also

- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback)
- [SigmaOS-efi-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-efi-boot)
- [SigmaOS-pledge-caps](https://github.com/AaryanSinghChauhan09/SigmaOS-pledge-caps)
