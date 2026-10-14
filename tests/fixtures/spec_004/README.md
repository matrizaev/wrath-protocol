# SPEC-004: reviewed reconnect replies and proofs

Build12340/login8; complete unframed login packets. Independent synthetic
literals, no capture or native execution. Public codec tests in
[`tests/spec_004.rs`](../../spec_004.rs) use these cases for exact reads,
independent writes, lengths and malformed-input regressions.

Original CmdAuthReconnectProof008CCA50..008CCB3B reads u16 **only for result0**.
All failures exactly2, success4. Original ProveVersion reconnect branch emits
u8 K followed by K30-byte telemetry records: complete58+30*K, not fixed58.
[Native identity, instructions and two-source decisions](../../../docs/evidence/login-native-12340.md).

| Stable ID | File | Bytes | Expected behavior |
| --- | --- | ---: | --- |
| RECONNECT-VERSION-FAIL-AC | [version-fail-native.hex](version-fail-native.hex) | 2 | opcode03 S→C result09, complete; prefix consumes2 |
| RECONNECT-VERSION-FAIL-GTKER | [version-fail-padded.hex](version-fail-padded.hex) | 4 | opcode03 S→C result09; exact TrailingBytes offset2 remaining2; prefix consumes2 leaves00 00 |

Those formerly disputed observations were classified only after original native
instruction review; no tolerant or source-specific fallback. [Additional matrix](native-cases.md)
covers server challenge success/failures, client K0/2/255, unequal keys/shortage,
proof success rawABCD flags, failure04 without flags, all selected lengths/errors.

Mandatory wow_messages c649e09477528a36472f8c05baff60c0fc7db4d6:
cmd_auth_reconnect challenge_server/proof_client/proof_server definitions;
version8 server codecs/version2 client proof codec, read/write/size/tests.
AC015976f5298ad374c4e6f8a8d22665946cb4ec32:
AuthSession.cpp HandleReconnectChallenge/HandleReconnectProof/ReadHandler;
zero-key58, challenge34 and success4 corroborated, version failure03 09 emits2.
AC fixed receive struct and gtker constant keycount0 omit native nonzero branch;
they cannot establish an unsupported-layout rule. Original challenge routine's
inconsistent feasibility prechecks are not correct protocol streaming thresholds.

Public tests cover READ/independent WRITE/LENGTH, strict prefixes, exact
trailing, K256 constructor, arbitrary/structured bytes, and every selected
result/count branch. Reconnect failure04 has no u16, unlike logon failure04.
No M2, EOF/buffer-length heuristic or account/session policy. Fixtures are
selected explicitly; fuzz infrastructure remains absent and is not claimed.

[Owning plan](../../../.codex/spec-004-implementation-plan.md).
