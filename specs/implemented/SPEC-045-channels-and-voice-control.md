# SPEC-045: Channels and voice control

Status: implemented; required local quality gates passed; ready for independent review.

Prerequisite: [SPEC-044](SPEC-044-chat-and-emotes.md). This spec
owns 45 opcode slots: 40 admitted message directions with typed body codecs and
five reviewed catalog-only/nonblocking rows. Catalog-only does not mean an
empty body, absent traffic, or codec support. This is not a full global
build-12340 catalog or compatibility claim.

## Scope and dispositions

| Opcode | Message | Direction | Disposition / body contract |
| --- | --- | --- | --- |
| `0x0099` | `SMSG_CHANNEL_NOTIFY` | S→C | codec: selector, bounded channel CString, native selector-selected tail |
| `0x009A` | `CMSG_CHANNEL_LIST` | C→S | codec: channel CString |
| `0x009B` | `SMSG_CHANNEL_LIST` | S→C | codec: display u8, channel CString, flags u8, count u32, GUID+flags records |
| `0x009C` | `CMSG_CHANNEL_PASSWORD` | C→S | codec: two CStrings |
| `0x009D` | `CMSG_CHANNEL_SET_OWNER` | C→S | codec: two CStrings |
| `0x009E` | `CMSG_CHANNEL_OWNER` | C→S | codec: one CString |
| `0x009F` | `CMSG_CHANNEL_MODERATOR` | C→S | codec: two CStrings |
| `0x00A0` | `CMSG_CHANNEL_UNMODERATOR` | C→S | codec: two CStrings |
| `0x00A1` | `CMSG_CHANNEL_MUTE` | C→S | codec: two CStrings |
| `0x00A2` | `CMSG_CHANNEL_UNMUTE` | C→S | codec: two CStrings |
| `0x00A3` | `CMSG_CHANNEL_INVITE` | C→S | codec: two CStrings |
| `0x00A4` | `CMSG_CHANNEL_KICK` | C→S | codec: two CStrings |
| `0x00A5` | `CMSG_CHANNEL_BAN` | C→S | codec: two CStrings |
| `0x00A6` | `CMSG_CHANNEL_UNBAN` | C→S | codec: two CStrings |
| `0x00A7` | `CMSG_CHANNEL_ANNOUNCEMENTS` | C→S | codec: one CString |
| `0x00A8` | `CMSG_CHANNEL_MODERATE` | C→S | reviewed catalog-only/nonblocking; no native body contract |
| `0x039E` | `SMSG_VOICE_SESSION_ROSTER_UPDATE` | S→C | codec: session/header, local member, and count-selected remote records |
| `0x039F` | `SMSG_VOICE_SESSION_LEAVE` | S→C | codec: two full GUIDs |
| `0x03A0` | `SMSG_VOICE_SESSION_ADJUST_PRIORITY` | S→C | reviewed catalog-only/nonblocking; no native body contract |
| `0x03A1` | `CMSG_VOICE_SET_TALKER_MUTED_REQUEST` | C→S | reviewed catalog-only/nonblocking; no native body contract |
| `0x03A2` | `SMSG_VOICE_SET_TALKER_MUTED` | S→C | codec: full GUID + raw u8 |
| `0x03AF` | `CMSG_VOICE_SESSION_ENABLE` | C→S | codec: two raw u8 octets |
| `0x03B0` | `SMSG_VOICE_SESSION_ENABLE` | S→C | reviewed catalog-only/nonblocking; no native body contract |
| `0x03B1` | `SMSG_VOICE_PARENTAL_CONTROLS` | S→C | codec: two raw u8 octets |
| `0x03CC` | `CMSG_CHANNEL_SILENCE_VOICE` | C→S | codec: two CStrings |
| `0x03CD` | `CMSG_CHANNEL_SILENCE_ALL` | C→S | codec: two CStrings |
| `0x03CE` | `CMSG_CHANNEL_UNSILENCE_VOICE` | C→S | codec: two CStrings |
| `0x03CF` | `CMSG_CHANNEL_UNSILENCE_ALL` | C→S | codec: two CStrings |
| `0x03D2` | `CMSG_CHANNEL_DISPLAY_LIST` | C→S | codec: one CString |
| `0x03D3` | `CMSG_SET_ACTIVE_VOICE_CHANNEL` | C→S | codec: u32 + CString |
| `0x03D4` | `CMSG_GET_CHANNEL_MEMBER_COUNT` | C→S | reviewed catalog-only/nonblocking; native script sends `0x03D2` instead |
| `0x03D5` | `SMSG_CHANNEL_MEMBER_COUNT` | S→C | codec: CString + raw u8 + u32 |
| `0x03D6` | `CMSG_CHANNEL_VOICE_ON` | C→S | codec: one CString; native overrides empty wowm candidate |
| `0x03D7` | `CMSG_CHANNEL_VOICE_OFF` | C→S | codec: one CString |
| `0x03DA` | `SMSG_AVAILABLE_VOICE_CHANNEL` | S→C | codec: GUID + u8 + CString + GUID |
| `0x03DB` | `CMSG_ADD_VOICE_IGNORE` | C→S | codec: one CString |
| `0x03DC` | `CMSG_DEL_VOICE_IGNORE` | C→S | codec: full GUID |
| `0x03E0` | `SMSG_COMSAT_RECONNECT_TRY` | S→C | codec: active empty-body notification |
| `0x03E1` | `SMSG_COMSAT_DISCONNECT` | S→C | codec: active empty-body notification |
| `0x03E2` | `SMSG_COMSAT_CONNECT_FAIL` | S→C | codec: active empty-body notification |
| `0x03E3` | `SMSG_VOICE_CHAT_STATUS` | S→C | codec: raw u8 |
| `0x03EF` | `CMSG_SET_CHANNEL_WATCH` | C→S | codec: one CString |
| `0x03F3` | `CMSG_CLEAR_CHANNEL_WATCH` | C→S | codec: empty body; native sender overrides string candidates |
| `0x03FC` | `SMSG_VOICESESSION_FULL` | S→C | codec: active empty-body notification |
| `0x0410` | `CMSG_DECLINE_CHANNEL_INVITE` | C→S | codec: one CString |

## Wire contract

All multi-byte integers are little-endian. The owning Rust API is
`world::messages::channel`; every admitted message exposes complete-body
`decode_body`, `encode_body`, and exact encoded-length behavior. Client-originated
message types expose `OPCODE: u32`; server-originated types expose `OPCODE: u16`.
The body APIs contain no opcode or frame. They reject truncation and trailing
bytes; strict suffix rejection is crate policy, not native EOF proof.

### Channel notifications

`SMSG_CHANNEL_NOTIFY` body begins `selector:u8, channel_name:CString`. Native
channel-name buffer capacity is 128 bytes including NUL. Selectors `0x00..=0x24`
are represented by reason-specific `ChannelNotification` variants; tail table
and native trace are in the [evidence dossier](../../docs/evidence/spec-045-review.md#smsg_channel_notify-selector-table).
Selector `0x02` carries `flags:u8, zone_channel_id:u32, channel_flags:u32`, then
an optional CString if bytes remain; that CString has a 516-byte native buffer
including NUL. Player/owner-name tails use the same 516-byte capacity. Raw flags
and GUIDs are preserved. Selector `0x24` is an active native GUID branch with
no established semantic name. Unknown selectors above `0x24` retain raw value
and opaque remaining bytes; known selectors cannot be constructed with an
unknown-layout variant.

### Channel rosters and member count

`SMSG_CHANNEL_LIST` body is `display:u8, name:CString, channel_flags:u8,
count:u32, records`, each record `guid:u64, flags:u8`. The native name buffer
is 128 bytes including NUL. A zero display byte selects regular-list handling;
every nonzero byte selects display-list handling. Both native handlers compare
count as signed i32 in their record loops, so high-bit raw counts select no
records in either mode and remain preserved. For positive signed counts, the
decoder checks count × 9 feasibility against remaining bytes before
reserve/iteration. Member order and unknown raw flags are retained.

`SMSG_CHANNEL_MEMBER_COUNT` is `name:CString, flags:u8, count:u32`; native name
capacity is 128 bytes including NUL. Its count and flags remain raw values.

### Voice and COMSAT

`SMSG_VOICE_SESSION_ROSTER_UPDATE` carries session GUID u64, network ID u16,
session type u8, name CString (max 128 bytes including NUL), 16-byte key, raw
IPv4 u32, port u16, total member count u8, local GUID u64, local network ID u8,
local flags u8, then `max(count-1, 0)` records of full GUID u64, priority u8,
talker-priority u8, flags u8. Remote records are 11 bytes. Native formats the
header IP/port into an in-memory 32-byte address for each record; that derived
address is not on the wire. Native fixed array holds 40 remote records, so codec
rejects total counts above 41 before allocation. Count zero is preserved and
has no remote records. The session key is available through an explicit
accessor and redacted from `Debug` output.

`SMSG_VOICE_SESSION_LEAVE` is two full GUIDs. `SMSG_VOICE_SET_TALKER_MUTED`
is full GUID + raw u8. `SMSG_VOICE_PARENTAL_CONTROLS` is two raw u8 octets.
`SMSG_VOICE_CHAT_STATUS` is one raw u8. `SMSG_AVAILABLE_VOICE_CHANNEL` is
session GUID u64, type u8, bounded name CString, player GUID u64.
`CMSG_SET_ACTIVE_VOICE_CHANNEL` is raw type u32 + CString. `CMSG_VOICE_SESSION_ENABLE`
preserves both raw octets even though native senders derive them from booleans.

Native active handlers perform the named action and read no fields for
`SMSG_COMSAT_RECONNECT_TRY`, `SMSG_COMSAT_DISCONNECT`,
`SMSG_COMSAT_CONNECT_FAIL`, and `SMSG_VOICESESSION_FULL`; these are admitted
empty bodies, not catalog-only rows. Native `CMSG_CLEAR_CHANNEL_WATCH` sender
also emits an empty body. No case establishes packet-boundary or EOF policy.

## Catalog-only dispositions

`0x00A8`, `0x03A0`, `0x03A1`, `0x03B0`, and `0x03D4` remain visible in opcode
metadata and coverage, but have no codec. Their positive reference leads,
native path searches, exact literal-hit counts/classification, and scope limits
are recorded in the
[catalog-only review](../../docs/evidence/spec-045-review.md#reviewed-catalog-only--nonblocking-dispositions).
No empty codec or speculative message type is provided. Reopen a row if new
build-12340 wire evidence appears.

## Evidence, fixtures, and completion

Pinned wowdecomp, AzerothCore, and wow_messages revisions, native function
traces, source disagreements, selector layouts, cache reproduction, and
limitations are recorded in
[`docs/evidence/spec-045-review.md`](../../docs/evidence/spec-045-review.md).
Independent synthetic fixture provenance and byte-file index are in
[`tests/fixtures/spec_045/README.md`](../../tests/fixtures/spec_045/README.md);
its 59 stable-indexed literals each record expected fields, exact length, build,
direction, boundary, source locators, and derivation. Twenty-one public tests are in
`tests/spec_045.rs`. Tests exercise exact bytes, all
notification branches, truncation, trailing bytes, string/count bounds, raw
metadata, empty-body cases, catalog dispositions, and arbitrary decoder input
with exact re-encoding for every successful decode. Flat independent wire
records expose public fields; count-coupled roster/list state remains validated.
Tests cover strict prefixes for status, parental controls, full GUID, and
GUID-plus-octet bodies, and assert all 45 opcode identities and uniqueness.
Maximum roster count uses an independent 488-byte fixture
(`S045-039E-SC-MAX-*`); session-key `Debug` output
is redacted while explicit key access remains available.
No application authorization, channel policy, external voice transport,
sockets, sessions, or server runtime are owned here.
