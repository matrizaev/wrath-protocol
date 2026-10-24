# SPEC-054 independent achievement body fixtures

Owning spec: [implemented SPEC-054](../../../specs/implemented/SPEC-054-achievements.md).
Source findings: [native/four-source review](../../../docs/evidence/spec-054-review.md).
Each `.hex` file contains only literal octets; bodies exclude opcode and frame
headers. All bytes are synthetic, independently laid out from the reviewed
field contracts, not captures, oracle encoder output, or production codec output.

Pins: build-12340 client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## Accepted independent bodies

| Fixture ID / file | Length | Direction and expected behavior |
| --- | ---: | --- |
| `S054-0468-SC-EARNED-RAW` | 21 | `SMSG_ACHIEVEMENT_EARNED`; packed GUID `0x0102030405060708`, raw ID `0x89ABCDEF`, packed-time bits `0xFEDCBA98`, raw trailing word `0x10203040`. |
| `S054-046A-SC-CRITERIA-RAW` | 38 | `SMSG_CRITERIA_UPDATE`; raw ID `0x89ABCDEF`, high packed counter and player GUIDs, unknown flags `0x81234567`, packed-time `0x7FFFFFFF`, distinct timer words. |
| `S054-046B-CS-QUERY-INSPECT` | 3 | `CMSG_QUERY_INSPECT_ACHIEVEMENTS`; packed GUID `0x0102`. |
| `S054-046C-SC-INSPECT-ONE-RAW` | 44 | `SMSG_RESPOND_INSPECT_ACHIEVEMENTS`; packed inspected-player GUID, one completed record then completed terminator, one progress record then progress terminator. Record order and final fields are distinct. |
| `S054-047D-SC-ALL-EMPTY` | 8 | `SMSG_ALL_ACHIEVEMENT_DATA`; two empty streams, each with its own all-ones terminator. |
| `S054-047D-SC-ALL-ONE-ZERO-COUNTER` | 41 | One completed record and one progress record. Progress criterion ID zero and packed counter GUID zero remain records; zero counter is not the negative-ID terminator. Includes raw flags `0xA5A5A5A5`, all-ones calendar/timer values, and zero elapsed word. |
| `S054-047D-SC-ALL-MULTIPLE-RAW` | 85 | Two completed records then two progress records; max nonnegative signed IDs, high packed counter, raw flags/timers, zero player GUID, and noncanonical completed terminator `0x80000000`. Exact marker is retained and re-encoded. |
| `S054-0498-SC-SERVER-FIRST-LINK-ZERO` | 22 | `SMSG_SERVER_FIRST_ACHIEVEMENT`; raw `Guild` name plus NUL, full GUID, ID, link word zero branch. |
| `S054-0498-SC-SERVER-FIRST-LINK-ONE` | 22 | Same layout; link word one branch. |
| `S054-0498-SC-SERVER-FIRST-U32-LINK` | 22 | Same layout; link word `0xFEDCBA98` verifies native u32 width and raw unknown-value preservation against wowm's u8 candidate. |
| `S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME` | 112 | 95 `a` name octets plus NUL fill native 96-byte destination; full GUID `0x0102030405060708`, achievement `0x89ABCDEF`, and link `0xFEDCBA98` independently cover fixed suffix. |
| `S054-049E-SC-CRITERIA-DELETED-RAW` | 4 | `SMSG_CRITERIA_DELETED`; raw ID `0xF1234567`. |
| `S054-049F-SC-ACHIEVEMENT-DELETED-RAW` | 4 | `SMSG_ACHIEVEMENT_DELETED`; raw ID `0x89ABCDEF`. |

Every accepted fixture is used by `tests/spec_054.rs` for public decoding,
separately constructed encoding against literal bytes, exact encoded-length
agreement, every strict prefix, and forbidden trailing-byte rejection. The
single-file tests also assert record fields, exact stream order, zero values,
and the noncanonical signed terminator.

## Malformed independent bodies

| Fixture ID / file | Length | Expected error / invariant |
| --- | ---: | --- |
| `S054-BAD-ALL-MISSING-COMPLETED-TERMINATOR` | 8 | A completed record is followed by EOF before its signed stream terminator; typed truncation. |
| `S054-BAD-ALL-MISSING-PROGRESS-TERMINATOR` | 4 | Completed terminator is present, but second progress-stream terminator is missing; typed truncation. |
| `S054-BAD-ALL-MISPLACED-COMPLETED-TERMINATOR` | 16 | Completed terminator is followed by completed-record-shaped bytes where progress record is required; progress minimum fails with typed truncation. |
| `S054-BAD-ALL-TRUNCATED-PROGRESS-COUNTER-MINIMUM` | 10 | Progress ID has only two bytes of continuation; 18-byte minimum-after-ID check returns typed truncation before iteration/allocation. |
| `S054-BAD-ALL-TRUNCATED-PROGRESS-TIMING-MINIMUM` | 17 | Progress body has only nine bytes after ID, insufficient for both packed GUIDs and fixed words; typed truncation before field parsing. |
| `S054-BAD-ALL-TRAILING-AFTER-TERMINATORS` | 9 | Nonempty byte follows both complete terminators; complete-body decoder returns typed trailing-byte error. |
| `S054-BAD-0498-SERVER-FIRST-NAME-96-BYTES` | 113 | 96 name-content bytes are followed by NUL and the complete 16-byte fixed suffix; decoder rejects because NUL lies outside native 96-byte destination. |

The independent maximum fixture exercises decode and separately constructed
encode at the server-first native name boundary: 95 content bytes plus NUL
(96 wire bytes) succeeds with a complete, asymmetric fixed suffix. The
independent 113-byte malformed fixture above proves that 96 content bytes are
rejected even with a later NUL and complete fixed suffix. Native trace basis and
helper limits are detailed in the [evidence dossier](../../../docs/evidence/spec-054-review.md).

The arbitrary-input proptest sends up to 511 bytes to every admitted decoder,
checks no panic, and for each success checks semantic re-decode equality and
encoded-length agreement. Shared packed GUID behavior accepts selected zero
bytes and canonicalizes them on encode; exact byte equality is required for the
independently specified canonical fixtures, not for arbitrary noncanonical
packed GUID spellings. No fuzz-infrastructure assurance is claimed.
