# SPEC-007: reviewed native-derived additional literals

Build **12340**, login protocol **8**. All files below are **complete login packets**, except concatenated stream witnesses in SPEC-007. Synthetic, independently assembled from literal words/byte runs; no oracle encoder, client execution or capture used. Each row defines read fields/error and independent write expectation (accepted packets only), exact length, direction and branches. Reject cases must not construct a message.

## Provenance and contract

Mandatory wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` definitions/codecs/read/write/size/tests and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` AuthSession.cpp/AuthCodes.h are compared in [native evidence](../../../docs/evidence/login-native-12340.md) and owning plan. Native executable SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; original disassembly resolves differences, not supplemental reconstruction. That dossier identifies per-message functions/VAs, missing AC paths, guard defects and structural versus crypto decisions.

Fixed byte runs named in table: A/public key=00..1F; M/M1/M2=20..33; checksum=40..53; salt=20..3F; CRC salt=40..4F. T1 is `22 11 66 55 44 33 A0 A1 A2 A3` then80..93; T2 is `EF BE 04 03 02 01 D0 D1 D2 D3` thenA0..B3. Each key is exactly30 bytes; those are independent field expectations, not host-struct serialization. Native raw results retain all8 bits; catalog labels do not choose unknown tails.

## Explicit fixture selection

| Stable ID | File | Bytes | Boundary, fields / expected failure |
| --- | --- | ---: | --- |
| L007-SERVER-TWO-FAILURES | [server-two-failures.hex](server-two-failures.hex) | 4 | S→C: logon failure09 consumes2, reconnect failure09 consumes2; exact decode first input returns TrailingBytes at2 rem2. |
| L007-SERVER-FOUR-THEN-TWO | [server-four-then-two.hex](server-four-then-two.hex) | 6 | S→C: logon result04/flags1234 consumes4; reconnect failure09 consumes2. |
| L007-CLIENT-OPCODE-ONLY | [client-opcode-only.hex](client-opcode-only.hex) | 11 | C→S: accept consumes1,cancel1,resume9. Each repeated incomplete inspection pure. |
| L007-CLIENT-SURVEY-FOLLOWED | [client-survey-followed.hex](client-survey-followed.hex) | 11 | C→S: survey consumes10; report3234 contains opcodes, never parsed as packets; accept consumes1. |
| L007-UNKNOWN-OPCODE | [unknown-opcode.hex](unknown-opcode.hex) | 1 | Both directions UnknownOpcode FF immediately, not Incomplete. |
| L007-WRONG-DIRECTION | [wrong-direction.hex](wrong-direction.hex) | 26 | C→S: WrongDirection opcode30 (only S→C); no child allocation. |

## Implemented public tests

`tests/spec_007.rs` reads the named stream fixtures through public directional
codecs. It verifies `01 09 03 09` as two-byte logon failure then reconnect
failure; `01 04 34 12 03 09` as four-byte result-04 then two-byte reconnect
failure; `04 44 33 22 11 00 02 00 32 34 32` as a ten-byte counted survey report
whose data contains opcode-looking bytes followed by accept; and opcode-only
accept/cancel plus nine-byte resume. Unknown `FF` and known opposite-direction
`30`/`04` cases retain distinct errors. Exact mode rejects concatenations;
prefix mode reports exact consumed boundaries. Every literal fixture from all
prior payload specs is explicitly dispatched and split at every byte; all16 direction/opcode entries,
representative same-direction cross-products, semantic fields, exact sizes,
malformed framing selectors, malformed payload error mapping, incomplete
payload fixtures, trailing fixtures, and arbitrary-input behavior are tested. No loader or
oracle dependency is added. Fuzz infrastructure remains absent.
