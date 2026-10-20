# SPEC-033 fixtures

These are independent synthetic message bodies. They omit opcode/frame headers
and are not captures. The first four literals support SPEC-070's provisional
`SMSG_INITIAL_SPELLS` slice. Remaining literals support the admitted SPEC-033
codec rows. Full native/source findings and bounded catalog-only dispositions
are recorded in the [completed evidence review](../../../specs/implemented/SPEC-033-spellbooks-talents-and-skills.md#completed-native-source-evidence-review).
Fixtures do not prove compatibility by themselves. `SMSG_SUPERCEDED_SPELL` uses
native/AzerothCore old-then-replacement order; pinned wow_messages reverses the
field names/order. See [ORACLE-033-SUPERCEDED-SPELL-ORDER](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-033-superceded-spell-order).

| Fixture ID | File | Shape | Bytes |
| --- | --- | --- | ---: |
| `S033-012A-SC-INITIAL-SPELLS-EMPTY` | `initial-spells-empty.hex` | zero spell/cooldown records, raw leading byte | 5 |
| `S033-012A-SC-INITIAL-SPELLS-ONE-EACH` | `initial-spells-one-each.hex` | one record each; high cooldown bit | 27 |
| `S033-012A-SC-INITIAL-SPELLS-TWO-SPELLS` | `initial-spells-two-no-cooldowns.hex` | two spell records | 17 |
| `S033-012A-SC-INITIAL-SPELLS-TWO-COOLDOWNS` | `initial-spells-no-spells-two-cooldowns.hex` | two cooldown records | 37 |
| `S033-0127-SC-SET-PROFICIENCY` | `set-proficiency.hex` | known class and subclass mask | 5 |
| `S033-0127-SC-SET-PROFICIENCY-UNKNOWN-CLASS` | `set-proficiency-unknown-class.hex` | unknown class byte preserved as raw u8 | 5 |
| `S033-012B-SC-LEARNED-SPELL` | `learned-spell.hex` | spell ID and unknown word | 6 |
| `S033-012C-SC-SUPERCEDED-SPELL` | `superceded-spell.hex` | superseded ID `0x11223344`, then replacement ID `0xAABBCCDD` | 8 |
| `S033-0202-CS-UNLEARN-SKILL` | `unlearn-skill.hex` | raw skill ID | 4 |
| `S033-0203-SC-REMOVED-SPELL` | `removed-spell.hex` | raw spell ID | 4 |
| `S033-021F-CS-SKILL-BUY-STEP` | `skill-buy-step.hex` | native sender's raw skill ID | 4 |
| `S033-0220-CS-SKILL-BUY-RANK` | `skill-buy-rank.hex` | two skill/rank records | 20 |
| `S033-0220-CS-SKILL-BUY-RANK-EMPTY` | `skill-buy-rank-empty.hex` | zero rank records | 4 |
| `S033-0251-CS-LEARN-TALENT` | `learn-talent.hex` | talent ID and raw requested rank | 8 |
| `S033-02AA-CS-TALENT-WIPE` | `talent-wipe-client.hex` | full eight-byte GUID | 8 |
| `S033-02AA-SC-TALENT-WIPE` | `talent-wipe-server.hex` | full GUID and copper cost | 12 |
| `S033-041E-SC-SEND-UNLEARN-SPELLS` | `send-unlearn-spells.hex` | two spell IDs | 12 |
| `S033-041E-SC-SEND-UNLEARN-SPELLS-EMPTY` | `send-unlearn-spells-empty.hex` | zero spell IDs | 4 |
| `S033-04C1-CS-PREVIEW-TALENTS` | `preview-talents-player.hex` | two talent/rank records | 20 |
| `S033-04C1-CS-PREVIEW-TALENTS-EMPTY` | `preview-talents-player-empty.hex` | zero talent records | 4 |
| `S033-04C2-CS-PREVIEW-TALENTS-PET-EMPTY` | `preview-talents-pet-empty.hex` | full GUID and zero records | 12 |
| `S033-04C2-CS-PREVIEW-TALENTS-PET` | `preview-talents-pet.hex` | full GUID and two records | 28 |
| `S033-04C0-SC-TALENTS-INFO-PLAYER` | `talents-info-player.hex` | two player specs with distinct glyph arrays | 27 |
| `S033-04C0-SC-TALENTS-INFO-PET` | `talents-info-pet.hex` | pet selector and two talent records | 16 |
| `S033-04C0-SC-TALENTS-INFO-UNKNOWN-NONZERO-SELECTOR` | `talents-info-pet-unknown-selector.hex` | nonstandard nonzero selector preserves pet layout | 16 |
| `S033-04C0-SC-TALENTS-INFO-PLAYER-EMPTY` | `talents-info-player-empty.hex` | player branch with zero specs | 7 |
| `S033-04C0-SC-TALENTS-INFO-PLAYER-EMPTY-SPEC` | `talents-info-player-empty-spec.hex` | one spec with zero talents and glyphs | 9 |
| `S033-04C0-SC-TALENTS-INFO-PET-EMPTY` | `talents-info-pet-empty.hex` | pet branch with zero talents | 6 |
| `S033-03F4-SC-INSPECT-TALENT-EMPTY` | `inspect-talent-empty.hex` | empty player talent groups and gear | 11 |
| `S033-03F4-SC-INSPECT-TALENT-MULTIPLE` | `inspect-talent-multiple.hex` | multiple specs/glyphs and sparse gear | 80 |
| `S033-03F4-SC-INSPECT-TALENT-ENCHANT-MASK` | `inspect-talent-enchant-mask.hex` | all 16 enchantment mask bits and values independently selected | 56 |
| `S033-03F4-SC-INSPECT-GEAR-SLOT-BIT-00` … `S033-03F4-SC-INSPECT-GEAR-SLOT-BIT-18` | `inspect-talent-gear-slot-masks.hex` (rows 1–19) | one independent gear-slot mask bit and matching slot record per body | 24 each |

## Evidence and contract

Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`; native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

Native `OnInitialSpells` (`0x006DF050..0x006DF19D`) reads raw u8, u16 spell
count and six-byte `{u32 spell, u16 unknown}` records, then u16 cooldown count
and sixteen-byte `{u32 spell, u16 item, u16 category, u32 cooldown, u32
category_cooldown}` records. It consumes the raw counts and retains the high
category-cooldown bit in the wire word; native masking is application behavior.
The pinned wowm declaration and Wrath codec agree on widths and order. Body
length is `5 + 6 * spell_count + 16 * cooldown_count` (maximum 1,441,775 bytes).
AzerothCore `Player::SendInitialSpells`, `Entities/Player/Player.cpp:2789–2882`,
writes this order; its count/emission mismatch is not copied as wire validity.
The codec validates counted regions against remaining bytes before allocation.

The native proficiency reader consumes a raw u8 class; the generated wow_messages
codec narrows it to closed `ItemClass`. The local codec preserves the byte.
Synthetic `0xFF` regression proves byte round-trip only, not original-client
handling of an unknown class. See [ORACLE-033 raw values](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-033-raw-catalog-values).

Native `0x04C0` uses pet layout for every nonzero selector; the independent
`0x80` fixture preserves that selector and pet branch. Generated wow_messages
accepts only selector values 0/1. See [ORACLE-033 raw values](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-033-raw-catalog-values).

Native review establishes `0x021F` as one-u32 skill ID and `0x0220` as a
u32-counted list of u32/u32 records, overriding generated-doc empty-body
candidates whose linked wowm sources/codecs are absent. `0x012C` is superseded
u32 then replacement u32; fixture IDs distinguish these meanings and correct
the pinned wowm `new`-then-`old` order (ORACLE-033-SUPERCEDED-SPELL-ORDER).
Both `0x02AA` directions
are reviewed: client sends fixed u64 GUID; server sends fixed u64 GUID plus u32
cost. Native `0x03F4` reads packed player GUID, talent points/groups and per-group
glyphs, then u32 gear mask and selected gear records. AzerothCore inspect and
builder paths agree; pinned wowm's separate glyph list and u16 mask writer are
rejected. Native glyph removal instead uses separate `CMSG_REMOVE_GLYPH`
(`0x048A`) with one u32 socket slot; that path is owned by SPEC-020 and does
not provide a body for SPEC-033's catalog-only `0x0466`/`0x0467`. Full
source/native field evidence and the six bounded catalog-only rows are in the
[archived spec](../../../specs/implemented/SPEC-033-spellbooks-talents-and-skills.md#completed-native-source-evidence-review)
and [ORACLE-033](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-033-inspect-talent-layout).

Public tests in `tests/spec_033.rs` exercise all 50 independent bodies across
32 fixture files with 23 focused tests, strict prefix/trailing checks, count
feasibility and maxima,
and arbitrary-input properties for each decoder. The 19 gear-slot rows cover
mask bits 0–18 one at a time; the enchantment body independently asserts all 16
selected values. Independent expected bytes lead; round trips supplement. No
fuzz target or smoke command exists, so no fuzz assurance is claimed.
`SMSG_INITIAL_SPELLS` remains the sole SPEC-070 provisional exception.
