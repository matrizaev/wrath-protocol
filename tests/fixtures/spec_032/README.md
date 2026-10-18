# SPEC-032 provisional SPEC-070 non-melee damage fixtures

All literals are independently authored from the recorded field table. They
are synthetic message bodies, not captures, and omit opcode/frame headers. This
is one selected SPEC-070 row; full parent SPEC-032 remains unimplemented.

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

## Evidence and contract

Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`; native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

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
`Unit::SendSpellNonMeleeDamageLog`, `Entities/Unit/Unit.cpp:6740–6774`, writes
the same base but leaves debug float writes commented while deriving the
extension flag from HitInfo; native read behavior controls the disputed tail.
See [SPEC-070 native dossier](../../docs/evidence/spec-070-native-review.md).

Ten table-driven literal cases in four public tests in `tests/spec_032.rs`
cover every combination of the three known `HitInfo` groups, extension-zero
suppression, raw values, every representative truncation point, trailing bytes,
constructor invariants, and arbitrary inputs. No fuzz target or smoke command exists; no fuzz assurance is
claimed.
