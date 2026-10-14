# SPEC-003: reviewed logon proofs, replies and login survey

Build12340/login8; complete unframed login packets. Synthetic independent
literals, not captures, native execution or implemented codec tests.

Native conflict closure: identity-verified original
CmdAuthLogonProof008CC7A0..008CC978 tests result04 before reading an extra u16.
Success32; result04 exactly4; every other failure exactly2. See
[native evidence and mandatory two-source comparison](../../../docs/evidence/login-native-12340.md).
The four-byte09 reference observation is now an explicit **exact-mode trailing
regression**, not automatically rejected merely because it was once disputed.

| Stable ID | File | Bytes | Expected behavior |
| --- | --- | ---: | --- |
| LOGON-VERSION-FAIL-AC | [version-fail-native.hex](version-fail-native.hex) | 2 | opcode01 S→C, result09, complete; prefix consumes2 |
| LOGON-VERSION-FAIL-GTKER | [version-fail-padded.hex](version-fail-padded.hex) | 4 | opcode01 S→C result09; exact TrailingBytes offset2 remaining2; prefix consumes2, leaves00 00 |

[Additional complete branch/count/error literals](native-cases.md) explicitly
index client masks0..7, upper bits, unequal telemetry records, zero/max counts,
raw tokens, server result selectors and native login survey04. Individual rows
supply every field, byte count and constructor/error expectation. Original
native ProveVersion008CE720..008CED10 confirms key wire stride30 and selected
PIN/matrix/token order. Survey writers008CDB90/008CDD00 prove protocol8
applicability missing from gtker's version8 exports; AC lacks that handler.

Mandatory wow_messages pin c649e09477528a36472f8c05baff60c0fc7db4d6:
cmd_auth_logon/proof_client.wowm:365–390, proof_server.wowm:61–73;
version8 corresponding codecs read_inner/write_into_vec/size/tests and telemetry
helper; login/survey_result.wowm plus protocol3 codec (not native proof alone).
AC pin015976f5298ad374c4e6f8a8d22665946cb4ec32:
AuthSession.cpp AUTH_LOGON_PROOF_C/S, HandleLogonProof, ReadHandler;
version failure09 emits2, unknown-account04 emits4; its other padded failures
must not override original result-specific native boundary. Missing optional
key/PIN/matrix paths recorded, not falsely counted as two-source agreement.

Future public tests: independent READ/WRITE/LENGTH; every valid packet strict
prefix, exact trailing, all masks/tails, token/K overflow, full result-octet
classification and arbitrary/structured input. Prefix failure09 never consumes
following bytes as optional flags. No buffer-length/EOF/close heuristic.
Use explicit fixture paths, not globbing unresolved observations. Fuzz absent;
no compatibility/test assurance from fixture storage alone.

[Owning plan](../../../.codex/spec-003-implementation-plan.md).
