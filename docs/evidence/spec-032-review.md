# SPEC-032 evidence and contract review

Status: **all row contracts resolved; implementation and local completion gates pass**.
This dossier records per-row source comparison, native applicability, selected
wire contract, and evidence limits. It does not treat source handler availability
as native validity or claim server production where no writer exists.

## Pinned evidence

- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`
- Native build 12340 SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`
- Native `.text` listing SHA-256:
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`

Repair review reran `python3 .upstream/native-12340/cache-spec-032-evidence.py`,
which invoked the native extractor for all 24 opcode names in focused and
exhaustive-literal modes (48 reports), including handler, function-name,
focused-reference, and correlated send-call indexes. It rechecked all 235
exhaustive literal hits against the row review and native paths below. The cache
checksum command `sha256sum -c .upstream/native-12340/SHA256SUMS` passed.

All wow_messages paths below are relative to
`.upstream/wow_messages/wow_message_parser/wowm/`; AzerothCore paths are
relative to `.upstream/azerothcore-wotlk/`. Catalog direction and `STATUS_NEVER`
come from AzerothCore `src/server/game/Server/Protocol/Opcodes.h` and
`Opcodes.cpp`; handler registration status is not a wire-validity rule.

Cached native artifacts are ignored under `.upstream/native-12340/spec-032/`.
Regenerate reports and instruction windows with
`python3 .upstream/native-12340/cache-spec-032-evidence.py`. The script verifies
both pinned cached-image and disassembly hashes. Reports/indexes are navigation
aids; conclusions below cite reviewed instruction paths. Static analysis does
not prove packet captures, server emission, network frame boundaries, or EOF
policy beyond the explicit code paths described.

## Row dispositions and exact source comparisons

| Opcode | Selected contract and evidence | Pinned source comparison and decision |
| --- | --- | --- |
| `0x0150` `SMSG_SPELLHEALLOG` | Codec implemented. Native `OnSpellHealLog` `0x006D3DD0..0x006D3DE2` routes to fixed body reader; raw octets remain raw. | wow_messages `world/spell/smsg_spellheallog.wowm:23–35`; AzerothCore `src/server/game/Entities/Unit/Unit.cpp:8388` (`Unit::SendHealSpellLog`). Field order/width agrees. Fixture `S032-0150-SC-SPELL-HEAL-RAW-OCTETS`. |
| `0x0151` `SMSG_SPELLENERGIZELOG` | Codec implemented. Native `OnSpellEnergizeLog` `0x006D3EF0..0x006D3F02`; power and amount remain raw u32. | wow_messages `world/spell/smsg_spellenergizelog.wowm:11–19`; AzerothCore `Unit.cpp:8418` (`Unit::SendEnergizeSpellLog`). Field order agrees. Fixture `S032-0151-SC-SPELL-ENERGIZE`. |
| `0x01D6` `SMSG_RESISTLOG` | Reviewed catalog-only, nonblocking; no Wrath body codec. | wow_messages `world/combat/smsg_resistlog.wowm:1–14` is tagged Vanilla `1.12`, says `TODO CORRECT_LAYOUT`, and cites only a comment. No native direct handler or batch route and no AzerothCore sender found. This is not evidence for an empty body. |
| `0x01D7` `SMSG_ENCHANTMENTLOG` | Codec implemented. Native `EnchantmentLogHandler` `0x00751050..0x0075111C` reads packed GUIDs and two u32 values; no affiliation byte. | wow_messages Wrath declaration `world/item/smsg_enchantmentlog.wowm:15–25` includes a candidate bool. AzerothCore `src/server/game/Server/Packets/ItemPackets.h:190–202` plus `ItemPackets.cpp:115–121` writes packed target/caster GUIDs and item/enchant IDs, no bool. Native controls; fixture `S032-01D7-SC-ENCHANTMENT-NATIVE`. |
| `0x01F5` `SMSG_PARTYKILLLOG` | Codec implemented. Native `PartyKillLogHandler` `0x00750C90..0x00750D38` reads two full GUIDs. | wow_messages `world/social/smsg_partykilllog.wowm:3–8`; AzerothCore `src/server/game/Entities/Unit/Unit.cpp:14020`. Full-GUID pair agrees. Fixture `S032-01F5-SC-PARTY-KILL-FULL-GUIDS`. |
| `0x024B` `SMSG_SPELLLOGMISS` | Codec implemented. Native `OnSpellMissLog` `0x006D3200..0x006D3214` delegates to `SpellLogMissBody` `0x006D3090..0x006D31FD`. Target count is tested unsigned; a nonzero debug selector adds two f32 words per target. | wow_messages `world/spell/smsg_spelllogmiss.wowm:8–17`; AzerothCore `src/server/game/Entities/Unit/Unit.cpp:6899` (`Unit::SendSpellMiss`). Fixtures cover multiple targets and debug floats. |
| `0x024C` `SMSG_SPELLLOGEXECUTE` | Codec implemented. Native `OnSpellExecuteLog` `0x006D3730..0x006D3744` delegates to `SpellLogBody` `0x006D3220..0x006D364A`. Outer effect count and each effect target count use signed `<= 0` loop exits; raw signed counts are retained. `effect - 8` indexes dispatch bytes at `0x006D368C` through `0x95`. Routes: slot 0 effects 8/62 (packed GUID + two u32 + f32), slot 1 effects 18/113 (packed GUID), slot 2 effect 19 (packed GUID + u32), slot 3 effects 24/59/157 (u32), slot 4 effects 28/50/56/76/81/83/104–107 (packed GUID), slot 5 effect 33 (packed GUID), slot 6 effect 68 (packed GUID + u32), slot 7 effect 101 (u32), slot 8 effect 102 (packed GUID), slot 9 effect 111 (packed GUID + two u32); all others use no-payload default. | wow_messages `world/spell/smsg_spelllogexecute.wowm:606–642` conflicts for effects 59/101 (declares packed GUID) and omits effect 62. AzerothCore `SpellEffects.cpp:1431–1466` routes power burn through `ExecuteLogEffectTakeTargetPower` (`Spell.cpp:5109–5117`); active `EffectFeedPet` (`SpellEffects.cpp:4539–4545`) uses `ExecuteLogEffectDestroyItem` (`Spell.cpp:5152–5157`) for a u32 item entry. `EffectCreateRandomItem` (`SpellEffects.cpp:1834–1851`) has no active log writer, so no sender agreement is claimed for selector 59. Native evidence controls: 62 reuses power-drain layout; 59 is raw u32; 101 is feed-pet item u32. Effect 157's u32 route agrees with wow_messages; AzerothCore `EffectCreateItem2` logger remains TODO (`SpellEffects.cpp:1794–1832`). Fixtures `S032-024C-SC-SPELL-LOG-EXECUTE`, `S032-024C-SC-SPELL-EXECUTE-CREATE-ITEM2`, and `S032-024C-SC-SPELL-EXECUTE-NATIVE-PAYLOAD-ROUTES`, `S032-024C-SC-SPELL-EXECUTE-NATIVE-GUID-ROUTES`, plus zero/negative/max-count regressions. |
| `0x024E` `SMSG_PERIODICAURALOG` | Codec implemented; native dynamic registration at `0x007538FC..0x0075390B` maps `0x024E` to `PeriodicAuraLogHandler` `0x00753710..0x00753723`, which calls `PeriodicAuraLogInternal` `0x007531F0..0x00753697`. Aura count uses signed `<= 0` loop behavior. | wow_messages `world/spell/smsg_periodicauralog.wowm:1–9`; AzerothCore `src/server/game/Entities/Unit/Unit.cpp:6844` (`Unit::SendPeriodicAuraLog`). Four known aura payload shapes agree; unknown selectors remain raw/no-payload per native table. Fixture `S032-024E-SC-PERIODIC-AURA-LOG`, plus negative-count regression. |
| `0x024F` `SMSG_SPELLDAMAGESHIELD` | Codec implemented. Native `OnSpellDamageShield` `0x006D3750..0x006D3839` reads full GUIDs and fixed raw words. | wow_messages Wrath declaration `world/spell/smsg_spelldamageshield.wowm:20–29`; AzerothCore `src/server/game/Entities/Unit/Unit.cpp:2173` (`Unit::SendSpellDamageShieldLog`). Fixture `S032-024F-SC-SPELL-DAMAGE-SHIELD`. |
| `0x0250` `SMSG_SPELLNONMELEEDAMAGELOG` | Native `OnSpellNonMeleeDamageLog` `0x006D3C10..0x006D3C22` delegates to `0x006D3840..0x006D3C0F`; nonzero extension reads independent `HitInfo` groups `0x01`, `0x04`, and `0x20`, establishing S→C direction and conditional body layout. Captures and EOF policy remain unproven. | wow_messages `world/spell/smsg_spellnonmeleedamagelog.wowm:21–40` stops after extension byte. AzerothCore `src/server/game/Entities/Unit/Unit.cpp:6740–6785` leaves debug float writes commented. No provisional exception applies; see [SPEC-070 dossier](spec-070-native-review.md) and `ORACLE-032-NONMELEE-LOG-EXTENSION`. Ten fixtures cover observed group combinations. |
| `0x0261` `SMSG_COMBAT_EVENT_FAILED` | Native-only fixed codec. Registration at `0x00756C78` maps opcode to `OnUnitCombatEvent` `0x00756800..0x00756BA3`; its `0x0261` branch reads two packed GUIDs and one u32. The field remains raw. | Opcode exists in both catalogs, but no wow_messages body or AzerothCore writer was found. Native reader directly establishes the receive-side structure; no field semantics or server-production claim. Fixture `S032-0261-SC-COMBAT-EVENT-FAILED`. |
| `0x0262` `SMSG_DISPEL_FAILED` | Codec implemented. Native `DispelFailedHandler` `0x00750EA0..0x0075104A` reads two full GUIDs and the first u32. Native code does not establish remainder/EOF behavior. | wow_messages `world/spell/smsg_dispel_failed.wowm:3–13`; AzerothCore `src/server/game/Spells/SpellEffects.cpp:2610–2671` and `5655` writes the triggering spell ID followed by failed aura IDs. Codec models whole-u32 remainder and requires the native-read first word. Fixture `S032-0262-SC-DISPEL-FAILED`. |
| `0x0263` `SMSG_SPELLORDAMAGE_IMMUNE` | Codec implemented. Native `OnSpellOrDamageImmuneHandler` `0x006CE3D0..0x006CE466` reads full GUIDs, u32 spell ID, and raw u8 selector. | wow_messages `world/spell/smsg_spellordamage_immune.wowm:3–9`; AzerothCore `src/server/game/Entities/Unit/Unit.cpp:6923`. Native resolves GUID-width/layout; fixture `S032-0263-SC-SPELL-OR-DAMAGE-IMMUNE`. |
| `0x027B` `SMSG_SPELLDISPELLOG` | Codec implemented. Native `OnSpellDispelLog` `0x006CE3B0..0x006CE3C9` shares `0x006CE2B0..0x006CE3AF`; unsigned count and repeated five-byte records. | wow_messages `world/spell/smsg_spelldispellog.wowm:10–18`; AzerothCore `src/server/game/Spells/SpellEffects.cpp:2671` success-list writer. Raw octets and zero count retained. Fixtures `S032-027B-SC-SPELL-DISPEL-LOG[-ZERO]`. |
| `0x027C` `SMSG_DAMAGE_CALC_LOG` | Native-only diagnostic codec; raw semantics. Registration at `0x006E8BDD` maps to `OnDamageCalcLog` `0x006D3F10..0x006D4106`. Reads two full u64 GUIDs, two raw u32 words, signed entry count; each entry reads bounded text, selector u32, two f32 words. | No matching wow_messages body or AzerothCore writer exists at pinned revisions; opcode catalog entries alone are not body evidence. The native receive path is complete enough to define this client-side parser contract, so row is admitted native-only; no server-emission claim. `GetString` `0x0047B480..0x0047B55D` receives capacity 30 including NUL, so content maximum is 29 bytes. If capacity is exhausted without NUL, native moves its cursor to `size + 1` and later fields cannot be read; codec returns `MissingTerminator` rather than constructing an entry. Exact instruction window is cached at `.upstream/native-12340/spec-038/native-paths/CDataStore-ReadCString.asm`; native image identity is recorded above. Fixtures `S032-027C-SC-DAMAGE-CALC-*`; no source agreement is claimed. |
| `0x032F` `SMSG_SPELLINSTAKILLLOG` | Codec implemented. Native `OnSpellInstakillLog` `0x006CE260..0x006CE2B0` reads full GUIDs and spell ID. | wow_messages `world/spell/smsg_spellinstakilllog.wowm:8–15`; AzerothCore inline writer `src/server/game/Spells/SpellEffects.cpp:290` (no separately named send function). Fixture `S032-032F-SC-SPELL-INSTAKILL`. |
| `0x0333` `SMSG_SPELLSTEALLOG` | Codec implemented. Native batch table routes `0x0333` to shared parser `0x006CE2B0..0x006CE3AF`; unsigned count and repeated five-byte records. | wow_messages `world/spell/smsg_spellsteallog.wowm:15–23`; AzerothCore `src/server/game/Spells/SpellEffects.cpp:5701` success-list writer. Raw selector/count preserved. Fixtures `S032-0333-SC-SPELL-STEAL-LOG[-ZERO]`. |
| `0x03AA` `SMSG_SPELL_CHANCE_PROC_LOG` | Reviewed catalog-only, nonblocking; no body codec. | No native direct registration or `0x0514` table route, no wow_messages body, and no AzerothCore sender found. Catalog slot is not evidence for empty body. |
| `0x0404` `SMSG_SPELL_CHANCE_RESIST_PUSHBACK` | Reviewed catalog-only, nonblocking; no body codec. | No native direct registration or `0x0514` table route, no wow_messages body, and no AzerothCore sender found. Nearby spell-function literals are unrelated masks/values, not receiver evidence. |
| `0x0482` `SMSG_HIGHEST_THREAT_UPDATE` | Codec implemented. Native `OnUnitThreatUpdate` `0x00741C90..0x00741CF1` delegates to unsigned-count parser `CGUnit_C__UpdateThreat` `0x007417A0..0x007419BB`. | wow_messages `world/threat/smsg_highest_threat_update.wowm:8–16`; AzerothCore `src/server/game/Combat/ThreatManager.cpp:873`. Fixture `S032-0482-SC-HIGHEST-THREAT-UPDATE-MULTI`. |
| `0x0483` `SMSG_THREAT_UPDATE` | Codec implemented; shares native unsigned-count parser with `0x0482`. | wow_messages `world/threat/smsg_threat_update.wowm:1–8`; AzerothCore `ThreatManager.cpp:873`. Fixture `S032-0483-SC-THREAT-UPDATE-MULTI`. |
| `0x0484` `SMSG_THREAT_REMOVE` | Codec implemented. Native `OnUnitThreatRemove` `0x00737B20..0x00737B97`; two packed GUIDs for unit and removed victim. | wow_messages `world/threat/smsg_threat_remove.wowm:1–8`; AzerothCore `ThreatManager.cpp:865`. Fixture `S032-0484-SC-THREAT-REMOVE-HIGH-GUIDS`. |
| `0x0485` `SMSG_THREAT_CLEAR` | Codec implemented. Native `OnUnitThreatClear` `0x00734B00..0x00734B43`; one packed GUID. | wow_messages `world/threat/smsg_threat_clear.wowm:1–5`; AzerothCore `ThreatManager.cpp:858`. Fixture `S032-0485-SC-THREAT-CLEAR-HIGH-GUID`. |
| `0x0514` `SMSG_SEND_ALL_COMBAT_LOG` | Native-only batch codec implemented. Registration instructions `0x006E8EC1..0x006E8ED2` push handler `0x006D4110` and opcode `0x0514`. The wrapper reads signed i32 record count, raw u32 header word, then per record raw u32 word and full u32 inner opcode. | No matching wow_messages body or AzerothCore sender exists at pinned revisions. Native direct reader makes this an admitted receive-side message; source gap does not justify empty-body/catalog-only classification. Raw words retain no invented semantics. |

## Spell-execute native dispatch correction

The effect table at `0x006D368C` is indexed by `effect - 8`; jump-table targets at `0x006D3660` reveal ten payload routes and slot 10's no-payload default. In addition to the effect-157 correction, review found three selector mismatches in the pinned wow_messages declaration and original codec: effect 62 (`POWER_BURN`) uses slot 0, same packed-GUID/u32/u32/f32 layout as effect 8; effect 59 (`OPEN_LOCK_ITEM`) uses slot 3's u32 reader, not a packed GUID; effect 101 (`FEED_PET`) uses slot 7's u32 reader, not a packed GUID. The complete selector mapping and helper shapes are recorded in the `0x024C` row above. Effects 59 and 101 therefore cannot be treated as packed-GUID records; effect 62 cannot be treated as no-payload.

Pinned wowm `world/spell/smsg_spelllogexecute.wowm:606–642` conflicts on effects 59 and 101 and omits effect 62. AzerothCore `EffectPowerBurn` calls the same target-power logger as `EffectPowerDrain`; active `EffectFeedPet` calls its u32 destroy-item logger. Its `EffectCreateRandomItem` path has no active log writer, so no server payload claim is made for selector 59. Native build-12340 table and reader paths control. The selector-157 route remains u32 and agrees with wow_messages; AzerothCore's `EffectCreateItem2` logger is TODO. Independent fixture `S032-024C-SC-SPELL-EXECUTE-NATIVE-PAYLOAD-ROUTES` tests exact bytes for 62/59/101; `S032-024C-SC-SPELL-EXECUTE-NATIVE-GUID-ROUTES` covers the remaining GUID-only selectors; `S032-024C-SC-SPELL-EXECUTE-CREATE-ITEM2` independently checks selector 157, read/write/length, and every strict prefix.

## Direct native registrations and body paths

All 24 owned catalog rows are server-to-client (`S→C`). The client image is
receive-side evidence only; its handler registrations do not establish server
production. The focused native reports and full instruction paths give these
registration sites (direct `ClientServices::SetMessageHandler` calls unless
marked dynamic). The pinned cross-reference inventory at
`.upstream/native-12340/opcode-literal-crossrefs.tsv` contains 235 instruction
hits across these 24 opcode values; only references with reviewed dispatch or
registration context below are treated as protocol evidence. Remaining immediate
hits are not promoted from numeric coincidence. The inventory is a navigation
artifact, not proof by itself; conclusions below cite reviewed instruction
paths.

| Opcode | Registration evidence | Body path reviewed |
| --- | --- | --- |
| `0x0150` | `0x006E8B4F` | `OnSpellHealLog` `0x006D3DD0..0x006D3DE2` |
| `0x0151` | `0x006E8B63` | `OnSpellEnergizeLog` `0x006D3EF0..0x006D3F02` |
| `0x01D7` | `0x0075391B` | `EnchantmentLogHandler` `0x00751050..0x0075111C` |
| `0x01F5` | `0x0075392B` | `PartyKillLogHandler` `0x00750C90..0x00750D38` |
| `0x024B` | `0x006E8B0B` | `OnSpellMissLog` → `SpellLogMissBody` `0x006D3090..0x006D31FD` |
| `0x024C` | `0x006E8AFA` | `OnSpellExecuteLog` → `SpellLogBody` `0x006D3220..0x006D364A` |
| `0x024E` | dynamic `0x007538FC..0x0075390B` | `PeriodicAuraLogHandler` → `PeriodicAuraLogInternal` `0x007531F0..0x00753697` |
| `0x024F` | `0x006E8B1C` | `OnSpellDamageShield` `0x006D3750..0x006D3839` |
| `0x0250` | `0x006E8B3E` | `OnSpellNonMeleeDamageLog` → `0x006D3840..0x006D3C0F` |
| `0x0261` | `0x00756C78` | `OnUnitCombatEvent` `0x00756800..0x00756BA3` |
| `0x0262` | `0x0075394B` | `DispelFailedHandler` `0x00750EA0..0x0075104A` |
| `0x0263` | `0x006E8BB8` | `OnSpellOrDamageImmuneHandler` `0x006CE3D0..0x006CE466` |
| `0x027B` | `0x006E8B74` | `OnSpellDispelLog` → shared list parser `0x006CE2B0..0x006CE3AF` |
| `0x027C` | `0x006E8BDD` | `OnDamageCalcLog` `0x006D3F10..0x006D4106` |
| `0x032F` | `0x006E8B2D` | `OnSpellInstakillLog` `0x006CE260..0x006CE2B0` |
| `0x0333` | `0x006E8B85` | `OnSpellDispelLog` → shared list parser `0x006CE2B0..0x006CE3AF` |
| `0x0482` | `0x007429D9` | `OnUnitThreatUpdate` → `CGUnit_C__UpdateThreat` `0x007417A0..0x007419BB` |
| `0x0483` | `0x007429EC` | same shared threat parser |
| `0x0484` | `0x007429FC` | `OnUnitThreatRemove` `0x00737B20..0x00737B97` |
| `0x0485` | `0x00742A0C` | `OnUnitThreatClear` `0x00734B00..0x00734B43` |
| `0x0514` | `0x006E8ECD` | `ClientCombatLogMultiple` `0x006D4110..0x006D4203` |

The three reviewed catalog-only rows (`0x01D6`, `0x03AA`, `0x0404`) have no
registration in the direct handler scan and no `0x0514` selector route. The
complete static-immediate candidate sets were checked against the pinned
`.text` disassembly; this includes contextual review of every hit for those
three rows, not opcode-literal presence alone.

### Nonreceiver literal dispositions

- `0x01D6` has five hits. `0x00565A7A` is an icon-load failure argument in
  `CGUIMacros__LoadIcons` (`0x00565840`, error helper `0x0076E5A0`);
  `0x0063476B` is one value in `StaticDBLoadAll`'s adjacent `0x01D2..0x01D7`
  static-object registration sequence (`0x006337D0..0x0063478D`);
  `0x006AAF74` is a resource-cleanup diagnostic passed to `0x0076E5A0`
  (`0x006AAF40..0x006AAFA4`); `0x007122B2` is a meeting-stone failure-code
  argument on a false-return path (`0x00712270..0x007122C5`); and
  `0x0078126F` is an initialization-helper argument in `World__Initialize`
  (`0x00780F50`, through `0x0076E540`). None reaches a message registration,
  network send, or batch-dispatch path.
- `0x03AA` has two hits: `0x0046ABDE` is passed with neighboring `0x03A7`,
  `0x03A8`, `0x03AB`, and `0x03AC` identifiers to `0x008D02B0` in the
  `0x0046ABAD..0x0046AC1D` object-check path; `0x00936E07` is passed to
  `0x008CFFF0` in the `0x00936DFF..0x00936E1E` assertion/check path. Both are
  diagnostic/helper arguments, not packet routes.
- `0x0404` has 45 hits, all reviewed. Stack-frame allocations at
  `0x00402D53`, `0x004518C3`, `0x00458748`, `0x00564DB3`, `0x005EF043`,
  `0x005EF498`, `0x005F4B83`, `0x006085D3`, `0x007693B3`, `0x00816063`,
  `0x008C67B3`, `0x009334F3`, `0x00933643`, and `0x0098D4C3` use it as
  `sub $0x404, %esp`. Flag-mask operations occur at
  `0x0048358A`, `0x00483664`, `0x004973EF`, `0x004A3C16`, `0x004A3C88`,
  `0x004A4567`, `0x00623EF7`, `0x0062452A`, `0x007FCC77`, `0x007FD695`,
  `0x007FF4A5`, `0x008062AC`, `0x00806519`, `0x0080D379`, `0x0080F7EA`,
  `0x00892828`, `0x008928B4`, and `0x0096F8F3`. In particular,
  `Spell_C_CancelSpell` tests local parsed flags at `0x008062AC`; its send path
  uses opcode `0x012F` at `0x008062BB`, not `0x0404`, before
  `ClientServices::Send` at `0x008062FE`.
  The seven hits `0x004AF29E`, `0x004AF69E`, `0x004AF6B3`, `0x004AF6D2`,
  `0x004AF6E7`, `0x004B04B5`, and `0x004B04CA` are helper/object-slot keys
  while the `0x004AF290..0x004AF4D4` array builder and
  `0x004AF600..0x004AF79F` / `0x004B04B0..0x004B04D7` slot initializers
  construct local data; they do not register message handlers. Graphics-path
  arguments at `0x0069CECA` (`0x1601` also passed to an indirect graphics call)
  and `0x0069E3B5` (`CGxDeviceOpenGl__IXformSetProjection`) are unrelated.
  `0x008BEA75` and `0x008BEA7B` multiply indices by a stride; `0x00412921`
  and `0x00999818` are returned status/result constants. These hit classes
  account for all 45 references; no `0x0404` receive registration or send was
  found.

### Other high-signal literal correlations

- `0x01F5` has one `ClientServices::Send` function-level correlation:
  `Script_SetGuildInfoText` `0x005CB820..0x005CB8F5`. The literal at
  `0x005CB874` is an argument to formatting/helper call `0x007E1830`; the later
  send sequence constructs opcode `0x02FC` at `0x005CB88F` and reaches the send
  helper at `0x005CB8C5`. It is not a `0x01F5` send.
- `0x024C` has one protocol-context/name correlation at
  `Rain__RenderDropPackets` `0x0078A640`: `0x0078A643` is the function's
  `sub $0x24C, %esp` stack-frame allocation, not an opcode dispatch.
- `0x0404` has one `ClientServices::Send` function-level correlation; the
  `Spell_C_CancelSpell` path is disambiguated above and sends `0x012F`.

## Shared native reader helpers

Body handlers use the same `CDataStore` cursor helpers; these reviewed paths
anchor native primitive widths and cursor advances, not a promise that the
client's unchecked/error behavior is safe or should be copied:

- `GetU8` `0x0047B340..0x0047B36E` and `GetU16`
  `0x0047B380..0x0047B3B0` request one/two bytes through availability helper
  `0x0047B290..0x0047B2FD`; successful reads advance cursor by that width.
- `GetU32` `0x0047B3C0..0x0047B3EE`, `GetU64`
  `0x0047B400..0x0047B437`, and `GetFloat`
  `0x0047B440..0x0047B46E` request 4/8/4 bytes and advance by those widths.
- `GetPackedGuid` `0x0076DC20..0x0076DC7F` reads one mask byte, then one byte
  for each set mask bit in ascending bit order; absent bytes remain zero. It
  calls `GetU8` and the native 64-bit shift helper `0x0088B6C0`.
- `GetString` `0x0047B480..0x0047B55D` treats supplied capacity as destination
  width including NUL. At capacity exhaustion without NUL it moves the cursor to
  `size + 1` and clears the first destination byte; later body fields are
  unreachable. The damage-calc entry uses capacity 30 (29 content bytes).

## `0x0514` nested route and boundary contract

At `0x006D4110..0x006D4203`, the wrapper reads count and raw header word,
then each raw record word and full-width inner opcode. It computes wrapping
`header_word - record_word` and passes the result to nested parser/event helpers.
Reviewed input reads use the shared `CDataStore` cursor and fixed-size reader
helpers; the difference is not used as a byte bound or seek. Thus record extent
is the selected nested parser's actual cursor advance, not that subtraction.
The raw words remain preserved because their meanings are unknown.

The wrapper special-cases `0x014F`, `0x0150`, `0x0151`, and `0x024B`. For
`0x024C <= opcode <= 0x0333`, it indexes a 232-byte table at `0x006D4218` and
jumps through five targets at `0x006D4204`. Non-default payload routes are:

| Inner opcode(s) | Native target / parser | Codec disposition |
| --- | --- | --- |
| `0x024C` | `0x006D41D5` → `SpellLogBody` `0x006D3220` | typed `SmsgSpellLogExecute` |
| `0x024E` | `0x006D41BF` → `PeriodicAuraLogInternal` `0x007531F0` | typed `SmsgPeriodicAuraLog` |
| `0x0250` | `0x006D41CB` → `0x006D3840` | SPEC-070 provisional typed body |
| `0x027B`, `0x0333` | `0x006D41DD` → `0x006CE2B0` | typed shared five-byte-record layouts |

All other in-range selectors use default target `0x006D41E6` and consume no
nested bytes; out-of-range selectors also use no-payload default. The complete
232-entry byte map is retained in `spec-032/batch-selector-table.tsv`; each
route is exercised through production decoder paths, including default
in-range `0x024D`. `0x014F` is separately tested as packed GUIDs, raw u32/u8,
u32 count, and five-byte entries.

The outer loop returns after its signed count-driven iterations and does not
check cursor-at-end. Static code does not prove packet framing or network EOF
policy. `SmsgCombatLogMultiple::decode_body_prefix` reports consumed length;
`decode_body` rejects trailing bytes as a complete-body contract. Negative or
zero outer counts select no records and their raw signed value is preserved.

## Fixtures, tests, and limitations

Fixture IDs, exact bytes, lengths, and layouts are indexed in
[`tests/fixtures/spec_032/README.md`](../../tests/fixtures/spec_032/README.md).
Every fixture is an independent synthetic body, not a capture; no fixture
claims a production packet trace. Tests exercise exact bytes, every truncation
point of representative layouts, raw count/selector preservation, all known
conditional layouts, default dispatch, nested route coverage, trailing bytes,
count feasibility before allocation, and arbitrary input for every decoder.
Named regressions cover effect-157 `CREATE_ITEM2` payload,
unknown-selector default dispatch, wrapping difference not acting as a nested
byte limit, signed native loop counts, and the capped-string raw byte.

`make check` passes locally, including nightly formatting, all-target/all-feature
Clippy, all-feature tests/doctests, architecture tests, and warning-denied
rustdoc. The focused SPEC-032 suite has 57 passing tests. No decoder fuzz target
or reproducible fuzz smoke command exists; no fuzz assurance is claimed. Hosted
CI, packet captures, server production for native-only receive contracts, and
native network EOF policy are not established.
