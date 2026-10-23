# SPEC-049: Pets, stables and pet talents

Status: unimplemented as canonical full feature; `CMSG_PET_ABANDON`, `CMSG_PET_ACTION`, `CMSG_PET_SET_ACTION`, `SMSG_PET_NAME_QUERY_RESPONSE`, `CMSG_PET_CANCEL_AURA`, `CMSG_PET_SPELL_AUTOCAST`, `CMSG_PET_STOP_ATTACK`, `SMSG_PET_BROKEN`, `SMSG_PET_MODE`, `SMSG_PET_ACTION_FEEDBACK`, `SMSG_PET_GUIDS`, `SMSG_PET_NAME_INVALID`, `SMSG_PET_RENAMEABLE`, `CMSG_REQUEST_PET_INFO`, `SMSG_PET_ACTION_SOUND`, `SMSG_PET_DISMISS_SOUND`, `SMSG_PET_LEARNED_SPELL`, and `SMSG_PET_UNLEARNED_SPELL` are delivered provisionally under SPEC-071.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-048](implemented/SPEC-048-petitions-and-tabards.md). Numeric implementation order still applies.

## Goal

Cover pet actions/commands/names/spell bars/casts/talents/cooldowns and stable-service payloads.

## Scope

Own the following 37 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x001C` | `CMSG_PETGODMODE` | C→S | Reviewed catalog-only; no build-12340 sender/body codec; ACore Handle_NULL; wowm absent |
| `0x001D` | `SMSG_PETGODMODE` | S→C | Native receiver reads one raw u8 and branches on zero; ACore catalog only and wowm absent; provisional codec/fixture delivered under SPEC-071 |
| `0x0052` | `CMSG_PET_NAME_QUERY` | C→S | SPEC-071 provisional 12-byte pet-number/full-GUID codec; native/AC/wowm compared |
| `0x0053` | `SMSG_PET_NAME_QUERY_RESPONSE` | S→C | SPEC-071 provisional raw pet number/name/timestamp/conditional-name codec; native registered reader traced through handled return; ACore/wowm compared |
| `0x0173` | `SMSG_PET_TAME_FAILURE` | S→C | gt-layout |
| `0x0174` | `CMSG_PET_SET_ACTION` | C→S | SPEC-071 provisional 16/24-byte GUID plus one/two pair codec; native/AC/wowm agree |
| `0x0175` | `CMSG_PET_ACTION` | C→S | SPEC-071 provisional 20-byte full-GUID/raw-u32 codec; native/AC/wowm agree |
| `0x0176` | `CMSG_PET_ABANDON` | C→S | gt-layout |
| `0x0177` | `CMSG_PET_RENAME` | C→S | SPEC-071 provisional full-GUID/name/selector/five conditional strings; wowm omits native tail |
| `0x0178` | `SMSG_PET_NAME_INVALID` | S→C | SPEC-071 provisional raw reason/CStrings with nonzero conditional selector; native/AC/wowm compared |
| `0x0179` | `SMSG_PET_SPELLS` | S→C | SPEC-071 provisional codec delivered; native/wowm/AC layout reviewed; independent fixtures cover removal, active arrays, and infeasible counts |
| `0x017A` | `SMSG_PET_MODE` | S→C | SPEC-071 provisional 12-byte raw GUID/state codec; no ACore sender |
| `0x026B` | `CMSG_PET_CANCEL_AURA` | C→S | gt-layout |
| `0x026F` | `MSG_LIST_STABLED_PETS` | C↔S | gt-layout; MSG review |
| `0x0270` | `CMSG_STABLE_PET` | C→S | gt-layout |
| `0x0271` | `CMSG_UNSTABLE_PET` | C→S | gt-layout |
| `0x0272` | `CMSG_BUY_STABLE_SLOT` | C→S | gt-layout |
| `0x0273` | `SMSG_STABLE_RESULT` | S→C | gt-layout |
| `0x0274` | `CMSG_STABLE_REVIVE_PET` | C→S | Reviewed no-native-sender/body, nonblocking disposition; ACore handler stub is not an empty-body contract; wowm absent |
| `0x0275` | `CMSG_STABLE_SWAP_PET` | C→S | gt-layout |
| `0x0279` | `CMSG_REQUEST_PET_INFO` | C→S | gt-layout |
| `0x02AF` | `SMSG_PET_BROKEN` | S→C | Valid empty body; native/wowdecomp handlers display pet-broken error without body reads; wowm empty; EOF untraced |
| `0x02C6` | `SMSG_PET_ACTION_FEEDBACK` | S→C | User-approved SPEC-071 correction: raw feedback u8 plus raw spell-ID u32 iff value is 2 or 3; native and wowdecomp agree. ACore's located value-1 sender and wowm's one-u8 declaration do not cover conditional branches; see ORACLE-049-PET-ACTION-FEEDBACK-TAIL |
| `0x02EA` | `CMSG_PET_STOP_ATTACK` | C→S | gt-layout |
| `0x02F0` | `CMSG_PET_UNLEARN` | C→S | gt-layout |
| `0x02F1` | `SMSG_PET_UNLEARN_CONFIRM` | S→C | gt-layout |
| `0x02F3` | `CMSG_PET_SPELL_AUTOCAST` | C→S | gt-layout |
| `0x0324` | `SMSG_PET_ACTION_SOUND` | S→C | gt-layout |
| `0x0325` | `SMSG_PET_DISMISS_SOUND` | S→C | gt-layout |
| `0x0475` | `SMSG_PET_RENAMEABLE` | S→C | Valid empty body; native/wowdecomp handlers signal event without body reads; no ACore sender or wowm declaration; EOF untraced |
| `0x047A` | `CMSG_PET_LEARN_TALENT` | C→S | gt-layout |
| `0x047B` | `CMSG_PET_UNLEARN_TALENTS` | C→S | Reviewed catalog-only; no build-12340 sender/body codec; ACore Handle_NULL; wowm absent |
| `0x048D` | `CMSG_DISMISS_CRITTER` | C→S | gt-layout |
| `0x0492` | `SMSG_PET_UPDATE_COMBO_POINTS` | S→C | gt-layout |
| `0x0499` | `SMSG_PET_LEARNED_SPELL` | S→C | gt-layout |
| `0x049A` | `SMSG_PET_UNLEARNED_SPELL` | S→C | gt-layout |
| `0x04AA` | `SMSG_PET_GUIDS` | S→C | SPEC-071 provisional checked u32-count GUID array; no ACore sender |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Pet action words contain command/action-state bit fields; preserve raw bits and distinguish them from mutually exclusive command enums. Pet GUID/name/declined-name records retain their exact count/order.
- Pet spell/action bars, cooldown lists and talent groups have their own masks, fixed record counts and result branches, even when sharing spell/target structures with player packets. `SMSG_TALENTS_INFO` (`0x04C0`, including its pet selector branch) and `CMSG_LEARN_PREVIEW_TALENTS_PET` (`0x04C2`) are owned by SPEC-033, not this spec; SPEC-049 owns its separately listed pet-talent opcodes, including `0x047A` and `0x047B`.
- Stable lists/results and abandon/rename/unlearn forms preserve NPC/pet IDs, slots, levels and names. No ownership, tameability, pet AI, action authorization or stable-slot policy.
- Catalog-only revive/renameable/unlearn variants remain evidence obligations, not assumed counterparts of player spell messages.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze complete pet action bars and several cooldown/talent records, combined action bits, cast target branches and all stable-result shapes.
- Test pet name/declined forms with high GUID bytes and distinct pet numbers; independently check fixed action-bar slots.
- Reject malformed counts/tails while retaining wire values that gameplay might reject, such as unknown pet spell IDs.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/PetHandler.cpp`
- `src/server/game/Server/Packets/PetPackets.cpp`

SPEC-071 owner-backlog rows (4; canonical promotion remains separate):

- `0x001C` `CMSG_PETGODMODE` — reviewed catalog-only/nonblocking for build 12340; no sender/body codec; do not infer empty body.
- `0x001D` `SMSG_PETGODMODE` — native one-u8 body established through the called u8 helper; provisional codec and independent fixtures delivered under SPEC-071.
- `0x0274` `CMSG_STABLE_REVIVE_PET` — reviewed no-native-sender/body, nonblocking for build 12340; ACore handler stub is not an empty-body contract.
- `0x047B` `CMSG_PET_UNLEARN_TALENTS` — reviewed catalog-only/nonblocking for build 12340; no sender/body codec.

See [SPEC-071 catalog/reference triage](../docs/evidence/spec-071-catalog-reference-triage.md)
for exact native locators and source gaps. Before implementation, inspect
matching source declarations, Rust codecs/manual helpers and tests plus
AzerothCore readers/writers; freeze reviewed field tables and independent
expected bytes. Resolve remaining ambiguity. Do not declare coverage from round
trips or opaque forwarding.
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

### `CMSG_PET_NAME_QUERY` (C→S)

Provisional codec `CmsgPetNameQuery` in
`src/world/messages/pet/name_query.rs` is exactly 12 bytes: u32 pet number and
full u64 GUID. Native cache initialization sets opcode `0x52` and enables GUID
writing; native sender, AzerothCore reader, and wowm/generated codec agree.
See [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0052-PET-NAME-QUERY-FULL-GUID/ZERO/MAX`; test
`pet_name_query_matches_exact_twelve_byte_native_and_oracle_layout`.

### `SMSG_PET_NAME_QUERY_RESPONSE` (S→C)

Provisional codec: `SmsgPetNameQueryResponse` in
`src/world/messages/pet/name_query_response.rs`. Native receiver, AzerothCore
writer, and wowm agree on u32 pet number, CString, timestamp, marker, and five
conditional strings. Preserve raw name bytes and unknown nonzero marker values.
See [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0053-PET-NAME-QUERY-RESPONSE-EMPTY/MAX/RAW-INCLUDED`; test
`pet_name_query_response_preserves_raw_fields_and_conditional_names`.

```text
pet_number: u32
name: CString<NUL>
timestamp: u32
selector: raw u8
if selector != 0:
    declined_names: CString<NUL>[5]
```

### `SMSG_PET_TAME_FAILURE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_tame_failure.wowm:48–52`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_tame_failure.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reason: PetTameFailureReason<u8; numeric catalog>
```

### `CMSG_PET_SET_ACTION` (C→S)

Provisional codec: `CmsgPetSetAction` in
`src/world/messages/pet/set_action.rs`. Native sender, AzerothCore reader, and
wowm establish one required u32 position/data pair plus an optional second,
with exact 16- or 24-byte body sizes. Preserve ordered raw words; no slot/action
policy. See [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0174-PET-SET-ACTION-SINGLE-ZERO/SINGLE-RAW/DOUBLE-RAW/DOUBLE-MAX`;
test `pet_set_action_preserves_single_and_optional_pair_layouts`.

```text
guid: Guid<u64>
first: (position: u32, data: u32)
second: optional (position: u32, data: u32)
```

### `CMSG_PET_ACTION` (C→S)

Provisional codec: `CmsgPetAction` in
`src/world/messages/pet/action_request.rs`. Native sender, AzerothCore reader, and
wowm agree on full pet GUID + raw u32 action data + full target GUID, 20 bytes.
Packed action interpretation remains caller policy. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0175-PET-ACTION-ZERO/PACKED-TARGET/MAX`; test
`pet_action_matches_native_guid_data_target_layout`.

```text
pet: Guid<u64>
data: raw u32
target: Guid<u64>
```

### `CMSG_PET_ABANDON` (C→S)

Provisional codec: `CmsgPetAbandon` in
`src/world/messages/pet/abandon.rs`. Native `CGPetInfo__PetAbandon` writes full
u64 GUID before send; AzerothCore typed reader and wowm/generated codec agree.
The later `MSG_LIST_STABLED_PETS` in native function is a separate packet. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0176-PET-ABANDON-ZERO/GUID/MAX`; test
`pet_abandon_matches_native_full_guid_literal`.

```text
pet: Guid<u64>
```

### `CMSG_PET_RENAME` (C→S)

Provisional codec `CmsgPetRename` in `src/world/messages/pet/rename.rs` follows
native client sender and AzerothCore reader: full u64 GUID, CString, raw u8
selector, and five CStrings iff nonzero. wowm omits declined-name strings;
see [ORACLE-049-PET-RENAME-DECLINED-TAIL](KNOWN-ORACLE-BUGS.md#oracle-049-pet-rename-declined-tail)
and [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0177-PET-RENAME-SINGLE/MAX-GUID/INCLUDED`; test
`pet_rename_matches_native_conditional_declined_name_layout`.

```text
pet: Guid<u64>
name: CString<NUL>
selector: raw u8
if selector != 0:
    declined_names: CString<NUL>[5]
```

### `SMSG_PET_NAME_INVALID` (S→C)

Provisional codec: `SmsgPetNameInvalid` in
`src/world/messages/pet/name_invalid.rs`. Native dispatch path, AzerothCore
writer, and wowm agree on raw u32 reason, CString name, selector byte, and five
conditional CStrings. Native tests marker as zero/nonzero; retain unknown
nonzero values. Strings remain raw bytes. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0178-PET-NAME-INVALID-NOT-INCLUDED/NO-NAMES-NAME/RAW-INCLUDED`;
test `pet_name_invalid_preserves_raw_reason_strings_and_conditional_tail`.

```text
reason: raw u32
name: CString<NUL>
selector: raw u8
if selector != 0:
    declined_names: CString<NUL>[5]
```

### `SMSG_PET_SPELLS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm:40–58`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_spells.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
optional tail action_bars (review presence selector):
    family: CreatureFamily<u16; numeric catalog>
    duration: u32
    react: PetReactState<u8; numeric catalog>
    command: PetCommandState<u8; numeric catalog>
    unknown: u8
    pet_enabled: PetEnabled<u8; numeric catalog>
    action_bars: u32[10]
    amount_of_spells: u8; count/length for spells
    spells: u32[amount_of_spells]
    amount_of_cooldowns: u8; count/length for cooldowns
    cooldowns: PetSpellCooldown[amount_of_cooldowns]
```

SPEC-071 review selects the 3.3.5 layout against native
`CGPetInfo__OnPetSpells` (`0x005D6B90..0x005D6D8F`) and AzerothCore
`Player.cpp:9748–9818`. Native omits the tail for zero GUID and reads it for
nonzero GUID. Preserve family/state/cooldown words raw; ACore's infinity
cooldown sentinel uses the category-cooldown high bit. Counts are wire u8s and
must be checked against remaining bytes before allocation/iteration; no
application cap. Codec and fixtures remain pending. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

### `SMSG_PET_MODE` (S→C)

Provisional codec: `SmsgPetMode` in `src/world/messages/pet/mode.rs`. Native
handler reads an 8-byte GUID and 4-byte state word; wowm splits state word into
four octets. AzerothCore has no sender. All state octets remain raw to preserve
unlisted values; native EOF/output behavior is unproven. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-017A-PET-MODE-ZERO/RAW/MAX`; test
`pet_mode_preserves_raw_state_octets_and_native_body_length`.

```text
guid: Guid<u64>
react_state: raw u8
command_state: raw u8
unknown1: raw u8
pet_enabled: raw u8
```

### `CMSG_PET_CANCEL_AURA` (C→S)

Provisional codec: `CmsgPetCancelAura` in
`src/world/messages/pet/cancel_aura.rs`. Native `Spell_C_CancelActiveSpell`
sends full GUID plus u32 spell ID; AzerothCore reader and pinned wowm/generated
codec agree. No spell-catalog restriction. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-026B-PET-CANCEL-AURA-ZERO/RAW/MAX`; test
`pet_cancel_aura_matches_native_guid_and_spell_layout`.

```text
guid: Guid<u64>
id: raw u32
```

### `MSG_LIST_STABLED_PETS_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_client.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
```

### `MSG_LIST_STABLED_PETS_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm:13–20`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
amount_of_pets: u8; count/length for pets
stable_slots: u8
pets: StabledPet[amount_of_pets]
```

### `CMSG_STABLE_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_stable_pet.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
stable_master: Guid<u64>
```

### `CMSG_UNSTABLE_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_unstable_pet.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
stable_master: Guid<u64>
pet_number: u32
```

### `CMSG_BUY_STABLE_SLOT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_buy_stable_slot.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
```

### `SMSG_STABLE_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_stable_result.wowm:39–43`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_stable_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: StableResult<u8; numeric catalog>
```

### `CMSG_STABLE_SWAP_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_stable_swap_pet.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
pet_slot: u32
```

### `CMSG_REQUEST_PET_INFO` (C→S)

Provisional codec: `CmsgRequestPetInfo` in
`src/world/messages/pet/request_info.rs`. Native `CGPetInfo__EnterWorld` writes
only opcode before send; AzerothCore typed reader and pinned wowm/generated
codec also have empty body. Native EOF policy remains unproven; details in
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixture `S049-0279-REQUEST-PET-INFO-EMPTY`; public test
`request_pet_info_matches_native_empty_body_literal`.

```text
(empty body)
```

### `SMSG_PET_BROKEN` (S→C)

`SmsgPetBroken` in `src/world/messages/pet/broken.rs` implements a valid empty
body. Native and wowdecomp handlers display the pet-broken error without body
reads; pinned wowm declares an empty body for Wrath and its generated codec
writes zero bytes. AzerothCore has no matching sender, and native EOF behavior
remains untraced. This is ordinary empty-body codec support, not a catalog-only
disposition or evidence exception; see
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixture: `S049-02AF-PET-BROKEN-EMPTY`; public test:
`pet_broken_matches_independent_empty_body_literal`.

```text
(empty body)
```

### `SMSG_PET_RENAMEABLE` (S→C)

`SmsgPetRenameable` in `src/world/messages/pet/renameable.rs` implements a
valid empty body. Native and wowdecomp handlers signal the pet-renameable event
without body reads. AzerothCore has no sender and wowm has no declaration;
native EOF behavior remains untraced. This is ordinary empty-body codec support,
not catalog-only or an evidence exception. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixture `S049-0475-PET-RENAMEABLE-EMPTY`; test
`pet_renameable_matches_native_empty_handler_body`.

```text
(empty body)
```

### `SMSG_PET_ACTION_FEEDBACK` (S→C)

Corrected codec: `SmsgPetActionFeedback` in
`src/world/messages/pet/action_feedback.rs` preserves every raw feedback u8 and
requires a raw u32 spell ID iff feedback is 2 or 3. The public constructor
rejects mismatched selector/tail presence. Native handler and wowdecomp agree;
AzerothCore's located one-byte writer call site sends feedback value 1 only,
while wowm declares only u8. User approved this canonical SPEC-049 correction
under SPEC-071. See [pet evidence review](../docs/evidence/spec-071-pet-review.md)
and [ORACLE-049-PET-ACTION-FEEDBACK-TAIL](KNOWN-ORACLE-BUGS.md#oracle-049-pet-action-feedback-tail-native-conditional-spell-id).

Fixtures `S049-02C6-PET-ACTION-FEEDBACK-ZERO/KNOWN/RAW/SPELL-ZERO/SPELL-MAX`
cover no-tail values 0/4/255 and both native conditional branches, strict
prefixes, trailing bytes, and spell-ID zero/maximum.

```text
feedback: u8
spell_id: u32 // iff feedback is 2 or 3
```

### `CMSG_PET_STOP_ATTACK` (C→S)

Provisional codec: `CmsgPetStopAttack` in
`src/world/messages/pet/stop_attack.rs`. Native `CGPetInfo__PetClearTarget`
writes a full u64 GUID before send; AzerothCore typed reader and wowm/generated
codec agree. See [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-02EA-PET-STOP-ATTACK-ZERO/GUID/MAX`; test
`pet_stop_attack_matches_native_full_guid_literal`.

```text
pet: Guid<u64>
```

### `CMSG_PET_UNLEARN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_unlearn.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
```

### `SMSG_PET_UNLEARN_CONFIRM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_unlearn_confirm.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
talent_reset_cost: u32
```

### `CMSG_PET_SPELL_AUTOCAST` (C→S)

Provisional codec: `CmsgPetSpellAutocast` in
`src/world/messages/pet/autocast.rs`. Native sender writes full GUID, u32 spell,
and normalized bool u8; AzerothCore typed reader and wowm/generated codec agree.
Boolean bytes outside 0/1 return typed `PetError::InvalidBoolean`; generated
codec's panic is not copied. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-02F3-PET-SPELL-AUTOCAST-FALSE/TRUE/MAX` plus invalid bool; test
`pet_spell_autocast_preserves_layout_and_checks_boolean_octet`.

```text
guid: Guid<u64>
id: raw u32
autocast_enabled: Bool<u8> (0 or 1)
```

### `SMSG_PET_ACTION_SOUND` (S→C)

Provisional codec: `SmsgPetActionSound` in
`src/world/messages/pet/action_sound.rs`. Native receiver reads 8-byte GUID and
u32 reason; AzerothCore writes full u64 GUID plus signed 32-bit action; wowm
names a two-value u32 enum. Preserve raw reason because native branches on a
broader set and unknown values are not wire-invalid. See
[pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0324-PET-ACTION-SOUND-SPECIAL/ATTACK/RAW`; test
`pet_action_sound_matches_independent_full_guid_and_reason_literals`.

```text
guid: Guid<u64>
reason: raw u32
```

### `SMSG_PET_DISMISS_SOUND` (S→C)

Provisional codec: `SmsgPetDismissSound` in
`src/world/messages/pet/dismiss_sound.rs`. Native candidate handler reads u32
plus three binary32 words; AzerothCore sender writes 4 + 12 bytes; wowm/generated
codec agree. Position uses shared lossless `Vector3`; no gameplay bounds.
Evidence limits in [pet review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0325-PET-DISMISS-SOUND-ZERO/FLOAT-BITS/MAXIMUM`; test
`pet_dismiss_sound_preserves_exact_position_float_words`.

```text
sound_id: raw u32
position: Vector3 of raw IEEE-754 binary32 words
```

### `CMSG_PET_LEARN_TALENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_pet_learn_talent.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_pet_learn_talent.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
talent: u32
rank: u32
```

### `CMSG_DISMISS_CRITTER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_dismiss_critter.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_dismiss_critter.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
critter: Guid<u64>
```

### `SMSG_PET_UPDATE_COMBO_POINTS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_update_combo_points.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_update_combo_points.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
target: PackedGuid
combo_points: u8
```

### `SMSG_PET_LEARNED_SPELL` (S→C)

Provisional codec: `SmsgPetLearnedSpell` in
`src/world/messages/pet/spell_changes.rs`. Native shared handler reads one u32;
AzerothCore writer and pinned Wrath codec agree on one raw spell word. No
spell-catalog validation. See [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-0499-PET-LEARNED-SPELL-ZERO/RAW/MAX`; test
`pet_learned_spell_preserves_raw_u32_body`.

```text
spell: raw u32
```

### `SMSG_PET_UNLEARNED_SPELL` (S→C)

Provisional codec: `SmsgPetUnlearnedSpell` in
`src/world/messages/pet/spell_changes.rs`. Native shared handler reads one u32;
AzerothCore writer and pinned Wrath codec agree on one raw spell word. No
spell-catalog validation. See [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-049A-PET-UNLEARNED-SPELL-ZERO/RAW/MAX`; test
`pet_unlearned_spell_preserves_raw_u32_body`.

```text
spell: raw u32
```

### `SMSG_PET_GUIDS` (S→C)

Provisional codec: `SmsgPetGuids` in `src/world/messages/pet/guids.rs`. Native
handler reads u32 count and full u64 GUIDs; wowm agrees on 3.3.5 layout; ACore
has no sender. Decoder checks count feasibility before allocation, exposes no
arbitrary count cap, maps allocation failure to typed error, and rejects
trailing bytes. See [pet evidence review](../docs/evidence/spec-071-pet-review.md).

Fixtures `S049-04AA-PET-GUIDS-ZERO/ONE/MULTIPLE/COUNT-MAX-NO-ELEMENTS`; test
`pet_guids_validate_count_and_match_independent_fixtures`.

```text
count: u32
guids: Guid<u64>[count]
```
