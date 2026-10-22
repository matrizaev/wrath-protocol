# SPEC-041 gossip/NPC-dialog fixtures

Independent synthetic body literals for seven implemented build-12340
directional codecs. No frame headers or packet captures. Current source and
native review is in the [evidence dossier](../../../docs/evidence/spec-041-gossip-review.md);
owner contract is [`SPEC-041`](../../../specs/implemented/SPEC-041-gossip-and-npc-dialog.md).
Pinned sources: wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Public tests are in
[`tests/spec_041.rs`](../../spec_041.rs).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S041-017B-CS-GOSSIP-HELLO-FULL-GUID` | `gossip-hello-guid.hex` | 8 | `CMSG_GOSSIP_HELLO`, C→S, `0x017B` | Full GUID `0x0102030405060708`. |
| `S041-017C-CS-GOSSIP-SELECT-OPTION-NO-CODE` | `gossip-select-option-empty.hex` | 16 | `CMSG_GOSSIP_SELECT_OPTION`, C→S, `0x017C` | Fixed GUID/menu/option fields; no code tail. |
| `S041-017C-CS-GOSSIP-SELECT-OPTION-CODE` | `gossip-select-option-code.hex` | 20 | `CMSG_GOSSIP_SELECT_OPTION`, C→S, `0x017C` | Fixed fields plus nonempty CString `pin`. |
| `S041-017C-CS-GOSSIP-SELECT-OPTION-EMPTY-CODE` | `gossip-select-option-empty-code.hex` | 17 | `CMSG_GOSSIP_SELECT_OPTION`, C→S, `0x017C` | Present empty CString differs from absent tail. |
| `S041-017D-SC-SMSG_GOSSIP_MESSAGE-MIXED-OPTIONS-QUESTS` | `gossip-message-mixed.hex` | 75 | `SMSG_GOSSIP_MESSAGE`, S→C, `0x017D` | Two unlike options, one quest, raw coded/repeatable octets, full-width quest level, and empty CString. |
| `S041-017D-SC-SMSG_GOSSIP_MESSAGE-EMPTY` | `gossip-message-empty.hex` | 24 | `SMSG_GOSSIP_MESSAGE`, S→C, `0x017D` | Empty option and quest lists. |
| `S041-017D-SC-SMSG_GOSSIP_MESSAGE-OPTIONS-32` | `gossip-message-options-32.hex` | 408 | `SMSG_GOSSIP_MESSAGE`, S→C, `0x017D` | Native maximum 32 options; empty quest list; accepted at exact limit. |
| `S041-017D-SC-SMSG_GOSSIP_MESSAGE-OPTIONS-33-DECLARED-CLAMPED` | `gossip-message-options-33.hex` | 408 | `SMSG_GOSSIP_MESSAGE`, S→C, `0x017D` | Declared count 33, 32 option records, and valid quest count at native cursor; decode returns 32 records and re-encode canonicalizes count. |
| `S041-017E-SC-GOSSIP-COMPLETE-EMPTY` | `gossip-complete-empty.hex` | 0 | `SMSG_GOSSIP_COMPLETE`, S→C, `0x017E` | Exactly empty body. |
| `S041-0180-SC-SMSG_NPC_TEXT_UPDATE-EIGHT-RECORDS` | `npc-text-update-eight.hex` | 288 | `SMSG_NPC_TEXT_UPDATE`, S→C, `0x0180` | Eight records; u32 language `0x11223344` catches generated u8-width defect; record eight has probability bits `0xC2480000`, strings `Last`/`Record`, language `0xA1B2C3D4`, and three distinct emote pairs. |
| `S041-0224-SC-SMSG_GOSSIP_POI-ASYMMETRIC-COORDINATES` | `gossip-poi-asymmetric.hex` | 24 | `SMSG_GOSSIP_POI`, S→C, `0x0224` | Unknown flag bits, unequal coordinate words, icon/data, and CString. |
| `S041-01B6-SC-PLAYER-BIND-ERROR-EMPTY` | `player-bind-error-empty.hex` | 0 | `SMSG_PLAYERBINDERROR`, S→C, `0x01B6` | Native/wowdecomp fixed-error action reads no body fields; valid empty body; native EOF untraced. |

Public tests compare literal reads, independently constructed writes and exact
lengths; exercise strict prefixes, trailing bytes, count feasibility, native
32-option processing, decode clamping of declared option count 33 and `u32::MAX`
to 32 records, encode rejection above 32 supplied options, quest count 32/33
boundaries, and exact-maximum/maximum-plus-one cases for each native CString
field on decode, encode, and encoded length. Tests preserve raw flag and numeric
values and check arbitrary-input decode/re-encode invariants.
The empty-body notification is source-backed by the native receiver, AzerothCore
writer and wow_messages declaration; native exact-EOF behavior remains
unproven. NPC-text native/AzerothCore evidence establishes u32 language despite
wow_messages u8. `0x0181` remains reviewed catalog-only/nonblocking with no body fixture.
`0x01B6` has a valid empty body under the active-handler rule and is covered by
the independent fixture above; native EOF behavior remains untraced.
Fixtures are not captures. Arbitrary-input properties are not fuzz assurance.
