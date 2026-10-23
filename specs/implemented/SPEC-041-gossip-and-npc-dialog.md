# SPEC-041: Gossip and NPC dialog

Status: **implemented and archived**. Seven directional payload codecs cover
seven admitted message rows. `0x0181` remains reviewed catalog-only/nonblocking
because no native protocol endpoint was found. `0x01B6` has a valid empty body:
its active native/wowdecomp handler displays the fixed error without body reads.
Native EOF behavior remains untraced. No full client compatibility, capture,
native EOF, or fuzz assurance is claimed.

Prerequisite: [SPEC-040](SPEC-040-quests.md). Implementation follows the
[shared contract](../CONTRACT.md) and canonical architecture.

## Scope and dispositions

Own eight world opcode rows. Socket/session orchestration, application-model
conversion, persistence, and gameplay policy remain caller-owned.

| Opcode | Canonical name | Direction | Disposition |
| --- | --- | --- | --- |
| `0x017B` | `CMSG_GOSSIP_HELLO` | C→S | codec |
| `0x017C` | `CMSG_GOSSIP_SELECT_OPTION` | C→S | codec |
| `0x017D` | `SMSG_GOSSIP_MESSAGE` | S→C | codec |
| `0x017E` | `SMSG_GOSSIP_COMPLETE` | S→C | codec |
| `0x0180` | `SMSG_NPC_TEXT_UPDATE` | S→C | codec |
| `0x0181` | `SMSG_NPC_WONT_TALK` | S→C catalog metadata | reviewed catalog-only / nonblocking; no native protocol endpoint in bounded review |
| `0x01B6` | `SMSG_PLAYERBINDERROR` | S→C | `death::SmsgPlayerBindError`; valid empty body; native/wowdecomp fixed-error handler reads no body fields; EOF untraced |
| `0x0224` | `SMSG_GOSSIP_POI` | S→C | codec |

Native `Net/Types.h` uses internal name `SMSG_QUERY_NPC_TEXT_RESPONSE` for
numeric opcode `0x0180`; record this as source evidence only. Runtime metadata
uses canonical name `SMSG_NPC_TEXT_UPDATE` and exposes no alternate-name API.

## Wire contracts

All integer fields are little-endian. CString fields preserve bytes, require a
terminating NUL, and exclude the NUL from their Rust value. Complete body
codecs reject trailing bytes. Native traces establish field accesses, not
transport EOF policy.

Native `CDataStore::GetString` (`0x0047B480`) copies at most its destination
capacity, including the NUL. If no NUL occurs within that capacity, it advances
the read cursor past the input and clears the destination; longer values are
not correctly consumed. Enforce content maxima one byte below each native
capacity:

| Message field | Native destination/capacity | Maximum content bytes |
| --- | --- | ---: |
| Gossip option `message` and `accept_text` | `Packet_SMSG_GOSSIP_MESSAGE`, `char text[2048]` (`0x0058B25C`, `0x0058B2A0`) | 2047 |
| Gossip quest `title` | `GossipQuestInfo::m_title[512]` (`0x0058B35C`) | 511 |
| NPC-text alternatives | `NPCText__Unpack`, `char buffer[3000]` (`0x0098E2FE`, `0x0098E34F`) | 2999 |
| Gossip POI `location_name` | `Packet_SMSG_GOSSIP_POI`, `char name[64]` (`0x0058A8B1`) | 63 |

### `CMSG_GOSSIP_HELLO` (`0x017B`, C→S)

Exactly one full u64 source GUID (8 bytes). GUID is raw; eligibility and target
identity are caller policy.

### `CMSG_GOSSIP_SELECT_OPTION` (`0x017C`, C→S)

| Order | Field | Width / rule |
| --- | --- | --- |
| 1 | source GUID | full u64 |
| 2 | menu ID | u32 |
| 3 | selected option ID | u32 |
| 4 | code | optional CString consuming all remaining bytes |

Fixed prefix is 16 bytes. Absent code and present empty CString differ. Native
sender includes code when the selected menu item is coded; that condition is
not represented by a body selector, so the body codec accepts either valid
wire shape without application menu state.

### `SMSG_GOSSIP_MESSAGE` (`0x017D`, S→C)

| Order | Field | Width / rule |
| --- | --- | --- |
| 1 | source GUID | full u64 |
| 2 | menu ID | u32 |
| 3 | title text ID | u32 |
| 4 | option count | u32 |
| 5 | options | count records below |
| 6 | quest count | u32 |
| 7 | quests | count records below |

Option record: `id:u32`, `icon:u8`, `coded:u8`, `money:u32`,
`message:CString`, `accept_text:CString`. Quest record:
`quest_id:u32`, `icon:u32`, `level:u32`, `flags:u32`, `repeatable:u8`,
`title:CString`. Preserve both flag octets raw: the native client tests bit 0 of
`coded` and treats nonzero `repeatable` as true, without rejecting other bits
or values. AzerothCore emits canonical 0/1 values; that sender behavior does not
prove receiver-side validation. IDs, money, flags, and levels remain raw.
Option minimum is 12 bytes including two NULs; quest minimum is 18 bytes
including one NUL. Empty lists yield a 24-byte body. The native client clamps
the declared option count to 32 at `0x0058B1FD..0x0058B20A`, processes exactly
`min(declared_count, 32)` option records, then reads quest count at
`0x0058B306`. Decode follows that cursor even when declared count exceeds 32;
an oversized declaration with 32 records and a valid quest count is accepted
and represented as 32 options. Re-encoding derives canonical count from
content. Encoding and encoded-length calculation reject more than 32 supplied
options because a 33rd record would be parsed by the client as quest count.
The native client stores quests in `m_quests[32]` and does not clamp quest count
before writing each record at `0x0058B320..0x0058B37B`; therefore decode, encode,
and encoded-length calculation reject counts above 32. Both counts are checked
against native limits before feasibility checks, allocation, or iteration.
Option strings are bounded to 2047 content bytes and quest titles to 511, matching
native `GetString` capacities; see the cross-message limits table above.
The generated wow_messages codec rejects non-0/1 flag octets and narrows quest
level; native behavior and regression fixtures are documented in
[ORACLE-041-GOSSIP-RECORD-RAW-VALUES](../KNOWN-ORACLE-BUGS.md#oracle-041-gossip-record-raw-values-generated-quest-level-narrows-and-flags-reject-native-octets).

### `SMSG_GOSSIP_COMPLETE` (`0x017E`, S→C)

Exactly zero body bytes.

### `SMSG_NPC_TEXT_UPDATE` (`0x0180`, S→C)

`text_id:u32`, followed by exactly eight records. Each record is
`probability:f32 bits`, `text_0:CString`, `text_1:CString`, `language:u32`, then
three ordered `(delay:u32, emote:u32)` pairs. Numeric words and float bits are
preserved without enum or finite-value filtering. Minimum body is 276 bytes.
Both text alternatives are limited to 2999 content bytes, matching native
`NPCText__Unpack`'s 3000-byte `GetString` destination.

Native instructions and AzerothCore establish `language:u32`; generated
wow_messages Wrath code reads `u8` and is corrected here. See
[ORACLE-041](../KNOWN-ORACLE-BUGS.md#oracle-041-npc-text-language-width-native-field-is-u32-generated-field-is-u8).

### `SMSG_GOSSIP_POI` (`0x0224`, S→C)

`flags:u32`, `x:f32 bits`, `y:f32 bits`, `icon:u32`, `data:u32`,
`location_name:CString`. Minimum body is 21 bytes. The name is limited to 63
content bytes, matching native `GetString`'s 64-byte destination. Preserve raw
flag bits, float payloads, and IDs; no other location/name policy is applied.

## Public API and errors

Canonical family: `src/world/messages/gossip/`. Public facade exports
`CmsgGossipHello`, `CmsgGossipSelectOption`, `GossipMenuEntry`,
`GossipQuestEntry`, `SmsgGossipMessage`, `SmsgGossipComplete`,
`NpcTextEmote`, `NpcTextRecord`, `SmsgNpcTextUpdate`, `SmsgGossipPoi`, and
`GossipError`. No type or codec exists for either catalog-only row.

Each admitted codec provides body decode, encode, and exact encoded-length
operations. Counted collections derive counts from content. Checked size
arithmetic, conversions, reserve failures, native collection and string limits,
infeasible counts, malformed strings, truncation, and trailing bytes remain
typed through `GossipError`.
Native gossip flag octets are preserved, not normalized or rejected. Count
feasibility is established before vector reserve or iteration. Encoding validates sizes/counts and reserves output before
writing; no partial output buffer escapes on returned error. No codec mutates
shared state.

## Source evidence and fixture acceptance

Pinned revisions and per-message native/source comparison, literal-hit
adjudication, disposition rationale, and native-trace limits are in the
[final evidence dossier](../../docs/evidence/spec-041-gossip-review.md).
It reuses build-12340 artifact cache; native SHA-256 is recorded there. Earlier
SPEC-070/SPEC-071 delivery records remain historical; final owner dispositions
in this file and dossier control.

Eleven independent synthetic byte fixtures cover every implemented layout,
including absent, nonempty and present-empty selection tails; mixed/empty gossip
menus; 32 options and an oversized declared count clamped to 32 processed
records; eight NPC-text records with a u32 language regression and a distinct,
nontrivial eighth record; and asymmetric POI coordinates. Public tests also
construct quest counts 32/33 and exact-maximum/maximum-plus-one strings for both
option strings, quest titles, both NPC-text alternatives, and POI names, checking
decode, encode, and encoded length. IDs and paths are
indexed in [`tests/fixtures/spec_041/README.md`](../../tests/fixtures/spec_041/README.md).
`tests/spec_041.rs` checks public decode, independently built encode, exact
length, strict prefixes, trailing bytes, raw flag octets, count feasibility,
raw values, and arbitrary-input properties. The remaining reviewed catalog-only
row has no payload fixture; `0x01B6` has an independent valid empty-body fixture
and strict complete-body decoding. Fixtures are synthetic, not captures. Arbitrary-input tests do not establish
fuzz assurance; fuzz infrastructure remains unavailable.

## Local verification record

Local quality-gate results are recorded in [bootstrap](../../docs/bootstrap.md).
Hosted CI, client execution, captures, and fuzz assurance are not claimed.
