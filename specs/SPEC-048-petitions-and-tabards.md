# SPEC-048: Petitions, charters and tabards

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-047](implemented/SPEC-047-guild-banks.md). Numeric implementation order still applies.

## Goal

Cover petition buy/show/query/sign/offer/turn-in/rename/decline and tabard activation/emblem results.

## Scope

Own the following 16 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01BB` | `CMSG_PETITION_SHOWLIST` | C→S | gt-layout |
| `0x01BC` | `SMSG_PETITION_SHOWLIST` | S→C | gt-layout |
| `0x01BD` | `CMSG_PETITION_BUY` | C→S | gt-layout |
| `0x01BE` | `CMSG_PETITION_SHOW_SIGNATURES` | C→S | gt-layout |
| `0x01BF` | `SMSG_PETITION_SHOW_SIGNATURES` | S→C | gt-layout |
| `0x01C0` | `CMSG_PETITION_SIGN` | C→S | gt-layout |
| `0x01C1` | `SMSG_PETITION_SIGN_RESULTS` | S→C | gt-layout |
| `0x01C2` | `MSG_PETITION_DECLINE` | C↔S | gt-layout; MSG review |
| `0x01C3` | `CMSG_OFFER_PETITION` | C→S | gt-layout |
| `0x01C4` | `CMSG_TURN_IN_PETITION` | C→S | gt-layout |
| `0x01C5` | `SMSG_TURN_IN_PETITION_RESULTS` | S→C | gt-layout |
| `0x01C6` | `CMSG_PETITION_QUERY` | C→S | gt-layout |
| `0x01C7` | `SMSG_PETITION_QUERY_RESPONSE` | S→C | gt-layout |
| `0x01F2` | `MSG_TABARDVENDOR_ACTIVATE` | C↔S | gt-layout; MSG review |
| `0x02C1` | `MSG_PETITION_RENAME` | C↔S | gt-layout; MSG review |
| `0x038F` | `SMSG_OFFER_PETITION_ERROR` | S→C | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Petition query/list/signature structures retain charter/item/owner/player GUIDs, charter type, signature count and names; buy payloads include all reserved/display fields required by Wrath.
- MSG decline/rename/tabard forms require direction-specific layouts and result-selected metadata. Tabard emblem fields and results are distinct from guild rank data.
- No guild/arena-team creation rule, signature eligibility, name availability, emblem cost or inventory transaction. UMSG_DELETE_GUILD_CHARTER is audited separately in SPEC-067, not treated as a normal petition packet.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze no/multiple-signature fixtures with different owner/signatory GUIDs, each petition result and rename directions.
- Use distinct emblem/color/border words; verify all reserved fields and exact empty decline/activation forms where evidenced.
- Test signature-count mismatch, unknown charter types without premature gameplay rejection and truncated names/GUID lists.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/PetitionsHandler.cpp`
- `src/server/game/Handlers/GuildHandler.cpp`

Blocking rows (1):

- `0x038F` `SMSG_OFFER_PETITION_ERROR` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_PETITION_SHOWLIST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_petition_showlist.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_PETITION_SHOWLIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_petition_showlist.wowm:39–45`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
amount_of_petitions: u8; count/length for petitions
petitions: PetitionShowlist[amount_of_petitions]
```

### `CMSG_PETITION_BUY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_petition_buy.wowm:27–49`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_petition_buy.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
unknown1: u32
unknown2: Guid<u64>
name: CString<NUL>
unknown3: CString<NUL>
unknown4: u32
unknown5: u32
unknown6: u32
unknown7: u32
unknown8: u32
unknown9: u32
unknown10: u32
unknown11: u16
unknown12: u32
unknown13: u32
unknown14: u32
unknown15: CString<NUL>[10]
index: u32
unknown16: u32
```

### `CMSG_PETITION_SHOW_SIGNATURES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_petition_show_signatures.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Guid<u64>
```

### `SMSG_PETITION_SHOW_SIGNATURES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_petition_show_signatures.wowm:8–16`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Guid<u64>
owner: Guid<u64>
petition: u32
amount_of_signatures: u8; count/length for signatures
signatures: PetitionSignature[amount_of_signatures]
```

### `CMSG_PETITION_SIGN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_petition_sign.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
petition: Guid<u64>
unknown1: u8
```

### `SMSG_PETITION_SIGN_RESULTS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_petition_sign_results.wowm:30–36`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
petition: Guid<u64>
owner: Guid<u64>
result: PetitionResult<u32; numeric catalog>
```

### `MSG_PETITION_DECLINE` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_petition_decline.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
petition: Guid<u64>
```

### `CMSG_OFFER_PETITION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_offer_petition.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown0: u32
petition: Guid<u64>
target: Guid<u64>
```

### `CMSG_TURN_IN_PETITION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_turn_in_petition.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
petition: Guid<u64>
```

### `SMSG_TURN_IN_PETITION_RESULTS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_turn_in_petition_results.wowm:7–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: PetitionResult<u32; numeric catalog>
```

### `CMSG_PETITION_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_petition_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guild_id: u32
petition: Guid<u64>
```

### `SMSG_PETITION_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_petition_query_response.wowm:72–97`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_petition_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
petition_id: u32
charter_owner: Guid<u64>
guild_name: CString<NUL>
body_text: CString<NUL>
minimum_signatures: u32
maximum_signatures: u32
unknown1: u32
unknown2: u32
unknown3: u32
unknown4: u32
unknown5: u32
unknown6: u16
unknown7: u32
unknown8: u32
unknown9: u32
unknown10: u8[10]
unknown11: u32
charter_type: CharterType<u32; numeric catalog>
```

### `MSG_TABARDVENDOR_ACTIVATE` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_tabardvendor_activate.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `MSG_PETITION_RENAME` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_petition_rename.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
petition: Guid<u64>
new_name: CString<NUL>
```
