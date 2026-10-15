# SPEC-014: World authentication and addon negotiation

Status: implemented. Local `make check` passes, including formatting, Clippy, all tests/doctests, architecture checks, and warning-denied rustdoc. Hosted CI has not run; fuzz infrastructure remains unavailable.

**Scope:** four build-12340 world opcode slots, both evidenced directions. The codecs own reviewed wire values only; sockets, account lookup, identity, authorization, addon trust and session orchestration remain caller-owned.

## Wire evidence and decisions

Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Native client: build 12340, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, reviewed using radare2 5.5.0. These are source/disassembly observations, not execution or packet captures.

- **`SMSG_AUTH_CHALLENGE` (`0x01EC`, S→C):** AC `WorldSocket::HandleSendAuthSession` writes u32 unknown, u32 server seed and 32 seed bytes; Wrath wowm declares 40 bytes. Native `RealmConnection__HandleAuthChallenge` (`0x00464830–0x00464A3D`) consumes the 40-byte challenge region. The codec preserves `unknown1` without assuming an acceptance range.
- **`CMSG_AUTH_SESSION` (`0x01ED`, C→S):** wowm and AC `WorldSocket::HandleAuthSession` agree on build, server ID, raw NUL account, server type, client seed, region, battleground, realm, u64 DoS response and 20-byte proof. Native writes build 12340 and calls addon serializer `0x005F5440`. The expanded addon stream is u32 count, repeated raw NUL name + u8 + u32 + u32, and final u32 timestamp; expanded size is `8 + Σ(name_octets + 10)`. Body size is `60 + account_octets + 1 + zlib_octets`. The implementation validates fixed build 12340, preserves arbitrary account/name bytes, checks count feasibility before allocation, applies the caller's decompression output limit during expansion, and checks declared versus actual expanded size. It exposes typed addon records rather than opaque compressed-only coverage. The observed AC decompression cap is not copied as a native validity cap.
- **`SMSG_AUTH_RESPONSE` (`0x01EE`, S→C):** native `RealmConnection__HandleAuthResponse` (`0x00464640–0x00464725`) reads a raw result and selects optional success fields only for AUTH_OK `0x0C` and AUTH_WAIT_QUEUE `0x1B`. AC writers emit AUTH_OK result-only or result+10 bytes; WAIT_QUEUE result+5 or result+15 bytes. The codec accepts only those complete writer forms and exact body boundaries. It preserves unknown raw results as result-only, without claiming native admission. AC `AUTH_SYSTEM_ERROR` (`0x11`) also emits a 15-byte extension that native does not parse; the implementation preserves that shape under a dedicated named output-only variant and does not generalize it. `AUTH_FAILED` is `0x0D`, kept distinct and covered by its own result-only literal.
- **`SMSG_ADDON_INFO` (`0x02EF`, S→C):** native `ClientConnection__HandleAddonInfo` (`0x00464410–0x00464457`) delegates to `0x005F79A0`; AC `WorldSession::SendAddonsInfo` writes corresponding fields. The addon count is contextual and absent on wire. Records preserve raw state/key/URL selectors, optional 256-byte public key, update u32, and raw NUL URL. The URL parser imposes no unproven local octet cap; the 255-byte fixture proves the case whose NUL fits a 256-byte native destination. A u32 banned count precedes 44-byte records (ID, two 16-byte hashes, timestamp, raw status). Minimum contextual-count and banned-count feasibility are checked before iteration/allocation. Complete local decoding rejects trailing bytes without claiming native does.
- **Oracle defects:** the pinned generated auth-response codec omits observed result-only AUTH_OK and complete queue/system-error sizes; its Wrath AddonArray output is fixed-width, hardcodes zero bans, and has a panicking reader. These corrections are recorded in [ORACLE-014](../KNOWN-ORACLE-BUGS.md#oracle-014-auth-response-shapes-and-addon-records).

AC `WorldSocket` selects response header encryption based on crypto initialization on a path-dependent basis. No plaintext/encrypted error-frame assumption is made here; framing and header crypto remain SPEC-012 responsibilities.

## Implementation and acceptance evidence

Public payload APIs live under `world::messages::authentication`:

- `AuthChallenge`: exact 40-byte body decoder/encoder and length.
- `AuthSession`: validated build, raw account/proof and typed addons; decode takes an explicit output limit. `prepare_body` compresses once and returns `PreparedAuthSessionBody` with exact owned bytes/length. Proof bytes are redacted from `Debug`.
- `AuthResponse`: validated result-specific body enum and raw-preserving fields.
- `AddonInfo`: contextual count decoder, selector-coupled records, fixed banned records, and checked exact body length including the banned-count u32 width.
- `AuthenticationError`: typed shared read/write/primitive errors and compression failures composed through `world::envelope`, plus raw offending values/count context and fallible allocation errors. Diagnostics do not include proof material.

The static opcode catalog marks all four slots implemented, and their independent literals are exercised through public codecs in [`tests/spec_014.rs`](../../tests/spec_014.rs). All 25 synthetic dossier files are selected explicitly; none is represented as a native capture. Tests cover independent read/write values, exact lengths, response shape branches, all challenge/session/conditional response prefixes, output-limit exhaustion, compressed truncation/trailing/size mismatch, raw invalid UTF-8 bytes, contextual and banned count feasibility, selector mismatches, 255-byte URLs, and arbitrary-input/structured properties. Encrypted framing cases remain separate under SPEC-012.

Fixture IDs: `A14-CHALLENGE-40`; `A14-AUTHSESSION-ZERO`, `A14-AUTHSESSION-TWO-RAW`, `A14-AUTHSESSION-WRONG-BUILD`, `A14-AUTHSESSION-ZLIB-TRUNCATED`, `A14-AUTHSESSION-ZLIB-TRAILING`, `A14-AUTHSESSION-DECLARED-LENGTH`, `A14-AUTHSESSION-COUNT-INFEASIBLE`, `A14-AUTHSESSION-UNTERMINATED-NAME`; `A14-AUTH-OK-RESULT`, `A14-AUTH-OK-TAIL`, `A14-AUTH-QUEUE-SHORT`, `A14-AUTH-QUEUE-FULL`, `A14-AUTH-FAILED-RESULT`, `A14-AUTH-SYSTEM-RESULT`, `A14-AUTH-SYSTEM-EXTENSION`, `A14-AUTH-UNKNOWN`; `A14-ADDON-EMPTY`, `A14-ADDON-CONTEXT-2`, `A14-ADDON-SELECTORS`, `A14-ADDON-EMPTY-URL`, `A14-ADDON-URL-255`, `A14-ADDON-BANNED-ONE`, `A14-ADDON-CONTEXT-INFEASIBLE`, and `A14-ADDON-BANNED-INFEASIBLE`.

A review correction distinguishes AUTH_FAILED (`0x0D`) from AUTH_SYSTEM_ERROR (`0x11`), per AzerothCore `SharedDefines.h:3585–3589` and pinned wow_messages `smsg_auth_response.rs::SMSG_AUTH_RESPONSE::as_int` (AuthFailed=13, AuthSystemError=17); separate literal regressions protect both result values and the system-error extension selector.

No shell commands were run in the implementation pass, as requested. A subsequent review reran `make check` after routing authentication compression through `world::envelope`; formatting, Clippy, all tests/doctests (including architecture checks), and warning-denied rustdoc passed locally. Hosted CI has not run. Decoder fuzz infrastructure remains unavailable; arbitrary-input properties do not claim fuzz assurance.

## Source-review locators

- AC: `WorldSocket.cpp::HandleSendAuthSession/HandleAuthSession`, `AuthHandler.cpp::SendAuthResponse`, `WorldSession.cpp::ReadAddonsInfo/SendAddonsInfo/SendAuthWaitQueue`, `WorldSessionMgr.cpp::AddQueuedPlayer`, and `AddonHandler.cpp::BuildAddonPacket`.
- Native: `RealmConnection__HandleAuthChallenge` (`0x00464830–0x00464A3D`), `RealmConnection__HandleAuthResponse` (`0x00464640–0x00464725`), `ClientConnection__HandleAddonInfo` (`0x00464410–0x00464457`), addon reader `0x005F79A0`, and serializer `0x005F5440`.
- The detailed discrepancy record remains in [ORACLE-014](../KNOWN-ORACLE-BUGS.md#oracle-014-auth-response-shapes-and-addon-records) and the [fixture dossier](../../tests/fixtures/spec_014/README.md); candidate layouts were superseded by the reviewed contracts above.
