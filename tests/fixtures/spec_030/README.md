# SPEC-030 spell-casting and target fixtures

Body-only, hand-authored literals for build-12340 codec contracts. These are
synthetic representation fixtures, **not packet captures**. They neither claim
that native clients emitted these exact values nor establish application
eligibility, server behavior, packet EOF policy, or full-protocol compatibility.

Pinned comparisons: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. wow_messages definitions
were checked in `wow_message_parser/wowm/world/{spell,pet,chat}/`, Wrath/shared
codecs and helpers in `wow_world_messages/src/world/{wrath,shared}/`; matching
attached tests were reviewed for build tags and not used to generate local
expected bytes. AzerothCore paths/functions are identified per row below; main
reader/writer files are `Handlers/{SpellHandler,PetHandler,MiscHandler}.cpp`,
`Spells/Spell.cpp`, and `Entities/Unit/Unit.cpp`. Native client SHA-256:
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`. Cached
static artifacts are reviewed as noted below; cache files alone are navigation
evidence. The linked native dossier for earlier shared spell bodies is
[`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md).

## Admitted body fixtures

| Fixture ID | File | Message / direction | Bytes | Independent expected observation |
| --- | --- | --- | ---: | --- |
| `S030-012E-CS-CAST-REQUEST-RAW-TARGETS` | `cast-spell-no-trajectory.hex` | `CMSG_CAST_SPELL`, C→S | 10 | flags `FC`, unknown target bit retained, no trajectory |
| `S030-012E-CS-CAST-REQUEST-MOVEMENT` | `cast-spell-movement.hex` | `CMSG_CAST_SPELL`, C→S | 56 | raw flags, trajectory float bits, canonical selector 1, movement, opcode/GUID/`MovementInfo` |
| `S030-012E-CS-CAST-MOVEMENT-SELECTOR-2` | `cast-spell-movement-selector-2.hex` | `CMSG_CAST_SPELL`, C→S | 56 | nonzero selector 2 selects movement and is retained exactly |
| `S030-012E-CS-CAST-TARGET-SELECTOR-BITS` | `cast-target-selector-bits.hex` | `CMSG_CAST_SPELL`, C→S | 12×7, 24×2, 138 | ten independent records: every object/item selector bit alone, source, destination and fixed 128-byte string |
| `S030-012F-CS-CANCEL-RAW` | `cancel-cast.hex` | `CMSG_CANCEL_CAST`, C→S | 5 | counter `FE`, spell `0x11223344` |
| `S030-0130-SC-CAST-FAILED-RAW-TAILS` | `cast-failed-details.hex` | `SMSG_CAST_FAILED`, S→C | 6/10/14 | six-byte base; zero/one/two raw tail words regardless of result code |
| `S030-0131-SC-SPELL-START-NATIVE-TARGET-128` | `spell-start-all-fields.hex` | `SMSG_SPELL_START`, S→C | 218 | coexisting target fields, 128 raw string bytes and all suffix groups |
| `S030-0131-SC-SPELL-START-NO-OPTIONALS` | `spell-start-no-optionals.hex` | `SMSG_SPELL_START`, S→C | 19 | no optional groups; unknown target-mask bit retained |
| `S030-0132-SC-SPELL-GO-NATIVE-TARGET-128` | `spell-go-all-fields.hex` | `SMSG_SPELL_GO`, S→C | 238 | unequal hits/misses, reflect/non-reflect, 128 raw string bytes, variable rune/suffix groups |
| `S030-0132-SC-SPELL-GO-NO-OPTIONALS` | `spell-go-no-optionals.hex` | `SMSG_SPELL_GO`, S→C | 21 | zero hit/miss counts and no suffixes |
| `S030-0133-SC-FAILURE-PACKED-GUID` | `spell-failure.hex` | `SMSG_SPELL_FAILURE`, S→C | 15 | packed GUID, raw count, spell ID, raw result |
| `S030-02A6-SC-FAILED-OTHER-SPARSE-GUID` | `spell-failed-other.hex` | `SMSG_SPELL_FAILED_OTHER`, S→C | 8 | sparse packed GUID and raw count/result |
| `S030-0139-SC-CHANNEL-START` | `channel-start.hex` | `MSG_CHANNEL_START`, S→C | 17 | packed GUID, spell ID, duration |
| `S030-013A-SC-CHANNEL-UPDATE` | `channel-update.hex` | `MSG_CHANNEL_UPDATE`, S→C | 6 | sparse packed GUID and raw remaining time |
| `S030-0138-SC-PET-CAST-FAILED-RAW-TAILS` | `pet-cast-failed-shapes.hex` | `SMSG_PET_CAST_FAILED`, S→C | 6/10/14 | zero/one/two native remainder-selected raw words |
| `S030-0138-SC-PET-CAST-FAILED-TWO-RAW-TAILS` | `pet-cast-failed.hex` | `SMSG_PET_CAST_FAILED`, S→C | 14 | independent two-word remainder-shape witness |
| `S030-013B-CS-CANCEL-CHANNELING` | `cancel-channeling.hex` | `CMSG_CANCEL_CHANNELLING`, C→S | 4 | spell ID u32 |
| `S030-014D-SC-RESUME-CAST-BAR` | `resume-cast-bar.hex` | `SMSG_RESUME_CAST_BAR`, S→C | 16 | two packed GUIDs and three raw u32 words |
| `S030-01E2-SC-SPELL-DELAYED-PACKED-GUID` | `spell-delayed.hex` | `SMSG_SPELL_DELAYED`, S→C | 6 | packed GUID and delay u32 |
| `S030-01F0-CS-PET-CAST-BASE` | `pet-cast-request.hex` | `CMSG_PET_CAST_SPELL`, C→S | 18 | full pet GUID, counter, spell, flags, empty target fields |
| `S030-01F0-CS-PET-CAST-MOVEMENT` | `pet-cast-request-movement.hex` | `CMSG_PET_CAST_SPELL`, C→S | 63 | bit `0x02`, canonical selector 1, trajectory and complete movement record |
| `S030-01F0-CS-PET-CAST-MOVEMENT-SELECTOR-2` | `pet-cast-request-movement-selector-2.hex` | `CMSG_PET_CAST_SPELL`, C→S | 63 | nonzero selector 2 selects movement and is retained exactly |
| `S030-0330-SC-CHAIN-TARGETS` | `chain-targets.hex` | `SMSG_SPELL_UPDATE_CHAIN_TARGETS`, S→C | 32 | u32 count and two unequal full GUIDs |
| `S030-0330-SC-CHAIN-TARGETS-EMPTY` | `chain-targets-empty.hex` | `SMSG_SPELL_UPDATE_CHAIN_TARGETS`, S→C | 16 | zero count |
| `S030-03F8-CS-SPELLCLICK` | `spell-click.hex` | `CMSG_SPELLCLICK`, C→S | 8 | full target GUID |
| `S030-0462-CS-MISSILE-TRAJECTORY-BASE` | `missile-trajectory.hex` | `CMSG_UPDATE_MISSILE_TRAJECTORY`, C→S | 45 | base floats and zero movement selector |
| `S030-0462-CS-MISSILE-TRAJECTORY-MOVEMENT` | `missile-trajectory-movement.hex` | `CMSG_UPDATE_MISSILE_TRAJECTORY`, C→S | 81 | nonzero selector, movement opcode/GUID/record |
| `S030-0462-CS-MISSILE-TRAJECTORY-RAW-SELECTOR` | `missile-trajectory-noncanonical-move-stop.hex` | `CMSG_UPDATE_MISSILE_TRAJECTORY`, C→S | 81 | selector `02` preserved; nonzero selects same trailer |
| `S030-048E-SC-DEST-LOC-NOTIFICATION` | `notify-dest-loc-spell-cast.hex` | `SMSG_NOTIFY_DEST_LOC_SPELL_CAST`, S→C | 64 | leading full GUID, byte at offset 56 and all remaining bytes preserved |
| `S030-04BE-CS-PROJECTILE-POSITION` | `projectile-position-client.hex` | `CMSG_UPDATE_PROJECTILE_POSITION`, C→S | 25 | full GUID, spell, cast count, three float words |
| `S030-04BF-SC-PROJECTILE-POSITION` | `projectile-position-server.hex` | `SMSG_SET_PROJECTILE_POSITION`, S→C | 21 | full GUID, count, three float words |

The multi-case cast-failure fixture's first 16 records cover documented source
result selectors and an unknown result; final records independently demonstrate
the three legal local tail lengths without binding tail meaning to result code. The
three target-bearing bodies contain NUL and nonzero bytes inside their 128-byte
raw STRING field, followed by optional fields. All literals above are
constructed independently of production encoders.

## Reviewed contract and oracle findings

| Opcode | Native build-12340 evidence and contract | AzerothCore comparison | wow_messages comparison |
| --- | --- | --- | --- |
| `0x012E` | `SendCast` `0x0080AC90..0x0080B5C5`; shared target read/write helpers; fixed 128-byte STRING; flag bit `0x02` test; shared movement serializer call at `0x0080B466` passes canonical selector 1 | `HandleCastSpellOpcode`, `SpellHandler.cpp`; `HandleClientCastFlags` tests cast bit `0x02` and treats any nonzero movement byte as present; `SpellCastTargets` location includes packed transport GUID | `cmsg_cast_spell.wowm`; cast selector uses `== EXTRA` and generated nested enum accepts only 0/1; native/AC behavior supersedes this; target string/locations differ; see selector-2 regression and `ORACLE-030` ledger |
| `0x012F` | `Spell_C_CancelSpell` `0x00806200..0x0080638A` and `Spell_C_SpellFailed` `0x00808200..0x00808B8E`: counter u8 then spell u32 | `HandleCancelCastOpcode`, `SpellHandler.cpp:552–560`, reads same two fields | `cmsg_cancel_cast.wowm` omits counter |
| `0x0130` | `CastFailedHandler` `0x00809AF0..0x00809C6B`: cast count, spell, result, then up to two words by remaining bytes | `Spell::WriteCastResultInfo` / `SendCastResult`, `Spell.cpp:4551–4679`; no multiple-casts byte | `smsg_cast_failed.wowm` adds `multiple_casts`; corrected by `ORACLE-030-CAST-FAILED` |
| `0x0131` | spell-start receiver `0x00806700..0x00806ACF`; shared target parse; native rune-list bit `0x00200000`; fixed STRING precedes optionals | `Spell::SendSpellStart`, `Spell.cpp:4724–4790`; writer omits native-observed rune-list branch | `smsg_spell_start.wowm` lacks rune-list and models target string/locations differently |
| `0x0132` | `OnSpellGo` `0x0080E1B0..0x0080FED1`; native lists, miss branches, variable rune cooldowns and target-mask destination trailer | `Spell::SendSpellGo` / target writer, `Spell.cpp:4805–5018`; variable rune entries agree; current writer's emitted subset does not narrow native reads | `smsg_spell_go.wowm` has fixed rune cooldowns and selects destination byte using cast flags, both corrected |
| `0x0133` | registered `SpellFailureHandler` `0x00809C70`; calls packed-GUID reader at `0x00809C82`, then u8/u32/u8 readers at `0x00809C90`, `0x00809C9B`, `0x00809CA6` | `Spell::SendInterrupted`, `Spell.cpp:5176–5190`, writes packed GUID/count/spell/result | `smsg_spell_failure.wowm` declares full Guid; native proves packed width |
| `0x0138` | `PetSpellFailedHandler` `0x00806C30..0x00806DCB`: six-byte base and up to two remainder-selected u32s | `Spell::SendPetCastResult` and `WriteCastResultInfo`, `Spell.cpp:4551–4668,4700–4721`; no Bool byte | `smsg_pet_cast_failed.wowm` adds `multiple_casts` and result-selected fields; corrected by `ORACLE-030-PET-CAST-FAILED` |
| `0x0139` | `SpellChannelStart` `0x00801C90..0x00801DAB`, registered S→C; packed GUID, spell, duration | `Spell::SendChannelStart`, `Spell.cpp:5215`; no C→S body path | `msg_channel_start.wowm`; selected declaration agrees on body fields |
| `0x013A` | `SpellChannelUpdate` `0x00801DB0..0x00801F02`, registered S→C; packed GUID, remaining time | `Spell::SendChannelUpdate`, `Spell.cpp:5201`; no C→S body path | `msg_channel_update.wowm`; selected declaration agrees on body fields |
| `0x013B` | `Spell_C_CancelChannelSpell` `0x008008D0..0x00800942`: opcode `0x013B`, spell ID u32 | `HandleCancelChanneling`, `SpellHandler.cpp:651+`, reads u32 | `cmsg_cancel_channelling.wowm` declares spell ID |
| `0x014D` | `OnResumeCastBar` `0x008020C0..0x008021CE`, registered S→C; two packed-GUID reads then three u32 reads | `Opcodes.cpp:464` is STATUS_NEVER/server; no body writer found | no matching build-12340 wowm declaration/codec |
| `0x01E2` | `SpellDelayed` `0x00801B80..0x00801C81`: packed GUID then delay u32 | `Spell::DelayedChannel`, `Spell.cpp:7880–7890`, writes PackGUID + u32 | `smsg_spell_delayed.wowm` declares full Guid; corrected by `ORACLE-030-SPELL-DELAYED-PACKED-GUID` |
| `0x01F0` | native `SendCast` `0x0080AC90..0x0080B5C5` selects pet opcode and tests cast bit `0x02`; shared movement serializer call at `0x0080B466` passes canonical selector 1 | `HandlePetCastSpellOpcode`, `PetHandler.cpp:990–1080`, shares bit-tested `HandleClientCastFlags`; any nonzero movement byte selects its trailer | `cmsg_pet_cast_spell.wowm` selects trajectory by equality and generated nested enum accepts only 0/1; native/AC behavior supersedes this |
| `0x02A6` | registered handler `0x00806AD0` reads packed GUID, count u8, spell u32, result u8 at `0x00806AE2`, `0x00806AF0`, `0x00806AFB`, `0x00806B06` | `Spell::SendInterrupted`, `Spell.cpp:5176–5190`, writes all four fields | `smsg_spell_failed_other.wowm` contains only GUID and spell; corrected by `ORACLE-030` |
| `0x0330` | `UpdateChainTargetsHandler` `0x00800470..0x00800510`: full caster GUID, spell, u32 count, full GUID array | no matching AC body writer; opcode registered STATUS_NEVER/server | `smsg_spell_update_chain_targets.wowm` field order and widths agree |
| `0x03D0` | all four exact literal hits in cached `opcode-literal-crossrefs.tsv` classified: at `0x005FB733`, value is fifth stack argument to `ClntObjMgrObjectPtr` (`0x004D4DB0`) in `Script_VehicleNextSeat`; helper reads only first three explicit args (GUID low/high and mask `8`), ignoring the pointer and `0x03D0` at stack `+0x14/+0x18`. At `0x006F60EA`, value is an allocator argument to `0x0076E540` in `CObjectEffectManager__PlayOneShotEffect`; `0x007FC5F3` is stack allocation size; `0x009515F5` is structure-offset arithmetic. No hit is a transport send; no native receiver registration. Name-based target-array/helper candidates have no opcode send path. | `Opcodes.cpp:1107` maps to `Handle_NULL`; no body reader/writer | no matching declaration or codec |
| `0x03D1` | all three exact literal hits (`0x007E90E1`, `0x008C1CB3`, `0x008C20E6`) pass value to `0x00682EB0`; disassembly at `0x00682EB0–0x00682ED5` updates object fields and returns, not transport. No native receiver registration or send path. | `Opcodes.cpp:1108` maps to `Handle_NULL`; Wrath `0x03D2` is `CMSG_CHANNEL_DISPLAY_LIST` with a separate handler | no matching build-12340 declaration or codec; the pinned `.wowm` has `CMSG_CHANNEL_DISPLAY_LIST = 0x03D1` only for version `2.4.3` and moves it to `0x03D2` for `3.3.5` |
| `0x03F8` | `CGPlayer_C__SpellClick` `0x006D2740..0x006D27BA` sends opcode + full GUID | `HandleSpellClick`, `SpellHandler.cpp:721–738`, reads ObjectGuid | `cmsg_spellclick.wowm` declares one full Guid |
| `0x0462` | `CGUnit_C__SendFinalMissileTrajectoryUpdate` `0x006FD6B0..0x006FDA1E` writes base values, selector `1`, opcode `MSG_MOVE_STOP`, movement data | `HandleUpdateMissileTrajectory`, `MiscHandler.cpp:1724–1750`, reads raw selector; nonzero selects opcode/movement trailer | `cmsg_update_missile_trajectory.wowm` omits selector and trailer; corrected by `ORACLE-030-MISSILE-TRAJECTORY-MOVEMENT-TRAILER` |
| `0x048E` | `NotifyDestLocSpellCastHandler` `0x00810050..0x008100D8`, registered S→C; requests 64 bytes, observes leading GUID and byte at body offset 56 | `Opcodes.cpp:1297` is STATUS_NEVER/server; no body writer found | no matching build-12340 wowm declaration/codec |
| `0x04BE` | `CMissile__HandleMissileTrajectoryCollision` `0x00703640..0x00703725` sends full GUID, spell, count and xyz | `HandleUpdateProjectilePosition`, `SpellHandler.cpp:832–855`, reads same 25-byte body | `cmsg_update_projectile_position.wowm` agrees |
| `0x04BF` | `NotifyMissileTrajectoryCollisionHandler` `0x008005A0..0x00800610` receives full GUID, count and xyz | `HandleUpdateProjectilePosition`, `SpellHandler.cpp:863–869`, emits 21-byte body | `smsg_set_projectile_position.wowm` agrees |

For cast-request movement selector, native `SendCast` calls `0x0071F060` at
`0x0080B466` with literal selector argument `1`; helper writes that u8 through
`0x0047AFE0` at `0x0071F085..0x0071F089` before writing movement opcode/data.
This proves canonical sender output, not receiver rejection of other nonzero
values. AzerothCore's shared
`WorldSession::HandleClientCastFlags` (`SpellHandler.cpp:35–55`) branches with
`if (hasMovementData)`, so every nonzero u8 selects the opcode/GUID/MovementInfo
trailer for both cast and pet-cast handlers. Pinned wow_messages
`cmsg_cast_spell.rs::read_inner` and `cmsg_pet_cast_spell.rs::read_inner` convert
the nested byte to closed `ClientMovementData::{NotPresent, Present}`, accepting
only 0/1; local codecs follow AC's observed nonzero predicate and retain the raw
selector. Independent fixtures `S030-012E-CS-CAST-MOVEMENT-SELECTOR-2` and
`S030-01F0-CS-PET-CAST-MOVEMENT-SELECTOR-2` prove selector-2 read/write behavior.

AzerothCore registrations and `STATUS_NEVER` are runtime implementation
metadata, not native wire validity. Rows `0x014D` and `0x048E` are admitted from
native receiver layouts despite lacking source writers. `0x03D0` and `0x03D1`
remain opcode-catalog entries only under the bounded build-12340 disposition;
no claim is made about other client builds or custom servers. For `0x03D1`, the
same-numbered wowm declaration is explicitly excluded by its `2.4.3` version
selector: Wrath assigns `CMSG_CHANNEL_DISPLAY_LIST` to `0x03D2`, matching AC's
separate `0x03D2` handler rather than the `0x03D1` `Handle_NULL` slot.

The exhaustive opcode-literal cross-reference has 282 exact immediate matches:

| Opcode | Hits | Opcode | Hits | Opcode | Hits | Opcode | Hits |
| --- | ---: | --- | ---: | --- | ---: | --- | ---: |
| `0x012E` | 9 | `0x012F` | 15 | `0x0130` | 30 | `0x0131` | 76 |
| `0x0132` | 9 | `0x0133` | 9 | `0x0138` | 40 | `0x0139` | 11 |
| `0x013A` | 16 | `0x013B` | 7 | `0x014D` | 7 | `0x01E2` | 5 |
| `0x01F0` | 15 | `0x02A6` | 5 | `0x0330` | 7 | `0x03D0` | 4 |
| `0x03D1` | 3 | `0x03F8` | 6 | `0x0462` | 1 | `0x048E` | 2 |
| `0x04BE` | 1 | `0x04BF` | 4 |  |  |  |  |

Exact send and receiver-registration/unregistration uses are accounted for in
opcode rows above. Other immediate matches were classified by operand role and
call target, not accepted as packet evidence: `0x00633C43–0x00633E52` are
sequential static-table IDs passed with DBC destination pointers in
`StaticDBLoadAll`; `0x0046A142` and `0x0046C5E0–0x0046D5BF` pass values to assert
helpers; `0x00741EF0` and `0x0074216D` are object-update callback IDs; player,
friend, chat and combat-log contexts pass values to local event/script helpers
such as `0x005216F0`, `0x0076ED20`, `0x0076F070` and `0x0081B530`; arithmetic and
compare operands are stack sizes, object offsets/strides or local selector IDs;
remaining allocator, property and diagnostic arguments were followed to their
callee rather than treated as sends. The four `0x03D0` hits are the vehicle
helper's unused fifth argument, allocator type tag, stack-frame size and
structure offset; all three `0x03D1` hits are local state-setter arguments.
Name-based `0x03D0` candidates (`TSGrowableArray_SpellCastTargetPoint` and
`SpellPut/GetCastTargets`) are target helpers used by the `0x012E`, `0x0131` and
`0x0132` message paths, not `0x03D0` endpoints; caller references were traced
from `SendCast` and spell handlers. These cached cross-references are navigation
evidence, not proof by themselves; see
`.upstream/native-12340/opcode-literal-crossrefs.tsv`,
`native-message-handler-map.tsv`, and `opcode-function-name-candidates.tsv`.
Native static code does not establish packet captures, client EOF/trailing-byte
policy, or universal absence of indirect endpoints. Any new concrete endpoint
evidence reopens these catalog dispositions.

## Tests and limits

The 31 fixture files contain 60 independent body literals. `tests/spec_030.rs`
has 21 public tests (including its property test), including independently specified read
and write bytes, exact lengths, all strict prefixes for representative bodies,
trailing-byte rejection, variable-tail prefix classifications, each individual
object/item/location/string selector bit, selector-2 acceptance and exact
round-trip preservation for cast and pet-cast requests, constructor mismatch
errors, raw-bit preservation, maximum count and count-feasibility
checks, and arbitrary-input properties for every admitted decoder. Tests use
production public codec paths. Round trips supplement fixtures, not replace
them. Fuzz target infrastructure and smoke command are not available; no fuzz
assurance is claimed. Static native evidence does not establish native EOF
policy or complete client/server interoperability.
