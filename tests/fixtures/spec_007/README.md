# SPEC-007: reviewed login stream boundaries

Build12340/login8. [Explicit stream witnesses](native-cases.md) contain complete
concatenations plus unknown/wrong-direction inputs, with exact per-packet consumed
lengths. They are not a universal login-header format.

[Native/two-source evidence](../../../docs/evidence/login-native-12340.md) freezes
16 directional pairs/11 opcodes, including native survey04. Source candidates
with padded generic failures are overridden by inspected native selectors:
S01 result4 consumes4/otherfailure2, S03 success4/anyfailure2.

Future tests explicitly enumerate reviewed packets from SPEC-001..006; every split,
reinspection, all same-direction representative pairs, payload opcode-looking
bytes, exact trailing and malformed/incomplete distinctions. No caller buffering,
phase/session ownership, trial-decoder fallback or prefix-state mutation.
Data files are synthetic, not executable tests/captures. Fuzz absent.

[Owning plan](../../../.codex/spec-007-implementation-plan.md).
