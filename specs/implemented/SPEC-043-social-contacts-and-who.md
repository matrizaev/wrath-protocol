# SPEC-043: Social contacts and who queries

Status: **implemented and archived**. All 24 owned opcode slots have codecs
for their admitted directions. Both stand-state layouts have direct native
sender/receiver traces and no SPEC-071 evidence exception applies.

Prerequisites: [SPEC-042](SPEC-042-groups-and-raids.md).

## Scope and ownership

This spec owns contact/friend/ignore/note status packets, WHO/WHOIS queries,
RWHOIS, stand state, played time, title and related player metadata. Public
owned message bodies live in `world::messages::social`. Socket/session
orchestration, application conversions, persistence, gameplay authorization,
identity eligibility, and native packet framing remain caller-owned. No
reference-code dependency or source generator was added.

Each body type exposes exact-body decode, encode, and encoded-length APIs.
All decoders reject truncation and trailing bytes. `WireCString` retains raw
string bytes without normalization or UTF-8 interpretation; GUIDs are full
little-endian u64 values. Raw numeric statuses, masks, selectors, and unknown
bits are preserved unless the wire contract selects a conditional layout.

## Wire contracts

All multibyte integers are little-endian. `CString` means bytes through the
first NUL terminator; in-memory `WireCString` excludes that terminator.

| Opcode | Direction | Body layout and invariants |
| --- | --- | --- |
| `0x0062 CMSG_WHO` | C→S | `u32` min level, `u32` max level, player CString, guild CString, raw race `u32`, raw class `u32`, zone count `u32` (0–10), zone IDs `u32[count]`, search-string count `u32` (0–4), search C strings. Counts are validated before allocation/iteration. |
| `0x0063 SMSG_WHO` | S→C | Displayed-player count `u32`, total-match count `u32`, then displayed rows: name CString, guild CString, level `u32`, class `u32`, race `u32`, gender `u8`, zone `u32`. Displayed count derives from row count; total matches is independent. Native receiver's 0x30/0x60-byte buffers require name/guild terminators within capacities: content maxima 47/95 bytes. |
| `0x0064 CMSG_WHOIS` | C→S | Character-name CString. |
| `0x0065 SMSG_WHOIS` | S→C | Response-message CString. Native 0x100-byte destination buffer requires terminator within capacity: maximum content 255 bytes. |
| `0x0066 CMSG_CONTACT_LIST` | C→S | Raw list-selection flags `u32`. |
| `0x0067 SMSG_CONTACT_LIST` | S→C | Raw list flags `u32`, relation count `u32`, relations: full GUID `u64`, raw relation flags `u32`, note CString. Relation flag bit 0 selects friend status `u8`; status 0 has no details, nonzero status selects area/level/class `u32` each. After all relations, native client may consume one 16-byte encrypted-module key. Complete bodies allow no key or exactly one full key; key stays private and redacted from `Debug`. |
| `0x0068 SMSG_FRIEND_STATUS` | S→C | Raw status `u8`, full GUID `u64`; status 2 adds flags `u8` plus area/level/class `u32`; 6 adds note CString then those fields; 7 adds note CString; 26 adds flags `u8`; 27 adds area `u32`; all other raw statuses have no selected tail. |
| `0x0069 CMSG_ADD_FRIEND` | C→S | Name CString, note CString. |
| `0x006A CMSG_DEL_FRIEND` | C→S | Full GUID `u64`. |
| `0x006B CMSG_SET_CONTACT_NOTES` | C→S | Full GUID `u64`, note CString. |
| `0x006C CMSG_ADD_IGNORE` | C→S | Name CString. |
| `0x006D CMSG_DEL_IGNORE` | C→S | Full GUID `u64`. |
| `0x0101 CMSG_STANDSTATECHANGE` | C→S | Raw state `u32`; native sender and matching server reader establish layout; no gameplay-state validation. |
| `0x01CC CMSG_PLAYED_TIME` | C→S | Raw trigger `u8`; native sender uses 0 for silent request and 1 for UI event. Other octets remain representable. |
| `0x01CD SMSG_PLAYED_TIME` | S→C | Total seconds `u32`, current-level seconds `u32`, raw trigger `u8`. |
| `0x01FE SMSG_RWHOIS` | S→C | Account-count `u32`: `0xFFFF_FFFF` failure, 0 not-found, and 1–`0xFFFF_FFFE` account records. `0xFFFF_FFFF` is reserved and rejected as a record count because decoder interprets it as failure. Each record is account CString, character count `u32`, current-character index `u32`, then character C strings. No application count/identity rules. |
| `0x029D SMSG_STANDSTATE_UPDATE` | S→C | Raw state `u8`; native receiver and matching server writer establish layout; unknown values preserved. |
| `0x031C SMSG_INVALIDATE_PLAYER` | S→C | Full GUID `u64`; native GUID-kind checks are not codec validation. |
| `0x0373 SMSG_TITLE_EARNED` | S→C | Raw title `u32`, raw status `u32`. |
| `0x0374 CMSG_SET_TITLE` | C→S | Raw title selector `u32`. Client UI rate limiting is not a codec rule. |
| `0x03C1 SMSG_CROSSED_INEBRIATION_THRESHOLD` | S→C | Full GUID `u64`, raw threshold/state `u32`, raw item ID `u32`. |
| `0x03C9 SMSG_FEATURE_SYSTEM_STATUS` | S→C | Raw complaint-system status `u8`, raw voice-chat status `u8`. |
| `0x0419 CMSG_SET_PLAYER_DECLINED_NAMES` | C→S | Full GUID `u64`, base-name CString, exactly five declined-name C strings in native order. UI name validation is not a codec rule. |
| `0x041A SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` | S→C | Raw result `u32`; success requires full GUID `u64`. Error bodies accept the native-consumed 4-byte result alone or the canonical 12-byte server result+GUID. Native error callback leaves any GUID unread and establishes no EOF rule. |

`ContactRelation`, `ContactFriendState`, `WhoFilters`, `SmsgFriendStatus`, and
`SmsgRWhois` constructors protect conditional invariants. Relation masks and
all other bitmasks preserve unknown bits. Unknown friend-status values remain
raw and select the native common-prefix-only layout.

## Evidence and source decisions

The complete row-by-row native traces, exact frozen revisions, lower-source
comparisons, discrepancy analysis, cache locators, and static-analysis limits
are in the [SPEC-043 evidence dossier](../../docs/evidence/spec-043-review.md).
Native build-12340 directions and body layouts were checked in original
client disassembly; wowdecomp reconstruction, matching AzerothCore, and pinned
wow_messages were compared per row and conditional branch.

Key source corrections applied in favor of native instructions:

- WHO result numeric fields use native u32 widths for level/class/race/zone and
  u8 gender, rather than generated narrow enum candidates.
- Contact-list relation detail fields follow every nonzero native friend
  status, not only generated `ONLINE` status 1.
- Friend-status body includes native branches 2, 6, 7, 26, and 27; generated
  fixed status/GUID declarations omit these branches.
- Played-time trigger, feature-system values, title-earned status, and related
  selectors remain raw rather than normalized bools/enums.
- `SMSG_RWHOIS` is retained as a native-registered and parsed S→C message even
  though pinned wow_messages/AzerothCore provide no matching codec/writer. Its
  catalog evidence tag remains `CatalogOnly` to record absence of a pinned
  wow_messages layout; `Implemented` codec status comes from native receiver
  evidence, per [the catalog evidence distinction](../CONTRACT.md#row-admission-and-nonblocking-catalog-only-dispositions).
- `0x041A` preserves both observed contracts without claiming native error
  length: pinned AzerothCore writes result and GUID unconditionally, and pinned
  wow_messages declares the same 12-byte output; native `OnCharDeclineResult`
  (`0x004DA190`) reads GUID only on success and returns on errors after result.
  The codec therefore accepts the 12-byte canonical sender output and a 4-byte
  exact error body containing all native-consumed fields. No native EOF or
  rejection of unread suffix bytes is claimed.
- Native `GetString` (`0x0047B480`) copies into a caller-sized buffer and
  requires NUL before that capacity is exhausted. WHO result name/guild buffers
  are `0x30`/`0x60` bytes; WHOIS response buffer is `0x100` bytes. On a full
  buffer without NUL, the helper moves its datastore cursor to one past the
  packet end and clears the first destination byte; it does not safely truncate
  or report a typed error. Successful native parsing therefore supports at most
  47/95/255 content bytes for those fields. The codec enforces these bounds on
  decode and encode, preventing outputs the native receiver cannot parse.
  Boundary tests cover maximum-fitting strings and one-byte-over failures.
- WHO zone/search maxima 10/4 are established by native sender storage,
  build-matching declaration ranges, and AzerothCore receiver checks. No other
  application caps or gameplay policies are imported.

No captures or client/server execution establish compatibility. Static parser
control flow does not prove packet boundaries or generic EOF policy. This
library's complete-body APIs reject trailing bytes as required by the shared
codec contract. Both stand-state layouts have direct native traces; SPEC-071's
source-consensus exception does not apply to them.

## Fixtures and validation

`tests/fixtures/spec_043/README.md` indexes 35 independent synthetic body
literals in `social-codecs.hex` (not captures), including minimal and canonical
error bodies plus the success declined-name result. Public tests independently
construct exact WHO/WHOIS boundary bodies for native buffer maxima and
one-byte-over cases. Tests in
`tests/spec_043.rs` exercise exact decode/encode/length, every fixture prefix,
including the accepted result-only error form, trailing bytes, conditional
layouts, optional key presence and failure cases, WHO count limits/boundaries,
RWHOIS sentinels/nested records, raw and unknown values, and arbitrary input.
RWHOIS encoding rejects account counts colliding with the native failure
sentinel. Property tests supplement—not replace—independent expected-byte
fixtures. No differential oracle harness or
fuzz infrastructure is currently available; no fuzz assurance is claimed.

Validation results are recorded in [docs/bootstrap.md](../../docs/bootstrap.md)
and repository check output from the implementation review.
