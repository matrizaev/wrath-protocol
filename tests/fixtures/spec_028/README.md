# SPEC-028 source review and independent fixtures

Owner: [SPEC-028](../../../specs/implemented/SPEC-028-combat-control-and-duels.md).
Target: unmodified WoW 3.3.5a Windows 386 build 12340.

Pinned source revisions:

- gtker fork `wow_messages`: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Supplemental TrinityCore 3.3.5: `92127cd6252edb96fbfa36540db0eba17d0031fa`, used only to corroborate exercised `0x0149` empty sending.
- Native client SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; Binana profile `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.

wow_messages paths below are relative to its pinned checkout root. AzerothCore
paths are relative to `.upstream/azerothcore-wotlk/src/server/game`. Native
addresses are VAs in the identity-pinned PE. Reusable static artifacts and
reproducer: [native cache review](../../../.upstream/native-12340/README.md#spec-028-retained-review)
and ignored `.upstream/native-12340/spec-028/`. The
[all-literal-reference triage](native-literal-triage.md) records every opcode
query count and candidate dispositions. These are static findings, not captures
or native execution.

## Reviewed row contracts

| Opcode / direction | wow_messages declaration and Rust codec | AzerothCore operational path | Native build-12340 evidence | Frozen contract / comparison |
| --- | --- | --- | --- | --- |
| `0x013C` S→C AI reaction | `wow_message_parser/wowm/world/combat/smsg_ai_reaction.wowm`; `wow_world_messages/src/world/shared/smsg_ai_reaction_vanilla_tbc_wrath.rs` | `Entities/Creature/Creature.cpp` AI-reaction send sites; `Entities/Unit/Unit.cpp` | registered `OnUnitReaction` (`0x00716B10`), registration `0x007426E4` | full GUID then raw `u32`; 12 bytes |
| `0x0141` C→S attack swing | `combat/cmsg_attackswing.wowm`; `world/shared/cmsg_attackswing_vanilla_tbc_wrath.rs` | `Handlers/CombatHandler.cpp::HandleAttackSwingOpcode` reads `ObjectGuid` | `CGPlayer_C__MeleeModeEnter` (`0x006E2610–0x006E287B`) appends opcode and full 64-bit target via `CDataStore::Put(u64)` (`0x0047B100`) | full target GUID; 8 bytes |
| `0x0142` C→S attack stop | `combat/cmsg_attackstop.wowm`; `world/shared/cmsg_attackstop_vanilla_tbc_wrath.rs` | `Handlers/CombatHandler.cpp::HandleAttackStopOpcode` reads no fields | `CGUnit_C__StopAttack` (`0x007559E0–0x00755A54`) constructs/sends opcode without payload writes | empty; 0 bytes |
| `0x0143` S→C attack start | `combat/smsg_attackstart.wowm`; `world/shared/smsg_attackstart_vanilla_tbc_wrath.rs` | `Entities/Unit/Unit.cpp` attack-start send path | shared `OnUnitCombatEvent` (`0x00756800`), registration `0x00756BDC`, table branch `0x00756834`; reads two full GUIDs | full attacker and victim GUIDs; 16 bytes |
| `0x0144` S→C attack stop | `combat/smsg_attackstop.wowm`; `world/shared/smsg_attackstop_vanilla_tbc_wrath.rs` | `Entities/Unit/Unit.cpp`; `Server/Packets/CombatPackets.cpp::SAttackStop::Write` appends two packed GUIDs and `uint32(NowDead)` | `OnUnitCombatEvent` registration `0x00756BED`, table branch `0x00756B21`; packed GUID readers and one `u32` | packed attacker, packed victim, raw `u32`; 6–22 bytes |
| `0x0145` S→C not-in-range | `combat/smsg_attackswing_notinrange.wowm`; matching shared Rust codec | `Entities/Player/PlayerMisc.cpp::SendAttackSwingNotInRange` constructs zero-capacity packet | `OnUnitCombatEvent` registration `0x00756C0F`, table branch `0x00756A1D`; returns without reading body | empty; 0 bytes |
| `0x0146` S→C bad-facing | `combat/smsg_attackswing_badfacing.wowm`; matching shared Rust codec | `PlayerMisc.cpp::SendAttackSwingBadFacing` sends empty packet | `OnUnitCombatEvent` registration `0x00756C20`, table branch `0x00756A2F`; returns without reading body | empty; 0 bytes |
| `0x0148` S→C dead-target | `combat/smsg_attackswing_deadtarget.wowm`; matching shared Rust codec | `PlayerMisc.cpp::SendAttackSwingDeadTarget` sends empty packet | `OnUnitCombatEvent` registration `0x00756C31`, table branch `0x00756A41`; shared no-read branch with `0x0149` | empty; 0 bytes |
| `0x0149` S→C cannot-attack | `combat/smsg_attackswing_cant_attack.wowm`; matching shared Rust codec | `PlayerMisc.cpp::SendAttackSwingCantAttack` creates an empty packet; no callsite exists in pinned AzerothCore. Pinned TrinityCore has exercised call at `Entities/Player/Player.cpp:1037`; `Player::SendAttackSwingCantAttack` (`20068–20071`) calls `AttackSwingCantAttack::Write`, whose `ServerPacket` has size 0 and no fields (`Server/Packets/CombatPackets.h:64–68`). | registered as `OnUnitCombatEvent` at `0x00756C45`, table branch `0x00756A41`; shares no-read branch with `0x0148`. `0x00756A5D` belongs to `0x01FC`, not this opcode. | empty; 0 bytes. Native no-read path corroborates source empty writers; no alternate body admitted. See [ORACLE-028-CANT-ATTACK](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-028-cant-attack-native-dispatch-branch-reads-no-body). |
| `0x014A` S→C attacker-state update | `combat/smsg_attackerstateupdate_3_3_5.wowm`; `world/wrath/smsg_attackerstateupdate.rs` | exercised `Entities/Unit/Unit.cpp::SendAttackStateUpdate` | registration `0x00756BFE`; shared handler branch `0x007568A1` calls `ATTACKROUNDINFO__Unpack` (`0x00755630`); scalar and packed-GUID helpers are retained | packed GUIDs; `u8` record count; absorb/resist arrays each count-sized; selectors `0x60`, `0x180`, `0x2000`, `0x800000`, `0x1`; 48-byte source-defined tail. AC agrees on arrays/order and ten-float tail; wowm/generated codec use scalar absorb/resist and include `UNK19`. Native reads ten float words plus trailer, matching that tail shape, but ignores read failures. See [ORACLE-028-ATTACKER-STATE](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-028-attacker-state-update-native-conditional-shape). |
| `0x014E` S→C cancel combat | `combat/smsg_cancel_combat.wowm`; matching shared Rust codec | `PlayerMisc.cpp::SendAttackSwingCancelAttack` sends empty packet | registered `OnCancelCombat` (`0x006E2210`), registration `0x006E871F`; no payload reads | empty; 0 bytes |
| `0x0167` S→C duel requested | `duel/smsg_duel_requested.wowm`; matching shared Rust codec | `Spells/SpellEffects.cpp` writes arbiter then caster full GUID | registered `CGDuelInfo__OnDuelRequested` (`0x005CFCD0`), registration `0x005CFDDC`; reads two full GUIDs | full arbiter and initiator GUIDs; 16 bytes |
| `0x0168` S→C duel out of bounds | `duel/smsg_duel_outofbounds.wowm`; matching shared Rust codec | `Entities/Player/Player.cpp` duel out-of-bounds sender is empty | `CGDuelInfo__OnDuelOutOfBounds` (`0x005CF910`), registration `0x005CFDED`; no body fields | empty; 0 bytes |
| `0x0169` S→C duel in bounds | `duel/smsg_duel_inbounds.wowm`; matching shared Rust codec | `Player.cpp` duel in-bounds sender is empty | `CGDuelInfo__OnDuelInBounds` (`0x005CF930`), registration `0x005CFDFE`; no body fields | empty; 0 bytes |
| `0x016A` S→C duel complete | `duel/smsg_duel_complete.wowm`; matching shared Rust codec | `Player.cpp` writes raw `uint8` completion value | `CGDuelInfo__OnDuelComplete` (`0x005CFA90`), registration `0x005CFE20`; reads a byte and branches zero/nonzero | preserve raw `u8`; 1 byte |
| `0x016B` S→C duel winner | `duel/smsg_duel_winner.wowm`; matching shared Rust codec | `Player.cpp` writes reason and two NUL-terminated names | `CGDuelInfo__OnDuelWinner` (`0x005CFB20`), registration `0x005CFE31`; reads raw reason and two terminated strings | raw reason `u8`, opponent then initiator byte strings; exact body, no UTF-8 assumption |
| `0x016C` C→S duel accepted | `duel/cmsg_duel_accepted.wowm`; matching shared Rust codec | `Handlers/DuelHandler.cpp::HandleDuelAcceptedOpcode` reads full `ObjectGuid` arbiter | `CGDuelInfo__AcceptDuel` (`0x005CFBD0–0x005CFC4B`) serializes full arbiter GUID | full arbiter GUID; 8 bytes |
| `0x016D` C→S duel cancelled | `duel/cmsg_duel_cancelled.wowm`; matching shared Rust codec | `DuelHandler.cpp::HandleDuelCancelledOpcode` reads full `ObjectGuid` | `CGDuelInfo__CancelDuel` (`0x005CFC50–0x005CFCCB`) serializes full arbiter GUID | full arbiter GUID; 8 bytes |
| `0x01FC` S→C environmental damage | `combat/smsg_environmentaldamagelog.wowm`; `world/shared/smsg_environmental_damage_log_vanilla_tbc_wrath.rs` | `Server/Packets/CombatLogPackets.cpp::EnvironmentalDamageLog::Write` writes full GUID, type, amount, resisted, absorbed | shared `OnUnitCombatEvent` registration `0x00756C56`; opcode comparison at `0x00756819` selects branch `0x00756A5D`, which reads packed GUID, type byte, three `u32`s | packed GUID, type, amount, resisted, absorbed; 14–22 bytes. wow_messages uses full GUID and swaps absorb/resist order; AC/native scalar order agrees. See [ORACLE-028-ENV-DAMAGE](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-028-environmental-damage-packed-guid-and-field-order). |
| `0x0254` S→C zone under attack | `combat/smsg_zone_under_attack.wowm`; matching shared Rust codec | `Entities/Creature/Creature.cpp` writes raw area `u32` | `CGChat__OnZoneUnderAttack` (`0x0050C3C0`), registration `0x0050F252`; reads one `u32` | raw area `u32`; 4 bytes |
| `0x0260` S→C proc resist | `combat/smsg_procresist.wowm`; matching shared Rust codec | `Entities/Unit/Unit.cpp::SendSpellDamageResist` writes two full GUIDs, spell ID, format byte | `ProcResistHandler` (`0x00750D40`), registration `0x0075393B`; reads two full GUIDs, `u32`, byte | full GUID, full GUID, `u32`, `u8`; 21 bytes |
| `0x0298` S→C ranged timer reset | no pinned wow_messages body declaration or AzerothCore body path | no matching body writer/reader found in reviewed AzerothCore game sources | registration `0x0081029A`; `OnResetRangedCombatTimer` (`0x008071C0–0x00807395`) calls `CDataStore::ReadU32` (`0x0047B3C0`) at entry and uses that value; read success and store exhaustion are not checked | native-only raw `u32`; 4 bytes. Opcode catalog metadata alone was not layout evidence. |
| `0x02B7` S→C duel countdown | `duel/smsg_duel_countdown.wowm`; matching shared Rust codec | `Entities/Player/Player.cpp::SendDuelCountdown` writes `u32` milliseconds | `CGDuelInfo__OnDuelCountdown` (`0x005CFA50`), registration `0x005CFE0F`; reads `u32` | raw countdown `u32`; 4 bytes. No unit conversion/filtering. |
| `0x02BD` S→C durability damage death | `combat/smsg_durability_damage_death.wowm`; matching shared Rust codec | `Server/Packets/MiscPackets.h::DurabilityDamageDeath` emits empty packet | `CGChat__OnDurabilityDamageDeath` (`0x0050C810`), registration `0x0050F33B`; no body fields | empty; 0 bytes |

## Reference test review

The pinned wow_messages `.wowm` blocks contain four related embedded cases:
`CMSG_ATTACKSWING`, `SMSG_ATTACKSTART` (explicitly version `1.12`),
`SMSG_ATTACKSTOP` (explicitly version `1.12`), and the separate generic
`SMSG_ATTACKERSTATEUPDATE` definition (also version `1.12`, not the Wrath
`_3_3_5` declaration). These are source-generated parser fixtures, not
independent build-12340 evidence. The Wrath shared/manual Rust codecs have no
message-specific fixture tests for these rows. No dedicated AzerothCore packet
test suite was found for the reviewed writer/reader paths; source functions and
call sites, rather than emulator test status, establish its operational
contracts. The local literals below are separately hand-constructed.

## Oracle corrections

- `0x014A`: pinned wowm says absorb/resist are single `u32`s, adds an
  `UNK19`-selected `u32`, and has ten `f32` tail values. Generated Rust also
  imposes body size `24..=3176` and does not decode per-record arrays. Native
  handler and exercised AzerothCore writer instead use arrays with one `u32`
  per damage record and no native `UNK19` read. Native `UNK1` code reads ten
  float words followed by a trailer, matching the two source oracles' ten-float
  tail. Its `CDataStore` helpers check bounds but do not expose read failure to
  the unpacker, and its destination struct is zero-initialized; this sequence
  does not prove strict EOF validity. Codec uses that source-defined tail,
  arrays/order exercised by AC, and native selectors. It preserves unknown
  hit-info bits and does not transplant the generated size cap. Minimum body is 24 bytes. Maximum is 5196 bytes:
  `(4 + 9 + 9 + 8 + 1) + 255*(12 + 4 + 4) + (1 + 4 + 4 + 4 + 4 + 48)`; terms are
  header with maximum packed GUIDs, records and both arrays, then victim byte,
  two fixed words, block, rage and the 48-byte tail.
- `0x01FC`: AzerothCore's packet writer and native reader order scalar fields as
  amount, resisted, absorbed. wow_messages declares full GUID and amount,
  absorb, resist. Contract uses native packed GUID and amount/resisted/absorbed.
- `0x0148` and `0x0149`: native jump-table entries share branch `0x00756A41`,
  which reads no payload. The previously attributed packed-GUID/type/three-word
  reads are branch `0x00756A5D`, selected only for `0x01FC`; that false
  association is corrected in [ORACLE-028-CANT-ATTACK](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-028-cant-attack-native-dispatch-branch-reads-no-body).

These corrections are recorded in
[`KNOWN-ORACLE-BUGS.md`](../../../specs/KNOWN-ORACLE-BUGS.md) under
`ORACLE-028-*` entries. The
[all-literal-reference triage](native-literal-triage.md) lists all 380 opcode
immediate hits and reviewed false correlations. Source candidates, names and
registrations are never used alone as proof.

## Independent fixture inventory

All `.hex` expectations are hand-constructed synthetic literal bytes from the
reviewed fields below; none is a capture or oracle-generated encoding. The
[explicit fixture and operation-ID inventory](native-cases.md) lists each file
exactly once, with byte length, fields/conditional branch, source provenance,
and public test name. `tests/spec_028.rs` decodes every independent literal and
compares it against output from separately constructed public values; writer
expectations never derive from decoder results. All 33 valid fixtures receive
body-length agreement, every strict prefix for nonempty bodies, and
trailing-byte rejection. Six new attacker-state fixtures independently select
absorb bits `0x20` and `0x40`, resist bits `0x80` and `0x100`, block `0x2000`,
and rage `0x00800000`; each has exact read, write, length, prefix, and trailing
checks. The malformed winner fixture is read-only and must return a typed codec
error.

`tests/spec_028.rs` additionally checks opcode/direction constants, raw values,
attacker-state conditional invariants, 255-record maximum, duel-name
termination, arbitrary input across all 24 decoders, and structured attacker
state bit patterns. Tests exercise public codec behavior, not private helper
implementations.
