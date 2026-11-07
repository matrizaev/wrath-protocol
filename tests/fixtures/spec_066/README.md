# SPEC-066 legacy redirection body and frame fixtures

Independent synthetic build-12340 body literals and OpenSSL-derived header
cipher vectors for the legacy world redirection/control codecs. Body files contain
payload only; header-cipher files contain header octets only. None are native
captures, authentication test vectors, or server-acceptance claims.

## Pinned sources and evidence

- Native client: PE32/i386 build 12340, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; cached
  `.upstream/native-12340/client-12340.text.disassembly.txt`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

Native `NetClient::WCMessageReady` (`0x00633330..0x0063343A`) dispatches
`0x050D`, `0x050F`, and `0x0511` to message-specific handlers. `HandleRedirectClient`
(`0x00632E00..0x00633012`) reads address `u32`, port `u16`, redirect key `u32`,
then 20 proof bytes; its HMAC verification is outside codec. Its busy/suspended
branch (`0x00632FA8..0x00632FD4`) and `WCCantConnect` (`0x00632C10..0x00632CAA`)
send `0x050E` with the redirect key. `HandleSuspendComms`
(`0x00633020..0x006330E0`) reads a `u32` serial and sends `0x0510` with it.
`HandleResumeComms` (`0x00633250..0x00633300`) performs active handoff/queued-send
actions without body reads, establishing the empty `0x0511` body, not EOF policy.
`HandleAuthChallenge` (`0x00632730..0x00632963`) writes `0x0512`,
`PutString(account)` including NUL (`0x0047B300..0x0047B334`), a `u64`
proof-of-work value, and 20 digest bytes.

wowdecomp `WoW/Source/Net/NetClient/NetClient.cpp` lines 89–108, 523–543,
610–618, and 771–868 corroborates routing, field actions, and body order.
AzerothCore `Opcodes.h:1323–1329` / `Opcodes.cpp:1424–1430` contains candidate
registrations, but no operational body reader/writer for these messages.
wow_messages has only the redirect-client declaration and codec
(`smsg_redirect_client.wowm:2–10`, `smsg_redirect_client.rs`), matching native
30-byte order; its `unknown` word is the redirect key. No wow_messages body
exists for `0x050E–0x0513`. Native names `SMSG_CONNECT_TO`,
`CMSG_CONNECT_TO_FAILED`, `SMSG_RESUME_COMMS`, and
`CMSG_AUTH_CONTINUED_SESSION` are source names for existing catalog slots, not
additional opcodes. Local API and catalog retain canonical names.

## Accepted body literals

| Fixture ID | File | Opcode / direction | Bytes | Length | Expected value / use |
| --- | --- | --- | ---: | ---: | --- |
| `S066-050D-SC-REDIRECT` | `redirect-client.hex` | `0x050D` S→C | `78 56 34 12 bc 9a a6 f5 e4 d3 01 23 45 67 89 ab cd ef 10 32 54 76 98 ba dc fe 0f 1e 2d 3c` | 30 | Address `0x12345678`, port `0x9ABC`, key `0xD3E4F5A6`, raw proof. |
| `S066-050D-SC-ALL-MAX` | `redirect-client-all-max.hex` | `0x050D` S→C | 30 `ff` octets | 30 | Maximum raw address, port, key, and proof octets. |
| `S066-050E-CS-REDIRECT-FAILED` | `redirection-failed.hex` | `0x050E` C→S | `a6 f5 e4 d3` | 4 | Redirect key `0xD3E4F5A6`. |
| `S066-050F-SC-SUSPEND-ZERO` | `suspend-comms-zero.hex` | `0x050F` S→C | `00 00 00 00` | 4 | Serial zero. |
| `S066-0510-CS-SUSPEND-ACK-MAX` | `suspend-comms-ack-max.hex` | `0x0510` C→S | `ff ff ff ff` | 4 | Serial `u32::MAX`. |
| `S066-0511-SC-RESUME-EMPTY` | `force-send-queued-empty.hex` | `0x0511` S→C | empty | 0 | Active no-field resume action. |
| `S066-0512-CS-AUTH-CONTINUED` | `auth-continued-session.hex` | `0x0512` C→S | `41 71 5a 2d 37 00 ef cd ab 89 67 45 23 01 11 32 53 74 95 b6 d7 f8 19 3a 5b 7c 9d be df f0 10 31 52 73` | 34 | Raw account `AqZ-7`, proof `0x0123456789ABCDEF`, distinct 20-byte digest. |
| `S066-0512-CS-EMPTY-ACCOUNT` | `auth-empty-account.hex` | `0x0512` C→S | NUL + 28 zero octets | 29 | Empty C string, zero proof and digest. |

Read tests compare public fields to these independent literals; write tests
construct values independently. They cover every strict prefix of each accepted
nonempty body, exact size, and forbidden suffixes. Account bytes are not assumed
to be UTF-8 and no codec account cap is applied.

## Malformed auth-continuation inputs

| Fixture ID | File | Bytes | Length | Expected error |
| --- | --- | --- | ---: | --- |
| `S066-0512-CS-MISSING-TERMINATOR` | `auth-no-terminator.hex` | 29 `41` octets | 29 | Missing account NUL; suffix bytes cannot supply terminator. |
| `S066-0512-CS-SHORT-SUFFIX` | `auth-short-suffix.hex` | NUL + 27 zero octets | 28 | Truncated: account NUL plus 28-byte suffix minimum not met. |
| `S066-0512-CS-TRAILING` | `auth-trailing-byte.hex` | Accepted 34-byte body + `ee` | 35 | Trailing byte at offset 34. |

`WireCString` construction separately rejects an interior NUL. These cases test
structural validity only and do not infer authentication outcomes.

## Sequential public frame/header vectors

The sequence setup follows [SPEC-012's public-API closure](../spec_012/README.md):
username `TEST`, public session-key bytes `00` through `27`, published
`wow_srp` role APIs, and independent OpenSSL 3.0.13 vectors using the same
role-specific 16-byte HMAC-SHA1 seeds and 1,024-byte RC4 discard documented
there. Cipher state is continuous within each direction and independent between
directions. Only headers are encrypted; payloads remain literal body bytes.

| Fixture ID | File | Direction / message sequence | Plain headers | Cipher headers | Total wire length |
| --- | --- | --- | --- | --- | ---: |
| `S066-FRAME-SC-PRIMARY-REDIRECT-SUSPEND-OLD-RESUME` | `server-frame-header-cipher.hex` | Primary S→C `050D, 050F, 0511`; old-connection resume drops redirect connection | `00 20 0d 05 | 00 06 0f 05 | 00 02 11 05` | `da 67 7d c1 | ef d6 b3 ee | 71 71 da 11` | 46 |
| `S066-FRAME-CS-PRIMARY-FAILED-ACK` | `client-frame-header-cipher.hex` | Primary C→S `050E, 0510`; auth proof excluded before cipher activation | `00 08 0e 05 00 00 | 00 08 10 05 00 00` | `e6 5f 86 e3 a6 ce | 47 8d 40 d3 6e 87` | 20 |
| `S066-FRAME-CS-REDIRECT-AUTH-PRE-ENCRYPTION` | `auth-continued-plaintext-frame.hex` | Redirected C→S `0512` before encryption activation | `00 26 12 05 00 00` | plaintext; not sealed | 40 |

The server sequence and primary client `050E, 0510` sequence use public frame
preparation/sealing APIs and check opcode, header/body/wire lengths, exact
successive encrypted headers, and unchanged payloads. The client sequence has
only two frames: native sends `0512` at `0x006328E9` before setting the custom
header key (`0x006328F4..0x00632904`) and enabling encryption (`0x0063291B`). Its
separate 40-byte fixture is exactly
`00 26 12 05 00 00 41 71 5a 2d 37 00 ef cd ab 89 67 45 23 01 11 32 53 74 95 b6 d7 f8 19 3a 5b 7c 9d be df f0 10 31 52 73`;
it records the public prepared plaintext frame and is never passed to a sealer.
Native supplies a 32-byte challenge seed and 40-byte session key to
`WowConnection::SetEncryptionKey` (`0x00466BF0`). Cargo-locked `wow_srp` 0.7.0
exposes only the standard u32 `ProofSeed`/session-key constructor, not a public
custom-seed constructor, so no post-activation redirected-connection ciphertext
is claimed or synthesized. These are synthetic phase-mapped vectors, not
captures or universal packet-order claims. OpenSSL derivation is independent of
local `wow_srp` output; no production crypto implementation or extra dependency
is added.

## Bounded candidate source review

Pins: native build-12340 image SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

The opcode aliases in Binana `binana-profile/include/net/message.h:58–64,
1301–1307` and wowdecomp `WoW/Source/Net/Types.h:59–65, 1301–1307` are metadata,
not body declarations. AzerothCore `Opcodes.h:81–87, 1329` and
`Opcodes.cpp:182–188, 1430` are metadata/registrations: the client rows use
`STATUS_NEVER` plus `Handle_NULL`, and the server row is `STATUS_NEVER`. Its
`WorldSession::Handle_NULL` (`WorldSession.cpp:922`) logs the opcode; it does not
establish an empty body. `WorldSocket::ReadDataHandler` (`WorldSocket.cpp:403–500`)
creates a world `WorldPacket` and dispatches through `opcodeTable`, but supplies
no candidate body reader/writer. No matching body declaration or codec was
found in the pinned wow_messages `.wowm` or generated world sources.

Native numeric hits need protocol/context disambiguation. The cached exhaustive
`opcode-literal-crossrefs.tsv` is a 299,996-reference immediate scan that maps
matching numbers to catalog aliases; it deliberately includes unrelated
constants, so a hit alone is not an opcode use. Reviewed material leads:

- `0x0033` and `0x0034` have real native sends in a **different protocol**.
  wowdecomp `WoW/Source/WowServices/Grunt.cpp` `Grunt::ClientLink::FileStatus`
  (offset `0x008CDE60`) writes byte `0x33` plus a `u64` offset for accepted
  nonzero offsets, or byte `0x34` for rejection; `FileComplete` (offset
  `0x008CDFC0`) also writes only byte `0x34`. `Grunt::ClientLink::Send` (offset
  `0x008CBA40`) sends that datastore through its `m_connection`. Native
  instructions at `0x008CDE60..0x008CDFB5`, `0x008CDFC0..0x008CE0E8`, and
  `0x008CBA40..0x008CBA8E` confirm the byte writes and separate Grunt connection
  send path. The same reconstructed `NetClient::WCMessageReady` at
  `0x00633330..0x0063343A` reads a `u16` world message ID and dispatches the
  `0x050D/0x050F/0x0511` world messages. Thus Grunt's one-byte file-transfer
  commands do not establish bodies for the numerically colliding world
  `CMSG_AUTH_SRP6_BEGIN/PROOF` rows. They are positive login-protocol evidence,
  not grounds to add guessed world codecs.
- `0x0035` hits include numeric/character-processing uses, not a traced world
  packet: `0x0046F5B6` passes `0x35` to a helper inside an arithmetic routine;
  `0x00414B4A` and `0x00419B3A` compare character values in numeric-text
  conversion paths. No message-specific world sender was established.
- Focused `0x0039` transport-index hits are four comparisons in native
  `ClientServices::GetClientStamp` (`0x006B1C70..0x006B1DFE`). The method handles
  decimal digits `'0'..'9'` in a realm-address suffix; `0x39` is ASCII `'9'`,
  not a world opcode dispatch. wowdecomp `RealmConnection::MessageHandler`
  (`0x00464F50`) has no `0x0039` case, and its constructor
  (`0x004650E0`) registers no such handler. The cached native direct-handler map
  also has no `0x0039` registration.
- The exhaustive immediate index has no `0x0513` hit. Its Binana/wowdecomp
  appearances are enum metadata only; this bounded lookup is not proof of
  universal absence.

The cached native direct-handler map contains 597 direct
`ClientServices__SetMessageHandler` calls and no registrations for these five
world slots; its documented limits (589 static pairs, eight callsites needing
review) still apply. The focused sender/callsite indexes are navigation aids,
not proof that all indirect or dynamically selected paths were searched. No
world body layout or direction was admitted by this review. The numeric Grunt
collision is adjudicated as a separate login protocol. These five rows remained
implementation-stage catalog-only candidates during SPEC-066 implementation,
as the owner plan requires. After all planned codecs were implemented,
SPEC-068 separately reassessed each row and assigned a bounded
`ReviewedCatalogOnly` disposition. This does not claim universal absence, packet
use, or a body layout; see the [SPEC-068 review](../../../docs/evidence/spec-068-catalog-review.md#additional-spec-066-catalog-only-dispositions).

## SPEC-068 reviewed catalog-only dispositions

These rows remain codec-free and unimplemented; SPEC-068 assigns bounded
`ReviewedCatalogOnly` dispositions. No candidate body is
inferred from source silence.

| Opcode | Pinned evidence / bounded disposition |
| --- | --- |
| `0x0033` `CMSG_AUTH_SRP6_BEGIN` | Enum/registration metadata only for this world row; no world body path. Native `Grunt::ClientLink::FileStatus` sends same byte value in separate login file-transfer protocol; see review above. World applicability/body unresolved. |
| `0x0034` `CMSG_AUTH_SRP6_PROOF` | Enum/registration metadata only for this world row; no world body path. Native Grunt rejection/completion sends same byte value in separate login file-transfer protocol; see review above. World applicability/body unresolved. |
| `0x0035` `CMSG_AUTH_SRP6_RECODE` | Enum/registration metadata only; reviewed native immediate hits are formatting/numeric uses, not a traced world sender. World applicability/body unresolved. |
| `0x0039` `SMSG_AUTH_SRP6_RESPONSE` | Enum/registration metadata only; focused native hits are ASCII `'9'` in `GetClientStamp`, not a world receiver. No direct handler registration found. Applicability/body unresolved. |
| `0x0513` `CMSG_DROP_NEW_CONNECTION` | Enum/registration metadata only; no hit in cached exhaustive immediate index and no sender path traced. Applicability/body unresolved. |

Resolver tests preserve each canonical name and direction claim and distinguish
known-but-unimplemented in its catalogued direction from wrong-direction lookup.
The focused native screening is bounded, not exhaustive; these rows must not be
described as universally absent or as valid empty bodies.

No capture, fuzz assurance, hosted-CI result, native exact-EOF behavior, session
host, socket/handoff behavior, or digest verification is claimed.
