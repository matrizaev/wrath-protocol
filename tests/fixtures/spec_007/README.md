# SPEC-007: implemented login stream-boundary fixtures

Build12340/login8. Production framing is implemented in `login::framing`; public
acceptance tests are in `tests/spec_007.rs`. [Explicit stream witnesses](native-cases.md) contain complete
concatenations plus unknown/wrong-direction inputs, with exact per-packet consumed
lengths. They are not a universal login-header format.

[Native/two-source evidence](../../../docs/evidence/login-native-12340.md) freezes
16 directional pairs/11 opcodes, including native survey04. Source candidates
with padded generic failures are overridden by inspected native selectors:
S01 result4 consumes4/otherfailure2, S03 success4/anyfailure2.

`tests/spec_007.rs` explicitly selects every literal fixture path from SPEC-001..006,
checks all16 directional message/opcode entries, exact sizes and semantic fields, every
split of each fixture, repeated incomplete inspection, all same-direction
representative packet pairs, three-packet streams, payload opcode-looking bytes,
exact trailing, malformed/incomplete distinctions, and typed child-error
mapping for malformed family fixtures. No caller buffering,
phase/session ownership, trial-decoder fallback or prefix-state mutation.
Data files are synthetic, not captures. Arbitrary-input properties run; fuzz
infrastructure remains absent and no fuzz assurance is claimed.

[Owning plan](../../../.codex/spec-007-implementation-plan.md).
