# SPEC-033 provisional SPEC-070 initial-spells fixtures

These independent synthetic bodies omit opcode/frame headers and are not
captures. They cover the one selected SPEC-070 row; full SPEC-033 remains
unimplemented.

| Fixture ID | File | Shape | Bytes |
| --- | --- | --- | ---: |
| `S033-012A-SC-INITIAL-SPELLS-EMPTY` | `initial-spells-empty.hex` | zero initial spells, zero cooldowns; raw leading byte | 5 |
| `S033-012A-SC-INITIAL-SPELLS-ONE-EACH` | `initial-spells-one-each.hex` | one record in each list; high category-cooldown bit retained | 27 |
| `S033-012A-SC-INITIAL-SPELLS-TWO-SPELLS` | `initial-spells-two-no-cooldowns.hex` | two distinct spell records, no cooldowns | 17 |
| `S033-012A-SC-INITIAL-SPELLS-TWO-COOLDOWNS` | `initial-spells-no-spells-two-cooldowns.hex` | no spells, two distinct cooldown records | 37 |

## Evidence and contract

Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`; native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

Native `OnInitialSpells` (`0x006DF050..0x006DF19D`) reads raw u8, u16 spell
count and six-byte `{u32 spell, u16 unknown}` records, then u16 cooldown count
and sixteen-byte `{u32 spell, u16 item, u16 category, u32 cooldown, u32
category_cooldown}` records. It consumes the raw counts and retains the high
category-cooldown bit in the wire word; native masking is application behavior.
The pinned wowm declaration and Wrath codec agree on widths and order. The
codec's fixed body bound follows both u16 counts: `5 + 6 * spell_count + 16 *
cooldown_count` (maximum `1,441,775` bytes).

AzerothCore `Player::SendInitialSpells`, `Entities/Player/Player.cpp:2789–2888`,
writes this field order. Its cooldown count is initialized from map size before
filtering entries in the writer loop; that operational count/emission mismatch
is not copied as wire validity. The codec reads exactly the declared number of
records and validates each counted region against remaining bytes before
allocation/iteration.

Four public fixture cases in `tests/spec_033.rs` assert all fields, exact writes,
lengths, every strict prefix, trailing-byte rejection and arbitrary-input
round-trips. Named tests cover infeasible counts before allocation and both u16
count maxima / maximum-plus-one constructor boundaries. No fuzz target or
smoke command exists; no fuzz assurance is claimed.
