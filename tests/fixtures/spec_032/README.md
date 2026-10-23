# SPEC-032 combat, spell, and threat-log fixtures

All literals are independently authored synthetic message bodies, not
captures, and omit opcode/frame headers. `0x0250` remains provisional under
SPEC-070. Every SPEC-032 row now has an implemented body contract or reviewed
catalog-only disposition. See [review dossier](../../../docs/evidence/spec-032-review.md)
and [archived spec](../../../specs/implemented/SPEC-032-combat-spell-and-threat-logs.md).

| Fixture ID | File | Extension selector / HitInfo | Bytes |
| --- | --- | --- | ---: |
| `S032-0250-SC-NONMELEE-EXTENSION-ZERO` | `non-melee-no-extension.hex` | `extend_flag=00`, `HitInfo=25`; no debug tail despite bits | 36 |
| `S032-0250-SC-NONMELEE-EXTENSION-EMPTY` | `non-melee-extension-empty.hex` | `extend_flag=FE`, `HitInfo=00`; present empty debug branch | 36 |
| `S032-0250-SC-NONMELEE-UNKNOWN-HITINFO` | `non-melee-extension-unknown-hit-info.hex` | `extend_flag=FE`, unknown bit `80000000`; raw bit retained, no inferred fields | 36 |
| `S032-0250-SC-NONMELEE-CRITICAL` | `non-melee-extension-crit.hex` | `extend_flag=FE`, bit `01`; two raw f32 words | 44 |
| `S032-0250-SC-NONMELEE-HIT` | `non-melee-extension-hit.hex` | `extend_flag=FE`, bit `04`; two raw f32 words | 44 |
| `S032-0250-SC-NONMELEE-CRITICAL-HIT` | `non-melee-extension-crit-hit.hex` | `extend_flag=FE`, bits `01|04`; four raw f32 words | 52 |
| `S032-0250-SC-NONMELEE-ATTACK-TABLE` | `non-melee-extension-attack.hex` | `extend_flag=FE`, bit `20`; six raw f32 words | 60 |
| `S032-0250-SC-NONMELEE-CRITICAL-ATTACK-TABLE` | `non-melee-extension-crit-attack.hex` | `extend_flag=FE`, bits `01|20`; eight raw f32 words | 68 |
| `S032-0250-SC-NONMELEE-HIT-ATTACK-TABLE` | `non-melee-extension-hit-attack.hex` | `extend_flag=FE`, bits `04|20`; eight raw f32 words | 68 |
| `S032-0250-SC-NONMELEE-ALL-DEBUG` | `non-melee-extension-all.hex` | `extend_flag=FE`, bits `01|04|20`; ten raw f32 words | 76 |
| `S032-0150-SC-SPELL-HEAL-RAW-OCTETS` | `spell-heal-log.hex` | Packed GUIDs, four raw u32 fields, noncanonical critical and unknown octets | 24 |
| `S032-0151-SC-SPELL-ENERGIZE` | `spell-energize-log.hex` | Packed GUIDs, raw power-type and amount words | 18 |
| `S032-0483-SC-THREAT-UPDATE-MULTI` | `threat-update.hex` | Two records, high GUID octets, distinct threat words | 19 |
| `S032-0483-SC-THREAT-UPDATE-ZERO` | `threat-update-empty.hex` | Zero records with packed unit GUID | 5 |
| `S032-0482-SC-HIGHEST-THREAT-UPDATE-MULTI` | `highest-threat-update.hex` | Owner/new victim plus two records | 22 |
| `S032-0482-SC-HIGHEST-THREAT-UPDATE-ZERO` | `highest-threat-update-empty.hex` | Zero records with owner and victim GUIDs | 6 |
| `S032-0484-SC-THREAT-REMOVE-HIGH-GUIDS` | `threat-remove.hex` | Two packed high-GUID values | 6 |
| `S032-0485-SC-THREAT-CLEAR-HIGH-GUID` | `threat-clear.hex` | One packed high-GUID value | 3 |
| `S032-01D7-SC-ENCHANTMENT-NATIVE` | `enchantment-log.hex` | Packed GUIDs and raw item/spell IDs; native omits candidate bool | 14 |
| `S032-01F5-SC-PARTY-KILL-FULL-GUIDS` | `party-kill-log.hex` | Two full u64 GUIDs with asymmetric octets | 16 |
| `S032-024F-SC-SPELL-DAMAGE-SHIELD` | `spell-damage-shield.hex` | Full GUIDs; distinct raw u32 fields and unknown school bits | 32 |
| `S032-032F-SC-SPELL-INSTAKILL` | `spell-instakill-log.hex` | Full caster/target GUIDs and spell | 20 |
| `S032-0263-SC-SPELL-OR-DAMAGE-IMMUNE` | `spell-or-damage-immune.hex` | Full GUIDs, u32 spell, and u8 debug selector | 21 |
| `S032-024B-SC-SPELL-LOG-MISS-MULTI` | `spell-log-miss-multi.hex` | Two targets, raw miss selectors | 35 |
| `S032-024B-SC-SPELL-LOG-MISS-DEBUG` | `spell-log-miss-debug.hex` | Debug selector adds raw f32 pair per target | 34 |
| `S032-024B-SC-SPELL-LOG-MISS-ZERO` | `spell-log-miss-empty.hex` | Nonzero debug selector with zero targets | 17 |
| `S032-024C-SC-SPELL-LOG-EXECUTE` | `spell-log-execute.hex` | Multiple effect layouts, nested target counts, raw unknown selector | 108 |
| `S032-024C-SC-SPELL-EXECUTE-CREATE-ITEM2` | `spell-log-execute-create-item2.hex` | Effect 157 selects one raw u32 item value for one target | 21 |
| `S032-024C-SC-SPELL-EXECUTE-NATIVE-PAYLOAD-ROUTES` | `spell-log-execute-native-payload-routes.hex` | Effects 62, 59, and 101 select power-drain-shaped, raw-u32, and feed-pet-u32 payloads | 55 |
| `S032-024C-SC-SPELL-EXECUTE-NATIVE-GUID-ROUTES` | `spell-log-execute-native-guid-routes.hex` | Fourteen additional native selectors each carry one packed GUID target | 149 |
| `S032-024C-SC-SPELL-EXECUTE-ZERO-COUNT` | `spell-log-execute-empty.hex` | Signed outer effect count is zero | 9 |
| `S032-024C-SC-SPELL-EXECUTE-ZERO-TARGETS` | `spell-log-execute-zero-targets.hex` | Known effect with zero target count | 17 |
| `S032-024E-SC-PERIODIC-AURA-LOG` | `periodic-aura-log.hex` | Damage/heal/power/leech conditional records and unknown aura selector | 86 |
| `S032-0261-SC-COMBAT-EVENT-FAILED` | `combat-event-failed.hex` | Two packed GUIDs and raw u32 from native read sequence | 15 |
| `S032-0262-SC-DISPEL-FAILED` | `dispel-failed.hex` | Full GUIDs and two u32 values through remainder boundary | 24 |
| `S032-027B-SC-SPELL-DISPEL-LOG` | `spell-dispel-log.hex` | Counted 5-byte records, raw method values | 23 |
| `S032-027B-SC-SPELL-DISPEL-LOG-ZERO` | `spell-dispel-log-empty.hex` | Valid zero-record count | 11 |
| `S032-027C-SC-DAMAGE-CALC-LOG` | `damage-calc-log.hex` | Full GUIDs, NUL-terminated text, selector and float bits | 45 |
| `S032-027C-SC-DAMAGE-CALC-MAX-TEXT` | `damage-calc-log-max-text.hex` | Maximum 29 text bytes plus NUL in native 30-byte buffer | 70 |
| `S032-027C-SC-DAMAGE-CALC-CAPACITY-OVERFLOW` | `damage-calc-log-capacity-overflow.hex` | 30 non-NUL text bytes exhaust native buffer; later selector/float fields are unreachable and decode rejects | 71 |
| `S032-027C-SC-DAMAGE-CALC-NEGATIVE-COUNT` | `damage-calc-log-negative-count.hex` | Signed count `-1` selects zero entries; raw word retained | 28 |
| `S032-027C-SC-DAMAGE-CALC-ZERO-COUNT` | `damage-calc-log-zero-count.hex` | Signed count zero selects no entries | 28 |
| `S032-0333-SC-SPELL-STEAL-LOG` | `spell-steal-log.hex` | Counted 5-byte records, raw action values | 37 |
| `S032-0333-SC-SPELL-STEAL-LOG-ZERO` | `spell-steal-log-empty.hex` | Valid zero-record count | 11 |
| `S032-024C-SC-SPELL-EXECUTE-NEGATIVE-COUNT` | `spell-log-execute-negative-count.hex` | Signed outer count `-1` selects no logs and is preserved | 10 |
| `S032-024C-SC-SPELL-EXECUTE-NEGATIVE-TARGET-COUNT` | `spell-log-execute-negative-target-count.hex` | Signed known-effect target count `-1` selects no values | 18 |
| `S032-024E-SC-PERIODIC-AURA-NEGATIVE-COUNT` | `periodic-aura-negative-count.hex` | Signed aura count `-1` selects no records and is preserved | 12 |
| `S032-024E-SC-PERIODIC-AURA-ZERO-COUNT` | `periodic-aura-zero-count.hex` | Signed aura count zero selects no records | 10 |
| `S032-0514-SC-COMBAT-LOG-MULTIPLE` | `combat-log-multiple.hex` | Two records: typed `0x0151` payload and unknown no-payload opcode | 40 |
| `S032-0514-SC-COMBAT-LOG-MULTIPLE-ZERO` | `combat-log-multiple-empty.hex` | Zero records; raw header word retained | 8 |
| `S032-0514-SC-COMBAT-LOG-14F` | `combat-log-14f.hex` | Inner `0x014F` packed-GUID/count layout | 23 |
| `S032-0514-SC-COMBAT-LOG-14F-ZERO` | `combat-log-14f-empty.hex` | Inner `0x014F` zero-entry count | 11 |
| `S032-0514-SC-DEFAULT-DISPATCH` | `combat-log-default-selector.hex` | In-table `0x024D` dispatch slot consumes no nested payload | 16 |

## Effect-157 `CREATE_ITEM2` regression

Fixture `S032-024C-SC-SPELL-EXECUTE-CREATE-ITEM2` is a synthetic build-12340
S→C body, not a capture. It encodes zero caster GUID, spell `0x11223344`, one
effect record, selector 157, target count 1, and raw item word `0xA1B2C3D4`:

```text
00 44 33 22 11 01 00 00 00 9D 00 00 00 01 00 00 00 D4 C3 B2 A1
```

Expected body length: 21 bytes. Public regression tests read this literal,
independently construct its message for writing/length checks, reject every
strict prefix, and verify selector 157 cannot be constructed as no-payload.

## Native spell-execute route regressions

Fixture `S032-024C-SC-SPELL-EXECUTE-NATIVE-PAYLOAD-ROUTES` is a synthetic
build-12340 S→C body, not a capture. It encodes effects 62 (`POWER_BURN`), 59
(`OPEN_LOCK_ITEM` selector, raw u32), and 101 (`FEED_PET`, item-entry u32).
Native dispatch assigns effect 62 same payload route as effect 8, and routes 59
and 101 to one-u32 readers. The `FEED_PET` width also agrees with AzerothCore's
active `ExecuteLogEffectDestroyItem` path; the pinned wow_messages declaration
instead models effects 59 and 101 as packed GUIDs. Read/write, length, strict
prefix, and typed-constructor checks use this literal. Fixture
`S032-024C-SC-SPELL-EXECUTE-NATIVE-GUID-ROUTES` independently covers the other
GUID-only selectors in native dispatch table, including every summon-slot and
resurrection selector. Its 14 records prove selector-to-layout mapping without
relying on round trips alone.

## Evidence and contract

Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`; native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Row decisions and evidence limits are in the [review dossier](../../../docs/evidence/spec-032-review.md).

Native receiver `OnSpellNonMeleeDamageLog`
(`0x006D3C10..0x006D3C22`) invokes shared body reader
`0x006D3840..0x006D3C0F`. It reads two packed GUIDs, then spell/damage/overkill
u32s, school u8, absorb/resist u32s, periodic/unused u8s, blocked/HitInfo u32s,
and extension u8. Native reads debug floats only when extension is nonzero:
HitInfo bits `0x01` and `0x04` each add two f32 words; bit `0x20` adds six.
Unknown HitInfo and extension flag bits remain preserved and add no inferred bytes.

Pinned wow_messages defines only the 32-byte fixed suffix and decodes
`periodic_log` as bool plus `school`/`HitInfo` wrappers; its Wrath Rust codec
`wow_world_messages/src/world/wrath/smsg_spellnonmeleedamagelog.rs` stops after
`extend_flag`. The codec keeps all these as raw octets/masks and implements the
native optional groups (`ORACLE-032-NONMELEE-LOG-EXTENSION`). AzerothCore
`Unit::SendSpellNonMeleeDamageLog`, `Entities/Unit/Unit.cpp:6740–6785`, writes
the same base but leaves debug float writes commented while deriving the
extension flag from HitInfo; native read behavior controls the disputed tail.
See [SPEC-070 native dossier](../../../docs/evidence/spec-070-native-review.md).

The reviewed `0x0514` wrapper at `0x006D4110` reads signed i32 record count,
raw u32 header word, then per record raw u32 word, full u32 inner opcode, and
payload from the shared `CDataStore` cursor. The computed wrapping subtraction
is passed to parser/event helpers but does not bound their fixed-width reads.
Native dispatch special-cases `0x014F`, `0x0150`, `0x0151`, and `0x024B`; the
byte table at `0x006D4218` maps the `0x024C..0x0333` range to five jump targets.
Only `0x024C`, `0x024E`, `0x0250`, `0x027B`, and `0x0333` select table parsers;
all other table values use default no-payload. The wrapper returns after its
signed count loop without checking cursor-at-end. `decode_body_prefix` exposes
consumption; `decode_body` rejects trailing bytes as a complete-body contract.
No captured packet, server writer, network framing, or native EOF policy is
claimed. Cached instruction windows and all 232 table entries are reproducible
with `.upstream/native-12340/cache-spec-032-evidence.py`.

For native-only `0x027C`, `OnDamageCalcLog` at `0x006D3F10` reads two full
u64 GUIDs, two raw u32 words, a signed count, then entries of bounded text,
selector u32, and two f32 words. `GetString` at `0x0047B480` receives a 30-byte
destination capacity including NUL, so valid content is at most 29 bytes. If
capacity is exhausted without NUL, native advances its cursor to `size + 1` and
later fields cannot be read; the codec returns `MissingTerminator` instead of
preserving an unreachable raw byte. Fixtures cover exact maximum valid text and
30 non-NUL bytes that overflow the native buffer. The decoder exposes a prefix
API because native returns after count-driven reads; full-body decoding rejects
trailing bytes. No matching pinned source writer or layout exists, so the
contract is native-client receive behavior, not server-production proof.

For provisional `0x0250`, ten literal cases cover all known `HitInfo` group
combinations and extension-zero suppression. Other fixtures cover zero, signed,
and maximum-count behavior; all observed `0x0514` routes; counted spell effects
including effect 157 `CREATE_ITEM2` and native effect routes 59/62/101; aura
selectors, raw selectors, and threat lists. `tests/spec_032.rs` has 57 tests,
including truncation at every byte of representative layouts and arbitrary-input
properties for every decoder. No fuzz target or smoke command exists; no fuzz
assurance is claimed.
