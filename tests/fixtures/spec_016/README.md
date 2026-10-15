# SPEC-016 — World login/logout and liveness

Build **12340**, client **3.3.5a**. Synthetic independent literals, not captures.
All integer fields are little-endian except world frame sizes. Fourteen reviewed
messages now have executable public codec tests in `tests/spec_016.rs`.
BOOTME is reviewed catalog-only / nonblocking after the
[bounded native review](native-bootme.md); no BOOTME body codec is admitted.
Native client writer evidence resolves KEEP_ALIVE as opcode-only.

## Reviewed fields and boundaries

Body files exclude framing. `frame-*` files are complete **unencrypted** frames:
client size includes its four-byte opcode, server size its two-byte opcode;
size itself is excluded. No body field contains an opcode or frame length.

| Opcode / direction | Body fields, byte offsets | Exact bytes |
| --- | --- | --- |
| 0042 S→C LOGIN_SETTIMESPEED | packed time u32 @0; F32Bits speed @4; raw holiday-offset word u32 @8 | 12 |
| 004A C→S PLAYER_LOGOUT | no fields | 0 |
| 004B C→S LOGOUT_REQUEST | no fields | 0 |
| 004C S→C LOGOUT_RESPONSE | raw result u32 @0; raw instant octet @4 | 5 |
| 004D S→C LOGOUT_COMPLETE | no fields | 0 |
| 004E C→S LOGOUT_CANCEL | no fields | 0 |
| 004F S→C LOGOUT_CANCEL_ACK | no fields | 0 |
| 01DC C→S PING | sequence u32 @0; latency milliseconds u32 @4 | 8 |
| 01DD S→C PONG | sequence u32 @0 | 4 |
| 0390 S→C TIME_SYNC_REQ | counter u32 @0 | 4 |
| 0391 C→S TIME_SYNC_RESP | counter u32 @0; client timestamp u32 @4 | 8 |
| 0407 C→S KEEP_ALIVE | no fields | 0 |
| 0464 S→C TRIGGER_MOVIE | movie ID u32 @0 | 4 |
| 0465 C→S COMPLETE_MOVIE | no fields | 0 |

Logout result is **not a layout selector**: every value has the same fifth
instant octet. Preserve all 32 result bits and the raw instant octet. Known
result labels are 0 success, 1 combat, 2 restricted, 3 jumping/falling; reason 2's
precise gameplay meaning is not settled by AC's FIXME. Instant 0/1 are known;
raw noncanonical octets are structurally representable, not bit masks or reasons
to normalize bytes. No optional result-selected tail exists in either codec.

Packed time, all float words, timestamp rollover, holiday-offset bits and IDs
remain lossless. Do not impose clock arithmetic, finite-speed restrictions,
movie content membership, counter matching, ping rate or logout policy.

## Saved cases

Each row specifies ID, file, length, direction/boundary and expected fields or
error. `reviewed` applies to cases outside `unresolved/`. Independently construct
write values; do not calculate expected bytes with either oracle encoder.

| ID | File | Bytes | Opcode / direction | Boundary; expectation / branch |
| --- | --- | --- | --- | --- |
| LIVE-TIME | [login-time.hex](login-time.hex) | 12 | 0042 S→C | body; time bits 1673320A, speed bits 3C88888A, holiday word 0 |
| LIVE-TIME-RAW | [login-time-raw.hex](login-time-raw.hex) | 12 | 0042 S→C | body; time FFFFFFFF, speed NaN bits 7FC12345, holiday AABBCCDD; preserve bits |
| LIVE-PLAYER-LOGOUT | [player-logout.hex](player-logout.hex) | 0 | 004A C→S | body; empty |
| LIVE-LOGOUT-REQUEST | [logout-request.hex](logout-request.hex) | 0 | 004B C→S | body; empty |
| LIVE-LOGOUT-DELAYED | [logout-delayed.hex](logout-delayed.hex) | 5 | 004C S→C | body; result 0, instant 0 |
| LIVE-LOGOUT-INSTANT | [logout-instant.hex](logout-instant.hex) | 5 | 004C S→C | body; result 0, instant 1 |
| LIVE-LOGOUT-COMBAT | [logout-combat.hex](logout-combat.hex) | 5 | 004C S→C | body; result 1, instant 0 |
| LIVE-LOGOUT-RESTRICTED | [logout-restricted.hex](logout-restricted.hex) | 5 | 004C S→C | body; result 2, instant 0; no unproven gameplay label |
| LIVE-LOGOUT-FALLING | [logout-falling.hex](logout-falling.hex) | 5 | 004C S→C | body; result 3, instant 1; instant field is independent |
| LIVE-LOGOUT-RAW | [logout-raw.hex](logout-raw.hex) | 5 | 004C S→C | body; result 11223344, instant FE; synthetic raw preservation, not native emission |
| LIVE-LOGOUT-COMPLETE | [logout-complete.hex](logout-complete.hex) | 0 | 004D S→C | body; empty |
| LIVE-LOGOUT-CANCEL | [logout-cancel.hex](logout-cancel.hex) | 0 | 004E C→S | body; empty |
| LIVE-LOGOUT-CANCEL-ACK | [logout-cancel-ack.hex](logout-cancel-ack.hex) | 0 | 004F S→C | body; empty |
| LIVE-PING | [ping.hex](ping.hex) | 8 | 01DC C→S | body; sequence 11223344, latency 55667788; unequal words |
| LIVE-PING-MAX | [ping-max.hex](ping-max.hex) | 8 | 01DC C→S | body; sequence FFFFFFFF, latency 0 |
| LIVE-PING-SHORT | [ping-short.hex](ping-short.hex) | 7 | 01DC C→S | body; truncation in latency; never return partial value |
| LIVE-PING-TRAIL | [ping-trailing.hex](ping-trailing.hex) | 9 | 01DC C→S | body; trailing byte @8, remaining 1 |
| LIVE-PONG | [pong.hex](pong.hex) | 4 | 01DD S→C | body; sequence 11223344 |
| LIVE-SYNC-REQ-MAX | [sync-request.hex](sync-request.hex) | 4 | 0390 S→C | body; counter FFFFFFFF |
| LIVE-SYNC-REQ-ZERO | [sync-request-zero.hex](sync-request-zero.hex) | 4 | 0390 S→C | body; counter 0 |
| LIVE-SYNC-RESP | [sync-response.hex](sync-response.hex) | 8 | 0391 C→S | body; counter FFFFFFFF, timestamp 01020304 |
| LIVE-SYNC-RESP-ZERO | [sync-response-zero.hex](sync-response-zero.hex) | 8 | 0391 C→S | body; counter 0, timestamp 0 |
| LIVE-KEEPALIVE-EMPTY | [keepalive-empty.hex](keepalive-empty.hex) | 0 | 0407 C→S | body; native writer emits opcode without body |
| LIVE-MOVIE | [movie.hex](movie.hex) | 4 | 0464 S→C | body; ID 11223344; no DBC membership claim |
| LIVE-MOVIE-COMPLETE | [movie-complete.hex](movie-complete.hex) | 0 | 0465 C→S | body; empty |
| LIVE-EMPTY-TRAIL | [empty-trailing.hex](empty-trailing.hex) | 1 | 004B C→S | body; trailing byte @0, remaining 1; reuse for reviewed empty messages |
| LIVE-FRAME-TIME | [frame-login-time.hex](frame-login-time.hex) | 16 | 0042 S→C | complete frame; size 14, LIVE-TIME body |
| LIVE-FRAME-PLAYER-LOGOUT | [frame-player-logout.hex](frame-player-logout.hex) | 6 | 004A C→S | complete frame; size 4, empty body |
| LIVE-FRAME-REQUEST | [frame-logout-request.hex](frame-logout-request.hex) | 6 | 004B C→S | complete frame; size 4, empty body |
| LIVE-FRAME-RESPONSE | [frame-logout-response.hex](frame-logout-response.hex) | 9 | 004C S→C | complete frame; size 7, LIVE-LOGOUT-INSTANT body |
| LIVE-FRAME-COMPLETE | [frame-logout-complete.hex](frame-logout-complete.hex) | 4 | 004D S→C | complete frame; size 2, empty body |
| LIVE-FRAME-CANCEL | [frame-logout-cancel.hex](frame-logout-cancel.hex) | 6 | 004E C→S | complete frame; size 4, empty body |
| LIVE-FRAME-CANCEL-ACK | [frame-logout-cancel-ack.hex](frame-logout-cancel-ack.hex) | 4 | 004F S→C | complete frame; size 2, empty body |
| LIVE-FRAME-PING | [frame-ping.hex](frame-ping.hex) | 14 | 01DC C→S | complete frame; size 12, LIVE-PING body |
| LIVE-FRAME-PONG | [frame-pong.hex](frame-pong.hex) | 8 | 01DD S→C | complete frame; size 6, LIVE-PONG body |
| LIVE-FRAME-SYNC-REQ | [frame-sync-request.hex](frame-sync-request.hex) | 8 | 0390 S→C | complete frame; size 6, LIVE-SYNC-REQ-MAX body |
| LIVE-FRAME-SYNC-RESP | [frame-sync-response.hex](frame-sync-response.hex) | 14 | 0391 C→S | complete frame; size 12, LIVE-SYNC-RESP body |
| LIVE-FRAME-KEEPALIVE-EMPTY | [frame-keepalive-empty.hex](frame-keepalive-empty.hex) | 6 | 0407 C→S | synthetic complete frame; four-byte opcode-only client body |
| LIVE-FRAME-MOVIE | [frame-movie.hex](frame-movie.hex) | 8 | 0464 S→C | complete frame; size 6, LIVE-MOVIE body |
| LIVE-FRAME-MOVIE-COMPLETE | [frame-movie-complete.hex](frame-movie-complete.hex) | 6 | 0465 C→S | complete frame; size 4, empty body |
| LIVE-BOOTME-CANDIDATE | [unresolved/frame-bootme.hex](unresolved/frame-bootme.hex) | 6 | 0001 candidate C→S | complete candidate frame; size 4; historical source candidate only; reviewed catalog-only/nonblocking, not native bytes |

For each reviewed fixed-size body, test every strict prefix as truncation;
empty bodies have no strict prefix. Append one octet to each reviewed body and
reject trailing bytes at its exact length. For every reviewed complete frame,
all strict prefixes are incomplete without consumption; exact frame decoding
rejects an extra octet, while prefix framing stops before it. Wrong direction
belongs to typed dispatch, **not** raw framing or a directionless body decoder.
No count/length allocation boundary exists in these fixed-size records.

## Provenance and comparison

Mandatory pins:

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.

For each gtker codec listed below, inspected `read_inner`, `write_into_vec`,
`size_without_header`, directional trait implementations and attached tests.
Paths are below `wow_world_messages/src/world/`; definitions below
`wow_message_parser/wowm/world/`. Shared older-version test sections were not
promoted to build-12340 captures. No Wrath tests exist for time/sync/movie/keepalive;
empty cancel/ack declarations have no attached byte fixtures. PING/PONG's
`.wowm` fixture tags are specifically 1.12, even though generated shared modules
repeat them under `test_wrath`; they are not independent Wrath evidence.

| Messages | gtker definitions; codecs / tests | AzerothCore exercised code and comparison |
| --- | --- | --- |
| LOGIN_SETTIMESPEED | `login_logout/smsg_login_settimespeed.wowm`, Wrath branch @28; `wrath/smsg_login_settimespeed.rs` | `Entities/Player/Player.cpp:11789–11797`, `Player::SendInitialPacketsBeforeAddToMap`; writes packed time, `float(0.01666667f)`, u32 zero. Agreement: 12, not older 8-byte format. Our raw time/F32Bits/holiday word preserve bits instead of gtker's calendar validation. |
| PLAYER_LOGOUT, LOGOUT_REQUEST, LOGOUT_CANCEL | same-name `login_logout/*.wowm`; `shared/{cmsg_player_logout,cmsg_logout_request,cmsg_logout_cancel}_vanilla_tbc_wrath.rs` | `Server/Packets/CharacterPackets.h:47–105`, explicit empty `Read` methods; `Handlers/MiscHandler.cpp:416–499`, typed handlers. Empty fields are explicit, not inferred solely from missing reads. |
| LOGOUT_RESPONSE | `login_logout/smsg_logout_response.wowm`; `shared/smsg_logout_response_vanilla_tbc_wrath.rs`, `test_wrath::smsg_logout_response0` | `Server/Packets/CharacterPackets.cpp:30–35`, `LogoutResponse::Write`; `MiscHandler.cpp:435–448` emits u32 reason plus uint8 instant for every result. Agreement: 5 unconditionally. Closed gtker result/speed enums do not authorize dropping/rejecting non-layout raw values. |
| LOGOUT_COMPLETE, LOGOUT_CANCEL_ACK | same-name `login_logout/*.wowm`; `shared/{smsg_logout_complete,smsg_logout_cancel_ack}_vanilla_tbc_wrath.rs`; complete has Wrath source fixture | `CharacterPackets.h:66–90`, explicit zero-body `Write` methods; `Server/WorldSession.cpp:852`, logout complete; `MiscHandler.cpp:488`, cancel ack. Agreement: 0. |
| PING, PONG | `ping_pong/{cmsg_ping,smsg_pong}.wowm`; `shared/{cmsg_ping,smsg_pong}_vanilla_tbc_wrath.rs`, `test_wrath` byte fixtures | `Server/WorldSocket.cpp:740–805`, `WorldSocket::HandlePing`; reads two u32, writes original first u32 in PONG. Agreement: 8/4; speed checks are application policy. |
| TIME_SYNC_REQ, TIME_SYNC_RESP | `login_logout/{smsg_time_sync_req,cmsg_time_sync_resp}.wowm`; `shared/{smsg_time_sync_req,cmsg_time_sync_resp}_tbc_wrath.rs` | `Server/WorldSession.cpp:1511–1516`, `SendTimeSync`; `Handlers/MovementHandler.cpp:926–932`, `HandleTimeSyncResp`. Agreement: 4/8, full independent u32 fields; no matching in codec. |
| TRIGGER_MOVIE | `login_logout/smsg_trigger_movie.wowm`; `wrath/smsg_trigger_movie.rs` | `Player.cpp:5866–5871`, `Player::SendMovieStart`; agreement: u32 movie ID, 4. |
| COMPLETE_MOVIE | `login_logout/cmsg_complete_movie.wowm`; `wrath/cmsg_complete_movie.rs` | AC `Opcodes.cpp:1256` is NULL, no exercised body. Supplemental TrinityCore reader below corroborates explicit empty body. Do not claim AC agreement. |
| BOOTME | `login_logout/cmsg_bootme.wowm`; `shared/cmsg_bootme_vanilla_tbc_wrath.rs`, no source fixtures | AC `Opcodes.cpp:132` is NULL; no exercised reader/writer. Console comment alone is not native applicability/body proof. [Native endpoint review](native-bootme.md) closes the row as reviewed catalog-only/nonblocking, with no admitted body codec. |
| KEEP_ALIVE | `login_logout/cmsg_keep_alive.wowm`, Wrath 0407 branch; `wrath/cmsg_keep_alive.rs` | Original build-12340 client code at `0x408520–0x408562` pushes opcode `0x0407`, writes it via `CDataStore::Put(u32)` at `0x47B0A0`, then sends the store through `ClientServices::Send` at `0x6B0B50`; no body writes precede send. This establishes an empty client body. AC `WorldSocket.cpp:452–461` resets timeout without examining body, so AC does not independently establish empty length. |

Supplemental TrinityCore `92127cd6252edb96fbfa36540db0eba17d0031fa`, **3.3.5**
branch: `src/server/game/Server/Packets/MiscPackets.h:478–485` explicitly declares
`CompleteMovie(CMSG_COMPLETE_MOVIE)` and empty `Read`; `Handlers/MiscHandler.cpp:797`,
`HandleCompleteMovie`; opcode registration @1256 wires that typed handler.
This is additional operational evidence for COMPLETE_MOVIE despite AC's NULL.
It is not evidence for BOOTME. No supplemental dependency enters normal tests.

Original client binary `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, Binana profile `3.3.5a-windows-386`, supplies direct KEEP_ALIVE writer evidence at `0x408520–0x408562`. This resolves KEEP_ALIVE body length only; BOOTME's separate reviewed disposition is in [native-bootme.md](native-bootme.md). WowPacketParser `bdb1f22f134a7b324b689aa0462677d7b5125dea` build-12340 `HandleTriggerSequence` reads only u32; the extra 9.1.5 word does not apply.

All literals were laid out from the field table, without calling a serializer.
`LIVE-TIME` deliberately uses AC's decimal speed rounded to IEEE-754 binary32
(`3C88888A`), not the older gtker 1/60 fixture's `3C888889`. Raw cases test
structural preservation, not native emission. Frame lengths were derived
independently as body + 4/2 opcode bytes, then written as big-endian size words.
Neither raw unknown values nor mutually independent logout fields cause new
branches or optional tails. See [SPEC-016](../../../specs/implemented/SPEC-016-world-login-logout-and-liveness.md).

## Implementation and native-disposition review

Implementation re-inspected the above pinned definitions and generated
read/write/size/direction paths, available fixture sections, AC typed
CharacterPackets readers/writers and exercised MiscHandler/Player/WorldSocket/
WorldSession/MovementHandler paths. Shared AC ByteBuffer integer operators use
`append<uint32>` / `read<uint32>` and endian conversion; local implementations
reuse existing checked Reader/Writer and lossless calendar/F32Bits primitives.
COMPLETE_MOVIE still has no exercised AC reader; inspected applicable
TrinityCore `MiscPackets.h::CompleteMovie::Read` is explicitly empty. No AC
agreement is claimed for it or KEEP_ALIVE's exact body size.

KEEP_ALIVE's cached original instructions at `0x408534` push opcode 0407;
`0x40853C–0x40854F` initialize the store, `0x408556` calls word writer 47B0A0,
then `0x408562` sends through 6B0B50 with no intervening body writes. This
reconfirms the already admitted empty contract, not a new guess from AC's TODO.
The preexisting synthetic frame accidentally began `04 00` (1024-byte size),
contradicting the documented big-endian size 4. Corrected fixture is
`00 04 07 04 00 00`; named public regression
`keep_alive_frame_size_is_big_endian_and_body_is_empty` checks those literal
bytes, frame metadata, empty body decoding and exact framing. This corrects
fixture data only; no shared framing behavior changed.

BOOTME's earlier incomplete string/literal search is superseded by
[native-bootme.md](native-bootme.md). That review resolves all console-register
calls (40 named registrations, 14 table-driven commands, CVar binding), missing
command fallback, logout's computed 004A/004B opcodes, literal-1 word-writer
candidates and native callback registration/dispatch. No concrete native BOOTME
endpoint is admitted. Its disposition is reviewed catalog-only / nonblocking,
not a guessed empty body or proof of universal nonexistence. New concrete
native evidence must reopen the row. `unresolved/frame-bootme.hex` remains a
historical synthetic source candidate, not an accepted/rejected native fixture.

`tests/spec_016.rs` explicitly exercises every reviewed positive/error body and
frame above: independent decoded fields and independently constructed writes,
all strict prefixes/tails, exact body/frame lengths and directional catalog
resolution. Thirteen tests include arbitrary-byte acceptance/byte-preservation
properties, structured full-width fields, scalar boundaries and nonfinite float
words. Global typed payload dispatch remains SPEC-068-owned; no opaque success
or replacement dispatch layer is introduced here. No untrusted counts or
wire-driven allocation loops exist; encoders reserve fixed exact capacity and
expose output only on success. Public failures do not mutate input/messages or
external output/cipher state.

Local verification: `cargo test --test spec_016 --test architecture --test target`
passes (13 SPEC-016 tests, 13 architecture checks, fixed-target check).
`make check` passes nightly formatting, all-target/all-feature warning-denied
Clippy, all-feature tests/doctests, and warning-denied rustdoc. Catalog fixture
codec-state columns were updated for exactly the fourteen delivered rows;
BOOTME retains no codec and explicitly exposes `ReviewedCatalogOnly` evidence.
Hosted CI and decoder fuzz infrastructure remain
unavailable; proptest is not fuzz assurance.
