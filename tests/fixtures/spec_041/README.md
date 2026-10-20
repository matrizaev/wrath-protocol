# SPEC-041 selected gossip fixtures

Synthetic independent body literals for existing SPEC-070 codecs and five
SPEC-071 provisional codecs. Target is unmodified WoW 3.3.5a build 12340; no
frame headers or captures. Existing hello/complete native review is in
[`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md);
new-row review is in
[`docs/evidence/spec-071-gossip-review.md`](../../../docs/evidence/spec-071-gossip-review.md).
Pinned sources: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` and
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Public tests are in
[`tests/spec_041.rs`](../../spec_041.rs).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S041-017B-CS-GOSSIP-HELLO-FULL-GUID` | `gossip-hello-guid.hex` | 8 | `CMSG_GOSSIP_HELLO`, C→S, `0x017B` | Full GUID `0x0102030405060708`; native sender, AzerothCore reader, wowm declaration and fixed-width codec agree. |
| `S041-017E-SC-GOSSIP-COMPLETE-EMPTY` | `gossip-complete-empty.hex` | 0 | `SMSG_GOSSIP_COMPLETE`, S→C, `0x017E` | Empty body; native receiver reads no payload, AzerothCore sends size zero, wowm declaration and fixed-size codec agree. |
| `S041-017C-CS-GOSSIP-SELECT-OPTION-NO-CODE` | `gossip-select-option-empty.hex` | 16 | `CMSG_GOSSIP_SELECT_OPTION`, C→S, `0x017C` | Full GUID, menu/option IDs, absent code tail. |
| `S041-017C-CS-GOSSIP-SELECT-OPTION-CODE` | `gossip-select-option-code.hex` | 20 | `CMSG_GOSSIP_SELECT_OPTION`, C→S, `0x017C` | Same fixed fields plus CString `pin`. |
| `S041-017D-SC-SMSG_GOSSIP_MESSAGE-MIXED-OPTIONS-QUESTS` | `gossip-message-mixed.hex` | 75 | `SMSG_GOSSIP_MESSAGE`, S→C, `0x017D` | Two unlike options and one quest; raw flags and booleans. |
| `S041-017D-SC-SMSG_GOSSIP_MESSAGE-EMPTY` | `gossip-message-empty.hex` | 24 | `SMSG_GOSSIP_MESSAGE`, S→C, `0x017D` | Empty option/quest lists. |
| `S041-0180-SC-SMSG_NPC_TEXT_UPDATE-EIGHT-RECORDS` | `npc-text-update-eight.hex` | 278 | `SMSG_NPC_TEXT_UPDATE`, S→C, `0x0180` | Eight fixed records; first language u32 `0x11223344` catches generated u8-width bug; unequal text/emote values. |
| `S041-01B6-SC-PLAYERBINDERROR-EMPTY` | `player-bind-error-empty.hex` | 0 | `SMSG_PLAYERBINDERROR`, S→C, `0x01B6` | Empty synthetic body; native `OnPlayerEvent` branch selects localized text without body reads. |
| `S041-0224-SC-SMSG_GOSSIP_POI-ASYMMETRIC-COORDINATES` | `gossip-poi-asymmetric.hex` | 24 | `SMSG_GOSSIP_POI`, S→C, `0x0224` | Unknown flag bits, asymmetric x/y floats, icon/data and CString. |

Public tests check exact decode/independently constructed encode/length,
representative truncation points, forbidden trailing bytes, count feasibility,
boolean validation and arbitrary-input decode/re-encode invariants. The
NPC-text and player-bind-error literals are synthetic; native body parsing
establishes raw u32 language and no bind-error body reads. Fixtures are not
captures. Arbitrary-input properties are not fuzz assurance.
`SMSG_NPC_WONT_TALK` remains in audit coverage with a reviewed catalog-only,
nonblocking disposition; no body codec or empty-body claim is made. Full
SPEC-041 canonical-owner completion remains separate.
