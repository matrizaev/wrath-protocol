# SPEC-010 opcode catalog fixture

`catalog.tsv` records each build-12340 candidate numeric slot, canonical name,
aliases, direction claims, evidence state, and codec state. It is an independent
metadata expectation for public catalog tests, not packet bytes, a native capture,
or proof that every candidate is admitted by the client.

The 1,310 canonical numeric/name pairs were compared against AzerothCore's
`enum Opcodes : uint16` in `src/server/game/Server/Protocol/Opcodes.h` at
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Overlapping gtker names were
compared against `opcode_to_name` and Wrath directional dispatch at
`c649e09477528a36472f8c05baff60c0fc7db4d6`; four alternate gtker names remain
aliases on their single AzerothCore numeric record. Direction/evidence columns
retain the reviewed snapshot in `specs/COVERAGE.md`, including unresolved MSG
candidates and the teleport/calendar disputes. All payload codec states remain
unimplemented.

`tests/spec_010.rs` compares every row against the public production catalog,
checks each numeric slot once, checks aliases do not create duplicate names, and
exercises width, direction, sentinel, extension, and unresolved-state behavior.
