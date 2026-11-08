# SPEC-068 bounded catalog-row reassessment

This review reclassifies five runtime-unimplemented candidates, assigns bounded
dispositions to four SPEC-059, five SPEC-066, ten SPEC-061, and sixteen
SPEC-062 catalog-only rows, and synchronizes 68 fixture evidence markers to dispositions already
recorded in `specs/COVERAGE.md`. It does not establish universal absence or
admit empty bodies. All 65 previously provisional SPEC-064 rows and the sole
SPEC-062 `0x0002` layout candidate now have bounded `ReviewedCatalogOnly`
dispositions; all remain codec-free with catalog direction metadata retained. The
three former `DirectionReviewRequired` markers (`0x038E`, `0x03AE`, `0x03DF`)
are now `ReviewedCatalogOnly` for their unadmitted reverse directions; supported
codec directions and direction claims are unchanged.
Five additional source-evidenced SPEC-064 routes now have typed coverage: four
new codecs (`0x0017`, `0x03C0`, `0x01E1`, `0x0295`) and shared item-parser
route `0x039B`. Three generic-handler/stub rows (`0x03A9`, `0x0406`, `0x04FC`)
received bounded `ReviewedCatalogOnly` dispositions without body or empty-layout
claims.

## Source identities

- Original client: build-12340 PE32/i386, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

## gtker gap crosswalk

`tests/fixtures/spec_068/gtker-opcode-map.tsv` records all 907 values in the
pinned `opcode_to_name.rs` map. `tests/spec_068_source_gap_audit.rs` derives the
403 catalog values absent from that map, then checks each against its individual
`COVERAGE.md` owner row, canonical name, catalogued direction claims, codec
status, layout field, and source rationale. This closes the inventory
crosswalk—not native-runtime membership or universal-absence review. The 65 former `CatalogOnly` rows and sole former
`LayoutCandidate` now have bounded dispositions; new concrete endpoint/body
Evidence must reopen a row rather than be masked by these statuses.

For each bounded disposition below, wowdecomp contains only an opcode enum
entry (including alternate names where noted), not an operational body
reader/writer. AzerothCore registrations and wowm declarations are comparison
evidence, not proof of build-12340 client use. Rows retain direction metadata,
remain unimplemented, and make no body or traffic-absence claim.

A separate focused SPEC-064 pass found eight native endpoint/body candidates.
Five rows (`0x0017`, `0x03C0`, `0x01E1`, `0x0295`, `0x039B`) now have typed
routes; the three registered generic-handler/stub rows and all 65 other
SPEC-064 catalog-only rows now have bounded `ReviewedCatalogOnly` dispositions.
The `0x0002` wowm CString remains an unadmitted candidate, not a body contract.
See the [SPEC-064 dossier](../../tests/fixtures/spec_064/README.md).

## Reviewed SPEC-042 reverse-direction candidates

The fixture evidence marker for each row now matches the bounded review already
recorded by SPEC-042. `0x038E` retains its native C→S sender; no S→C reader or
writer was found in the focused review, so that direction remains unadmitted.
`0x03AE` and `0x03DF` retain their native S→C codecs; their C→S candidates are
reviewed catalog-only, with ready-check requests routed on `0x0322` and no
client squelch writer found. No direction, codec, or wire body changed. See the
[SPEC-042 dossier](spec-042-review.md) and corresponding `COVERAGE.md` rows.
These are bounded direction dispositions, not universal-absence or no-traffic
claims.

## Bounded dispositions

| Opcode | Review and disposition |
| --- | --- |
| `0x0070 CMSG_GROUP_CANCEL` | Retain catalog-only. The native dossier classifies all 192 exact immediate hits and finds no sender, handler-map registration, or protocol-context endpoint. wow_messages' empty declaration and AzerothCore `Handle_NULL` are not native proof. See [SPEC-042 review](spec-042-review.md#group-candidate-dispositions-and-source-comparisons). |
| `0x0075 CMSG_GROUP_UNINVITE` | Retain catalog-only. The native dossier classifies all 46 exact immediate hits and finds no sender or protocol-context endpoint. The wowm CString and AzerothCore reader do not establish native client use. Keep distinct from `0x0076 CMSG_GROUP_UNINVITE_GUID`, whose native sender is established. See [SPEC-042 review](spec-042-review.md#group-candidate-dispositions-and-source-comparisons). |
| `0x00A8 CMSG_CHANNEL_MODERATE` | Retain catalog-only. wowm and AzerothCore provide a CString candidate and active handler, but native review found no sender, handler registration, or packet-context use; all 110 exact immediate hits were disambiguated. See [SPEC-045 review](spec-045-review.md#reviewed-catalog-only--nonblocking-dispositions). |
| `0x029A CMSG_GMTICKETSYSTEM_TOGGLE` | Retain catalog-only. wow_messages' empty declaration is not native proof; AzerothCore has no active client reader. The reviewed native literal candidates at `0x005221B3`, `0x006CC26F`, and `0x008E22CC` are local/UI/helper uses, not datastore reads or network sends. The native handler map has no active message-specific handler. See [SPEC-059 implementation-plan research](../../.codex/spec-059-implementation-plan.md#1-scope-and-row-disposition). |
| `0x03D4 CMSG_GET_CHANNEL_MEMBER_COUNT` | Retain catalog-only, distinct from `0x03D2 CMSG_CHANNEL_DISPLAY_LIST`. The native member-count UI path sends `0x03D2`; no native `0x03D4` sender/receiver was found, and its only exact immediate hit is a stack-frame size. wowm/AzerothCore CString candidates do not establish native use. See [SPEC-045 review](spec-045-review.md#reviewed-catalog-only--nonblocking-dispositions). |

The source and native results support these bounded review statuses, not
universal-absence claims. Reopen rows if concrete endpoint/body evidence appears.

## SPEC-064 remaining row review

[`catalog-row-review.tsv`](../../tests/fixtures/spec_068/catalog-row-review.tsv)
records all 68 unimplemented SPEC-064 rows plus `0x0002` under SPEC-062, with
prior evidence marker, direction claims, native literal/name-candidate counts,
handler-map count, four-source findings, and final disposition. The 65 former
`CatalogOnly` markers and `0x0002`'s former `LayoutCandidate` now become
`ReviewedCatalogOnly`; the three previously reviewed `0x03A9`, `0x0406`, and
`0x04FC` rows remain included for owner-set parity. No row gains a codec or body
contract.

The exact native immediate-index findings are adjudicated per row. `0x000C`'s
91 hits were classified in its dossier. The remaining nonzero literal hits
include connection/frame constants (`0x001F`, `0x0024`, `0x0028`), Rain render
values (`0x0025`, `0x0400`), and character-create/result/stamp values
(`0x002E`, `0x002F`, `0x0030`). The two `0x002E` references initialize/log
character-create state while the nearby request writes `0x0036`; the `0x002F`
reference compares a result byte. Function-name candidates for `0x0028` and
`0x0221` resolve to other registered messages (`0x01E1` and `0x04D8`), not
senders for those client candidates. `0x02B5`/`0x02B6` matches are generic
script APIs, including direction-conflicting sends; `0x04CA` matches local
profile-file helpers. These indexes are bounded leads, not exhaustive endpoint
proof; zero hits do not prove absence.

The pinned wowdecomp names are enum-only except reviewed generic handler/stub
routes. AzerothCore registers the client candidates as `STATUS_NEVER` /
`Handle_NULL` and server candidates as `STATUS_NEVER` without writers. The
pinned 907-name wow_messages map omits all 65 SPEC-064 values. `0x0002` retains
wowm's lower-priority CString candidate as explicitly unadmitted. These findings
support codec-free bounded review, not universal absence, empty bodies, or no
traffic. Reopen on concrete source evidence.

## SPEC-064 generic-handler and stub dispositions

The focused native registrations for `0x03A9` and `0x0406` target generic
`Packet_Group_9`. The bounded switch in wowdecomp `Player_C.cpp` contains no
case for either opcode and its default returns `0`; this does not establish an
empty body or server production. `0x04FC` targets a native stub that returns `1`
without reading the datastore; this likewise does not establish an empty body.
All three remain codec-free with catalog direction metadata unchanged. Their
bounded `ReviewedCatalogOnly` status means only that reviewed evidence yields no
admitted body contract; reopen if message-specific body or writer evidence
appears. See the [SPEC-064 dossier](../../tests/fixtures/spec_064/README.md).

## Additional SPEC-059 catalog-only dispositions

The approved SPEC-059 plan's bounded native/source findings were revisited after
all 21 admitted directions gained codecs. These four rows remain catalog-only;
no body layout or packet-use claim is inferred:

| Opcode | Review and disposition |
| --- | --- |
| `0x0327 CMSG_GM_UPDATE_TICKET_STATUS` | Native literal `0x0092BB49` reaches local record helper `0x008CFFF0`, not CDataStore/ClientServices; AzerothCore registers `Handle_NULL`. This does not establish a body. |
| `0x03CA CMSG_GM_SHOW_COMPLAINTS` | Native literal `0x0057841B` is a `CFormula__GetVariableValue` script-variable selector; AzerothCore has `Handle_NULL`. No packet body is admitted. |
| `0x04F2 SMSG_GMRESPONSE_CREATE_TICKET` | No matching native endpoint, wowdecomp body path, or AzerothCore typed body in reviewed evidence. |
| `0x04F3 CMSG_GMRESPONSE_CREATE_TICKET` | No matching native sender, wowdecomp body path, or AzerothCore typed body in reviewed evidence. |

For all four, wowdecomp enum presence is not an operational codec. Findings are
bounded to retained evidence and do not prove universal absence or an empty
body. Direction metadata remains unchanged. Together with `0x029A`, all five
SPEC-059 catalog-only rows now have bounded `ReviewedCatalogOnly`
dispositions; all remain codec-free.

## Additional SPEC-066 catalog-only dispositions

After SPEC-066's six planned codecs were implemented, its five deferred rows
received bounded `ReviewedCatalogOnly` dispositions. Review reuses the retained
native/source work in the [SPEC-066 dossier](../../tests/fixtures/spec_066/README.md#bounded-candidate-source-review):

| Opcode | Review and disposition |
| --- | --- |
| `0x0033 CMSG_AUTH_SRP6_BEGIN` | Native Grunt `FileStatus` sends numeric byte `0x33` plus a u64 offset over separate login file-transfer protocol; this is not a world SRP6 packet path. |
| `0x0034 CMSG_AUTH_SRP6_PROOF` | Native Grunt rejection/completion sends numeric byte `0x34` over separate login file-transfer protocol; this is not a world SRP6 packet path. |
| `0x0035 CMSG_AUTH_SRP6_RECODE` | Reviewed native immediate hits are numeric/character-processing uses, not a traced world sender. |
| `0x0039 SMSG_AUTH_SRP6_RESPONSE` | Focused native hits are ASCII `'9'` comparisons in `ClientServices::GetClientStamp`, not a world opcode dispatch; no direct handler registration was found. |
| `0x0513 CMSG_DROP_NEW_CONNECTION` | No hit appears in the retained immediate-literal index and no message-specific sender was traced; index coverage is bounded and is not universal-absence evidence. |

Across these rows, wowdecomp and AzerothCore provide enum/registration evidence
but no operational world body path; wowm has no matching body declaration.
AzerothCore uses `Handle_NULL` for client candidates and marks server candidate
`STATUS_NEVER`. These observations support bounded catalog-only dispositions
only: they do not prove universal absence, body layout, or packet use. Existing
direction metadata remains unchanged and all five stay unimplemented.

## Additional SPEC-061 catalog-only dispositions

The SPEC-061 plan's deferred native/source review was revisited after its 13
admitted codecs were implemented. All ten rows remain unimplemented and have no
admitted body. Retained evidence identifies no concrete world packet path:

| Opcode | Bounded review |
| --- | --- |
| `0x02F9 SMSG_MINIGAME_MOVE_FAILED` | No matching native receiver/body path was found in bounded review. |
| `0x0334 CMSG_LOTTERY_QUERY_OBSOLETE` | Native allocator-adjacent numeric hit is not packet evidence. |
| `0x0335 SMSG_LOTTERY_QUERY_RESULT_OBSOLETE` | No matching native receiver/body path; remaining hits are arithmetic/unrelated constants. |
| `0x0336 CMSG_BUY_LOTTERY_TICKET_OBSOLETE` | No matching native sender/body path; remaining hits are arithmetic/unrelated constants. |
| `0x0337 SMSG_LOTTERY_RESULT_OBSOLETE` | Native `0x0092BB7C` hit is an allocator-adjacent source-line/argument value, not packet use. |
| `0x0449 CMSG_SAVE_DANCE` | Native/wowdecomp `DanceCache::Save` writes cache files; no network sender is established. Cache is configured disabled. |
| `0x044D CMSG_LOAD_DANCES` | Native `LoadDance` accesses local cache; cache-miss query sends configured `0x0451 CMSG_DANCE_QUERY`, not `0x044D`. |
| `0x0454 CMSG_DELETE_DANCE` | Native `InternalDelete` leads destroy/free hash-node routines, not a packet sender. |
| `0x0456 CMSG_LEARN_DANCE_MOVE` | Native `0x009179D5` compares a local return/error value, not an opcode dispatch. |
| `0x0457 CMSG_UNLEARN_DANCE_MOVE` | No matching native sender/body path was found in bounded review. |

For these ten, pinned wowdecomp has no matching packet-body path, AzerothCore
has no operational body path beyond catalog registrations, and wow_messages has
no matching body declarations. The reviewed native literal/name leads are
adjudicated in the [SPEC-061 dossier](../../.codex/spec-061-implementation-plan.md#2-completed-research-and-frozen-contracts).
These are bounded `ReviewedCatalogOnly` dispositions, not universal-absence,
traffic, or empty-body claims. Direction metadata stays unchanged. Reopen any
row if concrete endpoint or body evidence appears.

## Additional SPEC-062 catalog-only dispositions

SPEC-062's two admitted S→C codecs are implemented. The other 16 rows received
bounded review using the focused native evidence and pinned-source comparison
in the [SPEC-062 plan](../../.codex/spec-062-implementation-plan.md#2-completed-research-and-frozen-evidence):

| Opcode | Bounded review |
| --- | --- |
| `0x0003 SMSG_DBLOOKUP` | No message-specific native endpoint was established. |
| `0x000A CMSG_ZONE_MAP` | Zone-map API/name references did not establish a packet sender. |
| `0x000B SMSG_ZONE_MAP` | No message-specific native receiver/body path was established. |
| `0x000F CMSG_RECHARGE` | Rune-recharge name references did not establish a packet sender. |
| `0x0011 CMSG_CREATEMONSTER` | Command-name references did not establish a message-specific sender. |
| `0x0012 CMSG_DESTROYMONSTER` | Command-name references did not establish a message-specific sender. |
| `0x0016 CMSG_MAKEMONSTERATTACKGUID` | No message-specific sender/body path was established. |
| `0x0018 CMSG_FORCEACTION` | Generic force-action references did not establish this message's sender. |
| `0x0019 CMSG_FORCEACTIONONOTHER` | Generic force-action references did not establish this message's sender. |
| `0x001A CMSG_FORCEACTIONSHOW` | No C→S path was established; separate `0x001B SMSG_FORCEACTIONSHOW` has a native S→C receiver and codec. |
| `0x0020 CMSG_UNDRESSPLAYER` | Command-name references did not establish a message-specific sender. |
| `0x0021 CMSG_BEASTMASTER` | Command-name references did not establish a message-specific sender. |
| `0x0022 CMSG_GODMODE` | No C→S path was established; separate `0x0023 SMSG_GODMODE` has a native S→C receiver and codec. |
| `0x0027 CMSG_SET_WORLDSTATE` | World-state name references did not establish a message-specific sender. |
| `0x002D CMSG_SEND_EVENT` | Generic SendEvent references did not establish this message's packet path. |
| `0x0031 CMSG_ADVANCE_SPAWN_TIME` | Zone/spawn references did not establish a message-specific sender. |

The focused native probe found direct message-handler registrations only for
admitted `0x001B` and `0x0023`; generic names and numeric hits were not treated as
endpoints. For these 16, wowdecomp `Types.h` contains enum metadata but no
operational body path; AzerothCore has registration metadata without body
readers/writers; wow_messages has no matching body declaration. The bounded
review does not prove universal absence or no traffic. Direction metadata stays
unchanged and all rows remain unimplemented. `0x0002 CMSG_DBLOOKUP` now has a
bounded `ReviewedCatalogOnly` disposition; its lower-priority CString candidate
remains unadmitted.

Separately, 68 fixture rows whose `COVERAGE.md` codec disposition already said
`reviewed catalog-only` were synchronized from evidence marker `CatalogOnly` to
`ReviewedCatalogOnly`; no direction or codec state changed. Their row-level
rationales remain in `COVERAGE.md` and linked owner dossiers.

## Reviewed candidate: `0x0002 CMSG_DBLOOKUP`

The row now has a bounded `ReviewedCatalogOnly` disposition and no codec.
wowm's CString remains an unadmitted candidate; pinned wowdecomp has only the
enum in `WoW/Source/Net/Types.h:10–57`, and AzerothCore registers
`STATUS_NEVER`/`Handle_NULL` without a body reader/writer. Context review of
native `WowConnection__Send` (`0x004675F0`) confirms immediate hits at
`0x0046761C`/`0x00467635` assign local return/status value 2, not a packet opcode.
The broader cached index contains generic references but no established
message-specific endpoint or body. This review neither adopts the CString nor
claims an empty body or absent traffic. See [SPEC-062 source review](../../tests/fixtures/spec_062/README.md),
the retained [native pseudocode](../../.upstream/native-12340/rea/protocol-candidate-pseudocode.jsonl),
and [`COVERAGE.md`](../../specs/COVERAGE.md#world-opcode-inventory).
