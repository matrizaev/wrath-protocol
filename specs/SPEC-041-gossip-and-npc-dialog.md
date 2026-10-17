# SPEC-041: Gossip and NPC dialog

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-040](SPEC-040-quests.md). Numeric implementation order still applies.

## Goal

Cover gossip menus, selection/code input, NPC text, points of interest and dialog completion/error forms.

## Scope

Own the following 8 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x017B` | `CMSG_GOSSIP_HELLO` | C→S | gt-layout |
| `0x017C` | `CMSG_GOSSIP_SELECT_OPTION` | C→S | gt-layout |
| `0x017D` | `SMSG_GOSSIP_MESSAGE` | S→C | gt-layout |
| `0x017E` | `SMSG_GOSSIP_COMPLETE` | S→C | gt-layout |
| `0x0180` | `SMSG_NPC_TEXT_UPDATE` | S→C | gt-layout |
| `0x0181` | `SMSG_NPC_WONT_TALK` | S→C | catalog-only |
| `0x01B6` | `SMSG_PLAYERBINDERROR` | S→C | catalog-only |
| `0x0224` | `SMSG_GOSSIP_POI` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Gossip menu/item/quest counts and option records have exact icon/coded/money/string fields; selection includes menu/option IDs and code input only under its evidenced payload contract.
- NPC text preserves the exact repeated probability/text/language/emote record count/order. POI flags/coordinates/icon/data/name and complete notifications are distinct shapes.
- No menu availability, payment, password validation, NPC location, dialog scripting or application policy. Catalog-only NPC error/bind forms require native layout evidence.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze multi-option menus with both coded and uncoded options plus quest entries; independently check each count and string terminator.
- Test all NPC-text repeated slots and different floating probability bits; POI fixture uses unequal signed coordinates.
- Empty dialog completion needs an exact opcode/frame fixture, while unexplained NPC result packets must not be guessed empty.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/NPCHandler.cpp`
- `src/server/game/Server/Packets/NPCPackets.cpp`

Blocking rows (2):

- `0x0181` `SMSG_NPC_WONT_TALK` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01B6` `SMSG_PLAYERBINDERROR` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_GOSSIP_HELLO` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gossip/cmsg_gossip_hello.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

Native `CGPlayer_C__TalkToGossip` sends full u64 GUID; AzerothCore
`HandleGossipHelloOpcode`, `NPCHandler.cpp:139–142`, reads one `ObjectGuid`.
Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_GOSSIP_SELECT_OPTION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gossip/cmsg_gossip_select_option.wowm:12–22`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
menu_id: u32
gossip_list_id: u32
optional tail unknown (review presence selector):
    code: CString<NUL>
```

### `SMSG_GOSSIP_MESSAGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gossip/smsg_gossip_message.wowm:42–57`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gossip_message.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
menu_id: u32
title_text_id: u32
amount_of_gossip_items: u32; count/length for gossips; reference range 0..15 (review)
gossips: GossipItem[amount_of_gossip_items]
amount_of_quests: u32; count/length for quests; reference range 0..20 (review)
quests: QuestItem[amount_of_quests]
```

### `SMSG_GOSSIP_COMPLETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gossip/smsg_gossip_complete.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

Native `CGGossipInfo__OnGossipComplete` performs no packet body reads;
AzerothCore `GossipMenu::SendCloseGossip`, `GossipDef.cpp:243–244`, sends an
empty body. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_NPC_TEXT_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gossip/smsg_npc_text_update.wowm:10–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_npc_text_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
text_id: u32
texts: NpcTextUpdate[8]
```

### `SMSG_GOSSIP_POI` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gossip/smsg_gossip_poi.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
flags: u32
position: Vector2d
icon: u32
data: u32
location_name: CString<NUL>
```
