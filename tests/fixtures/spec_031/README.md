# SPEC-031 provisional SPEC-070 spell-state fixtures

Literals are independently authored from the field tables and source comparison
below. They are synthetic body representations, not captures. Bodies omit opcode
and framing headers. The three delivered rows remain provisional under SPEC-070;
parent SPEC-031 remains unimplemented.

| Fixture ID | File | Message / direction | Bytes | Expected fields |
| --- | --- | --- | ---: | --- |
| `S031-0134-SC-COOLDOWN-EMPTY` | `spell-cooldown-empty.hex` | `SMSG_SPELL_COOLDOWN`, S→C | 9 | Full GUID, raw flags `A5`, zero entries |
| `S031-0134-SC-COOLDOWN-TWO-RAW` | `spell-cooldown-two.hex` | `SMSG_SPELL_COOLDOWN`, S→C | 25 | Full GUID, flags `FD`, two independent raw spell/cooldown pairs |
| `S031-0495-SC-AURA-UPDATE-ALL-MIXED-RAW` | `aura-update-all-mixed.hex` | `SMSG_AURA_UPDATE_ALL`, S→C | 42 | Packed high unit/caster GUIDs; removal; omitted caster; duration; zero-GUID caster; raw flags and bytes |
| `S031-03BF-SC-CLEAR-TARGET-FULL-GUID` | `clear-target.hex` | `SMSG_CLEAR_TARGET`, S→C | 8 | Full GUID `0x8877665544332211`, not packed |

## Evidence and contract

Pinned references: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`; native client build
12340 SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

- `SMSG_SPELL_COOLDOWN`: native `SpellCooldownHandler`
  (`0x00806DD0..0x00807057`) reads full u64 GUID, u8 flags, then repeated
  `(u32 spell ID, u32 cooldown)` pairs. Matches wow_messages
  `smsg_spell_cooldown.wowm:15–21` and AzerothCore
  `Unit::BuildCooldownPacket`, `Entities/Unit/Unit.cpp:17035–17053`.
  Native flag-bit tests do not establish a closed allowlist or application cap.
- `SMSG_AURA_UPDATE_ALL`: native `OnAuraUpdate` and
  `CGUnit_C__OnAuraUpdate` (`0x007300A0..0x007300FE`,
  `0x0072F5D0..0x0072FDFF`) read packed unit GUID then records through body end.
  A record is slot u8 + spell ID u32; ID zero ends removal record. Nonzero ID
  adds flags/level/stack u8s, packed caster GUID when flag `0x08` is clear, and
  duration/time u32s when `0x20` is set. Matches AzerothCore
  `AuraApplication::BuildUpdatePacket`, `Spells/Auras/SpellAuras.cpp:187–222`.
  Pinned wow_messages reverses the caster selector and omits removal; native
  evidence controls (`ORACLE-031-AURA-UPDATE`).
- `SMSG_CLEAR_TARGET`: native `OnUnitCombatEvent`
  (`0x00756800..0x00756BA3`) reads a full u64 GUID; AzerothCore
  `Spell::EffectForceDeselect`, `Spells/SpellEffects.cpp:4786–4788`, writes the
  same eight-byte body; wow_messages Wrath declaration agrees.

Native static review does not prove captures, frame boundaries, or EOF policy.
Each literal has a separately constructed expected value and production-path
read/write/length checks. The eight tests in `tests/spec_031.rs` cover valid
variable-list boundaries, partial-entry truncation, every fixed-body prefix,
conditional aura fields, raw values, arbitrary bytes, and unprefixed list sizes.
No fuzz target/smoke command exists; no fuzz assurance is claimed.
