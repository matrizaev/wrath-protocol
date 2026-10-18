# SPEC-014 auth and addon fixtures

All files are synthetic literal bytes for build 12340, not captures. Bodies
exclude world frame headers. No fixture was emitted by wow_messages, AzerothCore,
or a production codec. Fixed fields were assembled from the values below; CMSG
addon streams were independently assembled, then wrapped once with Python 3.14.6
/ zlib 1.3.2 `zlib.compress(..., level=0)`. Compressed bytes are frozen in the
`.hex` files; tests must not regenerate them. Compression output is not a
canonical wire representation, so write tests compare fixed prefix bytes and
independently expected decompressed addon bytes rather than requiring identical
compressed streams.

| ID | File | Bytes | Context / expected observation |
| --- | --- | ---: | --- |
| `A14-CHALLENGE-40` | `auth-challenge-40.hex` | 40 | `unknown1=1` (AC writer value; native accepted range unknown), server seed `0x11223344`, seed bytes `A0..BF`; fixed challenge body |
| `A14-AUTHSESSION-NO-SUFFIX` | `auth-session-no-addon-suffix.hex` | 65 | Synthetic core-only candidate for helper's conditional early return; decoder rejects it because normal-auth reachability is unproven and size word remains required. Not a packet capture. |
| `A14-AUTHSESSION-ZERO` | `auth-session-zero-addons.hex` | 88 | Build 12340, account `TestUser`, explicit nonzero expanded size for zero-addon stream and timestamp `0xAABBCCDD`; source-compatible synthetic case, not observed in native disassembly as a zero-size form. |
| `A14-AUTHSESSION-TWO-RAW` | `auth-session-two-addons-raw-account.hex` | 111 | Raw account contains `FF`; two expanded addon records, second name byte `FE`; verifies byte-preserving names/account |
| `A14-AUTHSESSION-WRONG-BUILD` | `auth-session-wrong-build.hex` | 88 | Same complete layout, build 12341; expected wrong-build error |
| `A14-AUTHSESSION-ZLIB-TRUNCATED` | `auth-session-zlib-truncated.hex` | 84 | Valid prefix/declared expanded size, zlib Adler trailer removed; incomplete-stream error |
| `A14-AUTHSESSION-ZLIB-TRAILING` | `auth-session-zlib-trailing.hex` | 89 | Valid zlib stream followed by `EE`; trailing-compressed-input error |
| `A14-AUTHSESSION-DECLARED-LENGTH` | `auth-session-addon-size-mismatch.hex` | 88 | Declares 9 expanded bytes; stream yields 8; declared/actual mismatch |
| `A14-AUTHSESSION-COUNT-INFEASIBLE` | `auth-session-addon-count-infeasible.hex` | 88 | Expanded count `FFFFFFFF` with only final timestamp remaining; reject before loop/allocation |
| `A14-AUTHSESSION-UNTERMINATED-NAME` | `auth-session-addon-name-unterminated.hex` | 98 | One feasible count, ten nonzero name bytes, and nonzero timestamp; no NUL terminator |
| `A14-AUTH-OK-RESULT` | `auth-response-ok-result-only.hex` | 1 | AUTH_OK result-only writer form |
| `A14-AUTH-OK-TAIL` | `auth-response-ok-full-tail.hex` | 11 | AUTH_OK plus 4/1/4/1 success fields with asymmetric values |
| `A14-AUTH-QUEUE-SHORT` | `auth-response-wait-queue-short.hex` | 6 | WAIT_QUEUE plus queue-position `0x55667788` and raw migration `D3` |
| `A14-AUTH-QUEUE-FULL` | `auth-response-wait-queue-full-tail.hex` | 16 | WAIT_QUEUE plus 10-byte success block and 5-byte queue block |
| `A14-AUTH-FAILED-RESULT` | `auth-response-auth-failed-result-only.hex` | 1 | AUTH_FAILED (`0x0D`) result-only response; guards against confusing it with AUTH_SYSTEM_ERROR |
| `A14-AUTH-SYSTEM-RESULT` | `auth-response-system-error-result-only.hex` | 1 | AUTH_SYSTEM_ERROR (`0x11`) result-only writer form |
| `A14-AUTH-SYSTEM-EXTENSION` | `auth-response-system-error-extension.hex` | 16 | AC AUTH_SYSTEM_ERROR 15-byte output extension; native reader does not parse it |
| `A14-AUTH-UNKNOWN` | `auth-response-unknown-result-only.hex` | 1 | Synthetic raw-result preservation case (`FE`); not evidence of native admission or an unknown-result tail contract |
| `A14-ADDON-EMPTY` | `addon-info-no-addons.hex` | 4 | Context addon count 0; banned count 0 |
| `A14-ADDON-CONTEXT-2` | `addon-info-contextual-two.hex` | 10 | Context addon count 2; two three-byte no-key/no-URL records; no wire addon count |
| `A14-ADDON-SELECTORS` | `addon-info-selector-branches.hex` | 284 | Context addon count 3; key branch absent/present, raw nonzero selectors `80/F1/FE`, fixed 256-byte key, raw URL `FF 77 6F 77 00` |
| `A14-ADDON-EMPTY-URL` | `addon-info-empty-url.hex` | 8 | Context addon count 1; raw state `0x42`, nonzero URL selector followed by empty CString |
| `A14-ADDON-URL-255` | `addon-info-url-255.hex` | 263 | Context addon count 1; 255 URL octets plus NUL fit 256-byte destination; no larger-string rejection claim |
| `A14-ADDON-BANNED-ONE` | `addon-info-banned-one.hex` | 48 | Context addon count 0; one exact 44-byte banned record with distinct fields |
| `A14-ADDON-CONTEXT-INFEASIBLE` | `addon-info-context-count-infeasible.hex` | 4 | Decode with context count 1; cannot fit minimum record plus final banned count; reject before record loop |
| `A14-ADDON-BANNED-INFEASIBLE` | `addon-info-banned-count-infeasible.hex` | 4 | Context addon count 0; banned count 2 with no 88 record bytes; reject before allocation/loop |

Opcode/boundary map: challenge `0x01EC` S→C; auth session `0x01ED` C→S;
auth response `0x01EE` S→C; addon info `0x02EF` S→C. Every file is a complete
message body without a world header; malformed fixtures retain that outer body
boundary. Native `GetAddOnInfoRequest` has a conditional early return before
addon-suffix writes when global word `0x00C24928` is null/tagged; reachability
in normal auth state is unproven. The fixture is only a synthetic candidate,
and the codec still requires the expanded-size u32. When suffix exists, CMSG
addon zlib is bounded by message end after that word. AC
`WorldSession::ReadAddonsInfo` returns when the size is zero; wow_messages skips
inflation. The codec accepts exact zero-size/no-tail suffix only as AC/wow_messages
fallback, not native sender/receiver evidence. AC ignores remaining tail; local
complete-body decoder rejects it under exact-boundary policy, without claiming
native emission or server rejection. `SMSG_ADDON_INFO` decoding
receives expected addon count as external context.

Evidence pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`; native build-12340
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Source locators: challenge wowm `smsg_auth_challenge.wowm:21–30`, AC
`WorldSocket::HandleSendAuthSession`, native
`RealmConnection__HandleAuthChallenge (0x00464830–0x00464A3D)`; auth session
wowm `cmsg_auth_session.wowm:144–162`, AC `WorldSocket::HandleAuthSession` /
`WorldSession::ReadAddonsInfo` (`WorldSession.cpp:1230–1239`), native `RealmConnection__HandleAuthChallenge`
and `GetAddOnInfoRequest (0x005F5440–0x005F5612)`, whose conditional early
branch on `0x00C24928` omits addon suffix but has unproven normal-auth
reachability; disassembly `.upstream/native-12340/client-12340.text.disassembly.txt`, generated
by LLVM objdump 18.1.3, SHA-256
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`; auth response wowm
`smsg_auth_response.wowm:110–124`, AC `SharedDefines.h:3585–3589`, pinned
`wow_world_messages/src/world/wrath/smsg_auth_response.rs::SMSG_AUTH_RESPONSE::as_int`, AC `WorldSession::SendAuthWaitQueue`,
`WorldSession::SendAuthResponse`, `WorldSocket::SendAuthResponseError`,
`WorldSessionMgr::AddQueuedPlayer`, native
`RealmConnection__HandleAuthResponse (0x00464640–0x00464725)`; addon info
wowm `smsg_addon_info.wowm:81–87`, AC `WorldSession::SendAddonsInfo`, native
`ClientConnection__HandleAddonInfo (0x00464410–0x00464457)` and reader
`0x005F79A0`. These are disassembly/source observations, not packet captures or
native execution. Full comparisons and uncertainty are in [SPEC-014](../../../specs/implemented/SPEC-014-world-authentication-and-addons.md).

## Independent field derivation

- `auth-challenge-40.hex`: little-endian u32 values `00000001` and `11223344`,
  then the literal 32-byte sequence `A0..BF`.
- Auth-session core bytes use build `0x3034` (or `0x3035` for wrong-build),
  login server ID `11121314`, the stated NUL-terminated account bytes, server
  type `01020304`, client seed `21222324`, region `31323334`, battleground
  `41424344`, realm `51525354`, DoS response `0102030405060708` as u64, and
  proof bytes `80..93`. `auth-session-no-addon-suffix.hex` is a synthetic
  conditional-path candidate; test asserts decoder rejects it while branch
  reachability in normal auth state is unresolved. Other auth fixtures append
  an expanded-size u32 and zlib bytes. Zero-addon expanded bytes are count
  `00000000` plus timestamp `AABBCCDD` (8 bytes). Two-addon expanded bytes
  encode `Alpha\0/A1/01020304/A0B0C0D0`, then `FE\0/F2/11223344/55667788`,
  then timestamp `DEADBEEF` (34 bytes). Count-infeasible bytes are
  `FFFFFFFF/FFFFFFFF` (8 bytes). Unterminated-name bytes are count 1, ten
  `41` octets, then timestamp `FFFFFFFF` (18 bytes).
- Success response values are billing time `01020304`, flags `A5`, rested
  `11223344`, expansion `E7`; queue values are position `55667788`, migration
  `D3`. AzerothCore `SharedDefines.h` assigns AUTH_FAILED `0x0D` and
  AUTH_SYSTEM_ERROR `0x11`; separate result-only literals guard this distinction.
  System-error extension fields are `A1A2A3A4/B5/C1C2C3C4/D6/E1E2E3E4/F7`.
- Addon response addon count is test context, never a body prefix. Selector fixture
  record 1 is `(state 10, uses 00, URL 00)`, record 2 is `(20, uses 80,
  key-selector 00, update 11223344, URL 00)`, record 3 is `(30, uses 01,
  key-selector F1, key bytes 00..FF, update 55667788, URL selector FE,
  URL FF 77 6F 77 00)`. The empty-URL fixture has raw state `42`, URL selector
  `01`, and an empty CString. Banned record fields are ID `01020304`, name-hash
  bytes `00..0F`, version-hash bytes `10..1F`, timestamp `55667788`, status
  `AABBCCDD`.

## Test classification

- Read tests compare public fields to these values. Write tests construct values
  independently and compare exact bytes for uncompressed messages. Auth-session
  write tests compare the fixed prefix, declared expanded size, and decompressed
  addon stream; zlib output bytes need not be canonical. Fixture bytes are never
  generated at test time.
- Exercise every strict prefix of representative fixed and conditional layouts.
  Classify rather than blindly reject: the local decoder treats AUTH_OK,
  AUTH_FAILED, AUTH_SYSTEM_ERROR, and unknown one-byte results as complete
  result-only forms; this does not claim native admission for every result. For the 16-byte WAIT_QUEUE fixture,
  body lengths 2–5 are incomplete, length 6 is a complete short-queue form,
  lengths 7–10 are trailing bytes after that short form, and lengths 11–15 are
  incomplete full-tail forms. Other incomplete branches return typed
  truncation/shape errors.
- Addon decoder receives contextual expected addon count. Before loops/allocations,
  prove minimum per-addon bytes plus the final banned-count u32 fit; prove
  `banned_count <= remaining / 44`. Also test exact trailing-byte rejection,
  raw selector/status preservation, count zero/one/multiple, all key/URL branches,
  URL length 255, every truncation boundary of the 256-byte key and banned item,
  and caller-selected decompression output-limit exhaustion distinct from
  malformed compression.
- These are reviewed synthetic expectations, not native captures. Native exact
  EOF rejection, unknown auth-result admission/tails, and behavior for URLs whose
  terminator cannot fit the native 256-byte destination remain unestablished.

Owners: [SPEC-014](../../../specs/implemented/SPEC-014-world-authentication-and-addons.md) ·
[implementation plan](../../../.codex/spec-014-implementation-plan.md) ·
[ORACLE-014](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-014-auth-response-shapes-and-addon-records).

Implementation status: all 25 files are explicitly used by public regression
coverage in [`tests/spec_014.rs`](../../spec_014.rs). These remain synthetic
literals, not native captures. The implementation environment did not execute
tests or the quality gate; external automation must record the result.
