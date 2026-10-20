# SPEC-033: Spellbooks, talents, glyphs and skills

Status: implemented. Native/source evidence complete; all required local quality gates pass. No capture, fuzz, or hosted-CI assurance claimed.

**Completion record:** Native/source review covers all 21 opcode slots and both talent-wipe directions. Codecs cover 15 admitted slots (16 directions); six have bounded catalog-only dispositions. `SMSG_INITIAL_SPELLS` remains SPEC-070 provisional. The dossier has 50 independent synthetic body fixtures in 32 files and 23 focused tests. `make check` and required standalone local gates pass. No capture, fuzz, or hosted-CI assurance claimed.

Prerequisites: [SPEC-032](SPEC-032-combat-spell-and-threat-logs.md). Numeric implementation order still applies.

## Goal

Cover spellbook initialization/changes, talent previews/reset/inspection, glyph and skill/proficiency payloads.

## Scope

Own the following 21 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0127` | `SMSG_SET_PROFICIENCY` | S→C | native + AzerothCore + wowm layout; raw class u8 preserved (ORACLE-033) |
| `0x012A` | `SMSG_INITIAL_SPELLS` | S→C | native body reviewed; two u16-counted record arrays |
| `0x012B` | `SMSG_LEARNED_SPELL` | S→C | native + AzerothCore + wowm |
| `0x012C` | `SMSG_SUPERCEDED_SPELL` | S→C | native + AzerothCore old-then-replacement; wowm order corrected (ORACLE-033) |
| `0x0201` | `CMSG_UNLEARN_SPELL` | C→S | reviewed catalog-only; no body admitted |
| `0x0202` | `CMSG_UNLEARN_SKILL` | C→S | native + AzerothCore + wowm u32; generated narrowing corrected (ORACLE-033) |
| `0x0203` | `SMSG_REMOVED_SPELL` | S→C | native + AzerothCore + wowm |
| `0x0213` | `CMSG_UNLEARN_TALENTS` | C→S | reviewed catalog-only; empty wowm candidate not admitted |
| `0x021F` | `CMSG_SKILL_BUY_STEP` | C→S | native sender: one u32 skill ID |
| `0x0220` | `CMSG_SKILL_BUY_RANK` | C→S | native sender: u32 count, `{u32 skill, u32 rank}` records |
| `0x0251` | `CMSG_LEARN_TALENT` | C→S | native + AzerothCore + wowm widths; raw talent u32 preserved (ORACLE-033) |
| `0x02AA` | `MSG_TALENT_WIPE_CONFIRM` | C↔S | native + AzerothCore + wowm; directions distinct |
| `0x03F4` | `SMSG_INSPECT_TALENT` | S→C | native + AzerothCore; wowm candidate rejected (ORACLE-033) |
| `0x041E` | `SMSG_SEND_UNLEARN_SPELLS` | S→C | native + AzerothCore + wowm |
| `0x0466` | `CMSG_SET_GLYPH_SLOT` | C→S | reviewed catalog-only; no body admitted |
| `0x0467` | `CMSG_SET_GLYPH` | C→S | reviewed catalog-only; no body admitted |
| `0x04C0` | `SMSG_TALENTS_INFO` | S→C | native + AzerothCore + wowm layout; raw zero/nonzero selector (ORACLE-033) |
| `0x04C1` | `CMSG_LEARN_PREVIEW_TALENTS` | C→S | native + AzerothCore + wowm widths; raw talent u32 (ORACLE-033) |
| `0x04C2` | `CMSG_LEARN_PREVIEW_TALENTS_PET` | C→S | native + AzerothCore + wowm widths; raw talent u32 (ORACLE-033) |
| `0x04C3` | `CMSG_SET_ACTIVE_TALENT_GROUP_OBSOLETE` | C→S | reviewed catalog-only; local helper path, no body admitted |
| `0x04FA` | `SMSG_TALENTS_INVOLUNTARILY_RESET` | S→C | reviewed catalog-only; native fallback reads no fields |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Wrath spellbook and talent data preserve group count, active group, counted talent/glyph/spell entries and result flags, including their exact count widths and reserved fields.
- SPEC-033 owns both selector branches of `SMSG_TALENTS_INFO` (`0x04C0`) and both preview request codecs (`0x04C1`/`0x04C2`), including the pet-specific layouts, because these opcode rows are explicit in this scope. SPEC-049 owns separate pet-talent opcodes such as `0x047A`/`0x047B`; it does not duplicate `0x04C0` or `0x04C2`. Reuse any shared record only after exact layout agreement.
- Inspection gear/talent masks, glyph IDs and proficiency masks retain full bits and selected fields. Obsolete active-group or legacy skill-buy layouts need explicit evidence.
- No talent prerequisites, spec activation rules, allowed glyph slots, skill caps or trainer pricing. Do not narrow valid numeric IDs to available application content.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze zero/one/two-group talent fixtures with distinct glyph arrays and active group values; inspect all relevant mask branches.
- Test learned/removed/superseded spell forms independently, preview talent count limits, reset results and fixed Wrath record widths.
- Named regressions cover pet/player inspection differences and preserving unknown proficiency values and bits.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Native/source comparisons and per-row dispositions are recorded below.
No wire-evidence blocker remains; archival, required local gates, and final
link/documentation sync are complete.

### Completed native-source evidence review

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` (tree
`fe5a3d422c8f6c543d3540decbb219337d705358`; retrieved archive verified against
both identifiers); AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`;
native client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
cached `.text` SHA-256
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
Reproducible reports for all 21 opcode values, 32 instruction windows and the
reset-dispatch table are retained under
[`spec-033/`](../../.upstream/native-12340/spec-033/); regenerate with
`python3 .upstream/native-12340/cache-spec-033-evidence.py`. Integer and
packed-GUID helper windows establish field widths below. Findings rely on
reviewed instructions and pinned source functions, not opcode names or reports
alone. Static review does not establish server emission, captures, frame
boundaries, or EOF policy.

#### Complete `.text` literal and dispatch audit

The pinned-text extractor was run in focused and `--all-literals` modes for all
21 values. Every literal hit and function-index/name overlap was classified;
reports retain the full hit lists. No candidate produced a raw handler-map row
with the opcode as an unnormalized operand. The table records all-literal hit
counts, direct `ClientServices::SetMessageHandler` call-site counts, and
function-index `ClientServices::Send` candidate correlations. These counts are
navigation only, not message evidence.

| Opcode | Literal hits | Handler-registration calls | Send-call candidates |
| --- | ---: | ---: | ---: |
| `0x0127` | 15 | 1 | 0 |
| `0x012A` | 7 | 1 | 0 |
| `0x012B` | 5 | 1 | 0 |
| `0x012C` | 68 | 1 | 0 |
| `0x0201` | 15 | 0 | 0 |
| `0x0202` | 28 | 0 | 1 |
| `0x0203` | 11 | 1 | 0 |
| `0x0213` | 2 | 0 | 0 |
| `0x021F` | 4 | 0 | 1 |
| `0x0220` | 63 | 0 | 5 |
| `0x0251` | 4 | 0 | 2 |
| `0x02AA` | 6 | 1 | 1 |
| `0x03F4` | 9 | 1 | 0 |
| `0x041E` | 3 | 1 | 0 |
| `0x0466` | 3 | 0 | 0 |
| `0x0467` | 2 | 0 | 0 |
| `0x04C0` | 7 | 1 | 3 |
| `0x04C1` | 2 | 0 | 1 |
| `0x04C2` | 1 | 0 | 1 |
| `0x04C3` | 1 | 0 | 0 |
| `0x04FA` | 2 | 1 | 0 |

Call-context review confirms sender paths only at `Script_AbandonSkill`
(`0x0202`), `Script_BuySkillTier` (`0x021F`), `Script_AcceptSkillUps`
(`0x0220`), `Script_LearnTalent` (`0x0251`),
`CGPlayer_C__TalkToTalentMaster` (`0x02AA`), and
`Script_LearnPreviewTalents` (`0x04C1`/`0x04C2`). The extra `0x0220` correlations are guild-bank/friend-list sends; the extra
`0x0251` and all `0x04C0` correlations come from other talent senders. Retained
instructions show these calls emit different opcode values.
Receiver registration and body reads are traced separately below. See exact
reports under [`spec-033/opcode-reports/`](../../.upstream/native-12340/spec-033/opcode-reports/).

#### Additional admitted direction evidence

- `0x0127 SMSG_SET_PROFICIENCY` S→C: native `OnProficiency`
  (`0x006CDEB0–0x006CDEF6`) reads u8 and u32. AzerothCore
  `Player::SendProficiency` (`Player.cpp:10270`) writes the same field widths;
  pinned wowm agrees on layout. Its generated codec narrows the raw class byte
  through `ItemClass`; see [ORACLE-033 raw values](../KNOWN-ORACLE-BUGS.md#oracle-033-raw-catalog-values).
- `0x012A SMSG_INITIAL_SPELLS` S→C: native `OnInitialSpells` reads raw u8,
  u16 spell count and six-byte `{u32 spell_id, u16 unknown}` records, then u16
  cooldown count and 16-byte `{u32 spell_id, u16 item_id, u16 category, u32
  cooldown, u32 category_cooldown}` records. Direct helper calls at
  `0x006DF060`, `0x006DF06D`, `0x006DF0E5`, `0x006DF0F7`, and
  `0x006DF109..0x006DF14A` establish widths/order; high bit of
  `category_cooldown` is masked for internal behavior at `0x006DF14F..0x006DF172`,
  so wire codec preserves raw word. Handler window is retained in
  `.upstream/native-12340/spec-070/native-paths/0x006DF050_OnInitialSpells.asm`
  and SPEC-033 `InitialSpellsHandler.asm`. AzerothCore
  `Player::SendInitialSpells` (`Player.cpp:2789–2882`) and pinned 3.3.5 wowm
  (`world/spell/smsg_initial_spells.wowm:54–63`) agree on the body fields.
  AzerothCore declares cooldown count from map size before filtering entries;
  native count-driven parsing controls wire validity. Independent fixtures and
  exact tests are listed in the fixture dossier. Body remains SPEC-070
  provisional pending canonical promotion; no capture or EOF claim.
- `0x012B SMSG_LEARNED_SPELL` S→C: native `OnLearnedSpell`
  (`0x006E7D60–0x006E7DFA`) reads u32 spell and u16. AzerothCore
  `Player::SendLearnPacket` (`Player.cpp:3134–3137`) and pinned Wrath wowm
  agree.
- `0x012C SMSG_SUPERCEDED_SPELL` S→C: native `OnSupercededSpells`
  (`0x006E7E00–0x006E7F4C`) reads two u32 values. At `0x006E7EC0–0x006E7ED4`, it
  compares the first value with existing spell-table entries and replaces a
  matched entry with the second; unmatched entries append the second. This
  establishes superseded ID then replacement ID. AzerothCore `Player::addSpell`
  (`Player.cpp:3161–3179`) sends the active lower-rank `nextSpellInfo->Id` first
  and new higher-rank `spellInfo->Id` second. Pinned wowm and generated Rust
  instead declare/read/write `new` then `old`; corrected locally and tracked by
  [ORACLE-033-SUPERCEDED-SPELL-ORDER](../KNOWN-ORACLE-BUGS.md#oracle-033-superceded-spell-order).
- `0x0202 CMSG_UNLEARN_SKILL` C→S: native `Script_AbandonSkill`
  (`0x005CE2C0–0x005CE39A`) writes opcode `0x0202` then one u32 skill ID via
  `0x0047B0A0`. AzerothCore `HandleUnlearnSkillOpcode`
  (`SkillHandler.cpp:91–102`) and pinned wowm agree on the u32 field. Its
  generated codec truncates to u16 and validates closed `Skill`; see ORACLE-033
  raw values.
- `0x0203 SMSG_REMOVED_SPELL` S→C: native `OnUnlearnedSpells`
  (`0x006E7840–0x006E78C7`) reads one u32. AzerothCore `Player::SendLearnPacket`
  (`Player.cpp:3141–3143`) and pinned Wrath wowm agree.
- `0x0251 CMSG_LEARN_TALENT` C→S: native `Script_LearnTalent`
  (`0x005C80E0–0x005C8305`) writes opcode, talent u32 and rank u32.
  AzerothCore `HandleLearnTalentOpcode` (`SkillHandler.cpp:25–32`) and pinned
  wowm agree on two u32 fields. Generated `Talent` enum conversion is not wire
  validation; see ORACLE-033 raw values. UI rank increment is not a wire rule.
- `0x02AA MSG_TALENT_WIPE_CONFIRM` S→C: native `OnPlayerEvent`
  (`0x006E2E90`) routes selector `0x02AA` through table entry to
  `0x006E3D3C`; that branch reads fixed u64 GUID and u32 cost. AzerothCore
  `Player::SendTalentWipeConfirm` (`Player.cpp:9106–9112`) and pinned server
  declaration agree.
- `0x041E SMSG_SEND_UNLEARN_SPELLS` S→C: native `OnPlayerEvent`
  (`0x006E2240`) checks opcode `0x041E`, reads u32 count then u32 spell IDs.
  AzerothCore `Player::SendUnlearnSpells` (`Player.cpp:2885–2927`) and pinned
  Wrath wowm agree.
- `0x04C0 SMSG_TALENTS_INFO` S→C: native `0x006CD770` reads selector u8;
  zero dispatches player data through `0x005C9E50`/`0x005C9740`, nonzero
  dispatches pet data through `0x005C9F10`/`0x005C98A0`. Player groups carry
  talent and glyph arrays; pet branch carries points and counted talent
  records. AzerothCore `SendTalentsInfoData` and both builders
  (`Player.cpp:14726–14838`) and pinned wowm agree on layouts. Native selector
  behavior is zero=player, nonzero=pet; generated enum admits only 0/1. The
  independent `S033-04C0-SC-TALENTS-INFO-UNKNOWN-NONZERO-SELECTOR` fixture
  covers selector `0x80` through the pet branch. See ORACLE-033 raw values.
- `0x04C1 CMSG_LEARN_PREVIEW_TALENTS` and `0x04C2
  CMSG_LEARN_PREVIEW_TALENTS_PET` C→S: native `Script_LearnPreviewTalents`
  (`0x005C6A10–0x005C6C56`) writes player u32 count/pairs or fixed u64 pet GUID,
  then count/pairs. AzerothCore `HandleLearnPreviewTalents`
  (`SkillHandler.cpp:34–63`), `HandleLearnPreviewTalentsPet`
  (`PetHandler.cpp:1119–1145`), and pinned declarations agree on field widths;
  generated `Talent` enums are not imposed on raw u32 IDs.

- `0x021F`: `Script_BuySkillTier` (`0x005CE6F0–0x005CE862`) writes opcode
  `0x021F`, one skill value through the four-byte append helper `0x0047B0A0`,
  then submits the built message through the send call at `0x005CE849`.
  Native body is one `u32`. The pinned generated doc renders an empty-body
  candidate, but its linked `.wowm` source and Rust codec are absent; AzerothCore
  `Opcodes.cpp` marks receiver `STATUS_NEVER/Handle_NULL` and has no writer.
  Native send path controls; local codec fixture `skill-buy-step.hex` is
  synthetic. Source gap and discrepancy are tracked as
  [ORACLE-033](../KNOWN-ORACLE-BUGS.md#oracle-033-skill-buy-sender-bodies).
- `0x0220`: `Script_AcceptSkillUps` (`0x005CE5D0–0x005CE6E5`) writes opcode
  `0x0220`, reserves a four-byte count, appends two `u32` values per emitted
  record, patches count through `0x0047AF90`, then sends at `0x005CE686`.
  Native body is `u32 count` plus `{u32 skill, u32 rank}` records. Emission
  filters in this UI path are not decoder eligibility rules. The pinned
  generated doc renders an empty-body candidate, but linked source and codec are
  absent; AzerothCore marks receiver `STATUS_NEVER/Handle_NULL` and has no
  writer. Native send path controls; see ORACLE-033 for source gap details.
- `0x02AA` client direction: `CGPlayer_C__TalkToTalentMaster`
  (`0x006DB1C0–0x006DB31C`) writes opcode `0x02AA` and calls the eight-byte
  append helper `0x0047B100` for the GUID before send at `0x006DB306`.
  This directly confirms full eight-byte C→S GUID, matching the local fixture.
  The S→C `GUID + u32` form is directly confirmed by native dispatch through
  `OnPlayerEvent` (`0x006E2E90`) to `0x006E3D3C`, which reads fixed u64 and u32;
  AzerothCore `Player::SendTalentWipeConfirm` and pinned wowm agree.
- `0x03F4`: handler `0x006CE0C0` reads packed player GUID, calls
  `0x005C9FF0` → `0x005C9740` for points/specs/glyphs, then `0x006CDF30` for
  gear. The shared group reader consumes u32 points, u8 group count/active
  selector, then per group u8 talent count, u32/u8 talent records, u8 glyph
  count and u16 glyph IDs. Only afterward does the gear reader consume its u32
  mask and 19 slot records. AzerothCore `HandleInspectOpcode`,
  `BuildPlayerTalentsInfoData` and `BuildEnchantmentsInfoData` agree. Pinned
  wowm puts glyphs in a separate message-level list; its gear-mask helper reads
  u32/32 slots but writes and sizes u16. Its `Talent` enum also narrows talent
  IDs; native plus AzerothCore resolve the layout, and raw ID preservation is
  tracked in [ORACLE-033](../KNOWN-ORACLE-BUGS.md#oracle-033-raw-catalog-values).
  Independent `S033-03F4-SC-INSPECT-GEAR-SLOT-BIT-00` through `-18` fixtures
  prove the 19 represented mask bits one at a time; the enchantment fixture
  independently checks all 16 selected enchantment IDs.
- `0x04FA`: native registration reaches shared dispatcher `0x00526530`.
  Retained selector table maps opcode to common fallback `0x00526EDE`, which
  reads no message fields. AzerothCore marks the server opcode `STATUS_NEVER`
  and has no writer. Pinned wowm declares a u8 body, and its generated Wrath
  reader, writer, and size method implement that one-byte candidate; the wowm
  comment says the message only exists in AzerothCore/TrinityCore. Native
  fallback evidence contradicts admitting that payload, so final bounded
  disposition is catalog-only; neither the one-byte nor empty body is admitted.
- `0x0201`, `0x0466`, and `0x0467`: exhaustive reports retain 15, 3, and 2
  literal references respectively; reviewed references are unrelated numeric
  uses, with no protocol-context candidate or `ClientServices::Send` call.
  AzerothCore marks each `STATUS_NEVER/Handle_NULL`; pinned wow_messages has no
  body declaration. Final dispositions are bounded catalog-only, not claims of
  universal nonexistence. The two `0x0467` symbol overlaps are tooltip functions
  (`CGTooltip__SetGlyph`, `CGTooltip_SetGlyph`), not message endpoints. Reviewed
  glyph placement does not construct either opcode. Glyph removal sends the
  separate `CMSG_REMOVE_GLYPH` (`0x048A`) with one u32 socket slot, owned by
  SPEC-020; it does not establish a body for `0x0466` or `0x0467`.
- `0x0213`: pinned wowm and generated Rust codec declare an empty body, but
  AzerothCore maps it to `STATUS_NEVER/Handle_NULL`. The exhaustive report's two
  literal hits are in `CGTradeInfo__AddPlayerItem` and
  `OnArenaTeamCommandResult`; neither is a send path. Native
  `Script_ConfirmTalentWipe` (`0x0051BF50–0x0051BF8E`) calls
  `CGPlayer_C__TalkToTalentMaster` (`0x006DB1C0–0x006DB31C`), which instead sends
  `0x02AA` with a full eight-byte GUID. Reviewed disposition is catalog-only;
  the empty wowm shape is not admitted as build-12340 wire support.
- `0x04C3`: sole all-literal hit is an argument in
  `Script_SetBagPortraitTexture` (`0x005D7180–0x005D729A`), not opcode
  emission. `Script_SetActiveTalentGroup` (`0x005C5E70–0x005C5EFB`) updates
  local talent UI state; reviewed path has no message construction or
  `ClientServices::Send`. AzerothCore marks `STATUS_NEVER/Handle_NULL`; pinned
  wow_messages has no body declaration. Final bounded disposition: catalog-only,
  no body admitted.

All 21 opcode reports and 32 instruction windows have reproducible cache
locators; cache README and manifest record inputs, commands and limitations.
Evidence review is complete for every row. The six catalog-only dispositions
are bounded and do not claim universal nonexistence. `SMSG_INITIAL_SPELLS`
remains the SPEC-070 provisional exception; its exact codec, count bounds and
fixtures are indexed in
[`tests/fixtures/spec_033/README.md`](../../tests/fixtures/spec_033/README.md).
All local fixtures are synthetic, not captures. Arbitrary-input tests are not
fuzz assurance. Required local gates passed; no fuzz target/smoke command or
hosted CI run is claimed. This completed record is archived under
`specs/implemented/` with inbound links and relative URLs updated.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `SMSG_SET_PROFICIENCY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_set_proficiency.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_proficiency.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
class: ItemClass<u8; numeric catalog>
item_sub_class_mask: u32
```

### `SMSG_INITIAL_SPELLS` (S→C declaration)

Definition: pinned 3.3.5 `wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm:54–63`.

Rust provisional codec: `src/world/messages/spellbook/initial_spells.rs`.

Independent synthetic fixtures `S033-012A-SC-INITIAL-SPELLS-EMPTY`,
`...-ONE-EACH`, `...-TWO-SPELLS`, and `...-TWO-COOLDOWNS`; see
[`tests/fixtures/spec_033/README.md`](../../tests/fixtures/spec_033/README.md).

```text
unknown1: u8
spell_count: u16; count/length for initial_spells
initial_spells: InitialSpell[spell_count]
cooldown_count: u16; count/length for cooldowns
cooldowns: CooldownSpell[cooldown_count]
```

Native `OnInitialSpells` reads u8 header, u16 spell count, 6-byte spell records,
u16 cooldown count, then 16-byte cooldown records. AzerothCore
`Player::SendInitialSpells`, `Player.cpp:2789–2882`, writes same order; pinned
3.3.5 wowm declares same widths/order. Native uses category-cooldown high bit
internally but codec preserves raw bits. Body length is
`5 + 6 * spell_count + 16 * cooldown_count` (maximum 1,441,775 bytes); codec
checks both counted regions before allocation. Four independent exact-byte
fixtures cover empty, mixed, spell-only, and cooldown-only forms. Tests
`independent_literals_cover_empty_single_and_multiple_record_lists`,
`infeasible_wire_counts_fail_before_record_allocation`,
`count_width_accepts_u16_max_and_rejects_max_plus_one`, and
`arbitrary_initial_spells_bodies_remain_bounded` cover exact fields, every
fixture prefix/trailing byte, infeasible and maximum u16 counts, and arbitrary
input. SPEC-070 source findings do not claim capture or native EOF
behavior; see
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `SMSG_LEARNED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_learned_spell.wowm:7–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_learned_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
unknown: u16
```

### `SMSG_SUPERCEDED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_superceded_spell.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_superceded_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

Pinned wowm candidate (incorrect order): `new: Spell`, then `old: Spell`.
The reviewed build-12340 contract is:

```text
old: Spell
new: Spell
```

Independent `S033-012C-SC-SUPERCEDED-SPELL` bytes encode superseded ID
`0x11223344`, then replacement ID `0xAABBCCDD`; named regression
`superceded_spell_wire_order_is_superseded_then_replacement_regression` protects
field meaning, exact bytes, and strict body boundaries.

### `CMSG_UNLEARN_SKILL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_unlearn_skill.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_unlearn_skill.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
skill: Skill<u32; numeric catalog>
```

### `SMSG_REMOVED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_removed_spell.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_removed_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
spell: Spell
```

### `CMSG_UNLEARN_TALENTS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_unlearn_talents.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_LEARN_TALENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_learn_talent.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_learn_talent.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
talent: Talent<u32; numeric catalog>
requested_rank: u32
```

### `CMSG_TALENT_WIPE_CONFIRM_CLIENT` (C→S; wowm `MSG_TALENT_WIPE_CONFIRM_Client`)

Definition: `wow_message_parser/wowm/world/spell/msg_talent_wipe_confirm_client.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
wiping_npc: Guid<u64>
```

### `SMSG_TALENT_WIPE_CONFIRM_SERVER` (S→C; wowm `MSG_TALENT_WIPE_CONFIRM_Server`)

Definition: `wow_message_parser/wowm/world/spell/msg_talent_wipe_confirm_server.wowm:5–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
wiping_npc: Guid<u64>
cost_in_copper: u32
```

### `SMSG_INSPECT_TALENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_inspect_talent.wowm:33–44`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_inspect_talent.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
unspent_talent_points: u32
amount_of_specs: u8; count/length for specs
active_spec: u8
specs: InspectTalentSpec[amount_of_specs]
amount_of_glyphs: u8; count/length for glyphs
glyphs: u16[amount_of_glyphs]
talent_gear_mask: InspectTalentGearMask
```

### `SMSG_SEND_UNLEARN_SPELLS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_send_unlearn_spells.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_send_unlearn_spells.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_spells: u32; count/length for spells
spells: Spell[amount_of_spells]
```

### `SMSG_TALENTS_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_talents_info.wowm:17–30`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_talents_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
talent_type: TalentInfoType<u8; numeric catalog>
points_left: u32
if selector(talent_type; PET):
    amount_of_talents: u8; count/length for talents
    talents: InspectTalent[amount_of_talents]
else if selector(talent_type; PLAYER):
    amount_of_specs: u8; count/length for specs
    active_spec: u8
    specs: TalentInfoSpec[amount_of_specs]
```

### `CMSG_LEARN_PREVIEW_TALENTS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_learn_preview_talents.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_learn_preview_talents.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_talents: u32; count/length for talents
talents: PreviewTalent[amount_of_talents]
```

### `CMSG_LEARN_PREVIEW_TALENTS_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_learn_preview_talents_pet.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_learn_preview_talents_pet.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
amount_of_talents: u32; count/length for talents
talents: PreviewTalent[amount_of_talents]
```

### `SMSG_TALENTS_INVOLUNTARILY_RESET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_talents_involuntarily_reset.wowm:2–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_talents_involuntarily_reset.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u8
```
