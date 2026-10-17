# SPEC-028 native/source cases and fixture IDs

Owner: [SPEC-028](../../../specs/implemented/SPEC-028-combat-control-and-duels.md).
Target: unmodified WoW 3.3.5a Windows 386 build 12340. Pinned references:
`wow_messages` `c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, native client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, Binana
`722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.

Every accepted `.hex` is a synthetic literal, not a capture. Every nonempty
accepted literal has distinct operation IDs ending `READ`, `WRITE`, `LENGTH`,
`PREFIX`, and `TRAIL`; each empty-body literal omits `PREFIX` because it has no
strict-prefix input. Prefix/trailing tests use the production decoder. The one
malformed body has a `READ` error ID and no accepted write/length operation.
All filenames appear once in this inventory.

| Fixture ID expansion | File | Bytes | Independent expected fields / error | Evidence and public tests |
| --- | --- | ---: | --- | --- |
| `S028-013C-SC-AI-REACTION-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ai_reaction.hex` | 12 | full GUID `0x1122334455667788`; reaction `0xA1B2C3D4` | Native `OnUnitReaction` (`0x00716B10`); `independent_literals_cover_every_spec_028_body_and_native_branches`, `independently_expected_fields_preserve_raw_values_and_conditional_presence`, `every_independent_literal_matches_reported_body_length`, boundary matrix |
| `S028-0141-CS-ATTACK-SWING-FULL-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attack_swing.hex` | 8 | full target GUID `0x0102030405060708` | Native `CGPlayer_C__MeleeModeEnter` (`0x006E2610`); `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-0142-CS-ATTACK-STOP-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `attack_stop_request.hex` | 0 | empty body | Native `CGUnit_C__StopAttack` (`0x007559E0`); AC `HandleAttackStopOpcode`; literal and boundary matrices |
| `S028-0143-SC-ATTACK-START-DISTINCT-GUIDS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attack_start.hex` | 16 | attacker `0x0102030405060708`; victim `0x8877665544332211` | Native shared `OnUnitCombatEvent`; `independently_expected_fields_preserve_raw_values_and_conditional_presence`; literal and boundary matrices |
| `S028-0144-SC-ATTACK-STOP-PACKED-GUIDS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attack_stop.hex` | 9 | packed attacker `0x0100000000000001`; packed victim `0x200`; final raw `u32` `0xA1B2C3D4` | Native shared `OnUnitCombatEvent`; AC `SAttackStop::Write`; `independently_expected_fields_preserve_raw_values_and_conditional_presence`; literal and boundary matrices |
| `S028-0145-SC-NOT-IN-RANGE-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `attack_notinrange.hex` | 0 | empty body | Native shared handler returns without fields; AC empty sender; literal and boundary matrices |
| `S028-0146-SC-BAD-FACING-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `attack_badfacing.hex` | 0 | empty body | Native shared handler returns without fields; AC empty sender; literal and boundary matrices |
| `S028-0148-SC-DEAD-TARGET-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `attack_deadtarget.hex` | 0 | empty body | Native shared `OnUnitCombatEvent` table branch `0x00756A41` reads no body; AC empty sender; literal and boundary matrices |
| `S028-0149-SC-CANT-ATTACK-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `attack_cantattack.hex` | 0 | empty body; no alternate fields | AC empty sender; exercised pinned TrinityCore empty writer; native shared table branch `0x00756A41` reads no body. `ORACLE-028-CANT-ATTACK`; literal and boundary matrices |
| `S028-014A-SC-ATTACKER-STATE-BASE-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_base.hex` | 57 | flags 0; attacker `0x0102030405060708`; target `0x8000000000000000`; total `0x11223344`; overkill `0x55667788`; count 2; records `(school 0x01020304, f32 bits 0x3F800000, damage 0xAABBCCDD)` and `(school 0x0A0B0C0D, f32 bits 0x7FC01234, damage 0x10203040)`; no arrays | Native `OnUnitCombatEvent`; AC exercised array layout. `independently_expected_fields_preserve_raw_values_and_conditional_presence`, literal, length and boundary matrices |
| `S028-014A-SC-ATTACKER-STATE-ABSORB-RESIST-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_absorb_resist.hex` | 73 | flags `0x800001E0`; two records; absorb `[0,0xA1A2A3A4]`; resist `[0x55667788,0]`; selected zero elements remain present | Native per-record array branches; `independently_expected_fields_preserve_raw_values_and_conditional_presence`, literal, length and boundary matrices |
| `S028-014A-SC-ATTACKER-STATE-BLOCK-RAGE-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_block_rage.hex` | 44 | flags `0x00802000`; one record with negative-zero float bits `0x80000000`; present block `0`; present rage `0xFFFFFFFF` | Native block/rage selectors; zero-valued present-field regression; `independently_expected_fields_preserve_raw_values_and_conditional_presence`, literal, length and boundary matrices |
| `S028-014A-SC-ATTACKER-STATE-ABSORB-BIT-20-ONLY-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_absorb_0x20.hex` | 42 | only selector bit `0x20`; one record and absorb `[0xA1B2C3D4]`; no resist/block/rage/tail | Native any-bit absorb predicate `(flags & 0x60) != 0`; `attacker_state_individual_selector_bits_have_exact_read_write_cases` |
| `S028-014A-SC-ATTACKER-STATE-ABSORB-BIT-40-ONLY-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_absorb_0x40.hex` | 42 | only selector bit `0x40`; one record and absorb `[0xA1B2C3D4]`; no resist/block/rage/tail | Native any-bit absorb predicate `(flags & 0x60) != 0`; `attacker_state_individual_selector_bits_have_exact_read_write_cases` |
| `S028-014A-SC-ATTACKER-STATE-RESIST-BIT-80-ONLY-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_resist_0x80.hex` | 42 | only selector bit `0x80`; one record and resist `[0xA1B2C3D4]`; no absorb/block/rage/tail | Native any-bit resist predicate `(flags & 0x180) != 0`; `attacker_state_individual_selector_bits_have_exact_read_write_cases` |
| `S028-014A-SC-ATTACKER-STATE-RESIST-BIT-100-ONLY-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_resist_0x100.hex` | 42 | only selector bit `0x100`; one record and resist `[0xA1B2C3D4]`; no absorb/block/rage/tail | Native any-bit resist predicate `(flags & 0x180) != 0`; `attacker_state_individual_selector_bits_have_exact_read_write_cases` |
| `S028-014A-SC-ATTACKER-STATE-BLOCK-ONLY-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_block_only.hex` | 42 | only selector bit `0x2000`; one record and block `0xA1B2C3D4`; no absorb/resist/rage/tail | Native block predicate; `attacker_state_individual_selector_bits_have_exact_read_write_cases` |
| `S028-014A-SC-ATTACKER-STATE-RAGE-ONLY-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_rage_only.hex` | 42 | only selector bit `0x00800000`; one record and rage `0xA1B2C3D4`; no absorb/resist/block/tail | Native rage predicate; `attacker_state_individual_selector_bits_have_exact_read_write_cases` |
| `S028-014A-SC-ATTACKER-STATE-UNKNOWN-TAIL-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `attacker_state_unknown_tail.hex` | 72 | flags `1`; zero damage records; 48-byte source-defined tail; exact NaN, negative-zero, raw `u32`, and trailer bits including trailer `0xDEADBEEF` | wowm and AC writer declare/emit ten float words; native reads ten float words plus trailer but ignores read failures. `independently_expected_fields_preserve_raw_values_and_conditional_presence`, literal, length and boundary matrices |
| `S028-014E-SC-CANCEL-COMBAT-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `cancel_combat.hex` | 0 | empty body | Native `OnCancelCombat` (`0x006E2210`); AC empty sender; literal and boundary matrices |
| `S028-0167-SC-DUEL-REQUESTED-DISTINCT-GUIDS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `duel_requested.hex` | 16 | arbiter `0x0102030405060708`; initiator `0x1122334455667788` | Native `OnDuelRequested` (`0x005CFCD0`); AC `Spell::EffectDuel`; `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-0168-SC-DUEL-OUT-OF-BOUNDS-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `duel_outofbounds.hex` | 0 | empty body | Native `OnDuelOutOfBounds` (`0x005CF910`); literal and boundary matrices |
| `S028-0169-SC-DUEL-IN-BOUNDS-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `duel_inbounds.hex` | 0 | empty body | Native `OnDuelInBounds` (`0x005CF930`); literal and boundary matrices |
| `S028-016A-SC-DUEL-COMPLETE-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `duel_complete.hex` | 1 | completion byte `0xFF`, not normalized to `bool` | Native `OnDuelComplete` (`0x005CFA90`) branches zero/nonzero; `independently_expected_fields_preserve_raw_values_and_conditional_presence`; literal and boundary matrices |
| `S028-016B-SC-DUEL-WINNER-RAW-NAMES-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `duel_winner.hex` | 12 | reason `0xFE`; opponent bytes `Rogue`; initiator bytes `Mage`; each has terminal NUL | Native `OnDuelWinner` (`0x005CFB20`); `duel_names_reject_missing_terminators_and_interior_nuls`, `independently_expected_fields_preserve_raw_values_and_conditional_presence`; literal and boundary matrices |
| `S028-016B-SC-DUEL-WINNER-MISSING-SECOND-TERMINATOR-READ` | `duel_winner_missing_terminator.hex` | 4 | `00 41 00 42`; first name terminated, second is truncated at body end; decoder error | Named malformed regression `duel_names_reject_missing_terminators_and_interior_nuls`; native/source-derived invalid input, not an accepted body |
| `S028-016C-CS-DUEL-ACCEPTED-FULL-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `duel_accepted.hex` | 8 | full arbiter GUID `0x8877665544332211` | Native `CGDuelInfo__AcceptDuel` (`0x005CFBD0`); AC `HandleDuelAcceptedOpcode`; `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-016D-CS-DUEL-CANCELLED-FULL-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `duel_cancelled.hex` | 8 | full arbiter GUID `0x1122334455667788` | Native `CGDuelInfo__CancelDuel` (`0x005CFC50`); AC `HandleDuelCancelledOpcode`; `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-01FC-SC-ENVIRONMENTAL-DAMAGE-PACKED-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `environmental_damage.hex` | 16 | packed victim GUID `0x120034`; type `0xFE`; amount `0x11223344`; resisted `0x55667788`; absorbed `0x99AABBCC` | Native shared `OnUnitCombatEvent`; exact expected order overrides wowm field order; `independently_expected_fields_preserve_raw_values_and_conditional_presence`; literal and boundary matrices |
| `S028-0254-SC-ZONE-UNDER-ATTACK-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `zone_under_attack.hex` | 4 | raw area `0xDEADBEEF` | Native `CGChat__OnZoneUnderAttack` (`0x0050C3C0`); `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-0260-SC-PROC-RESIST-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `proc_resist.hex` | 21 | caster `0x0102030405060708`; target `0x8877665544332211`; spell ID `0xAABBCCDD`; format `0xFE` | Native `ProcResistHandler` (`0x00750D40`); `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-0298-SC-RESET-RANGED-TIMER-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `reset_ranged_timer.hex` | 4 | raw `u32` `0x89ABCDEF` | Native-only `OnResetRangedCombatTimer` (`0x008071C0`); `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-02B7-SC-DUEL-COUNTDOWN-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `duel_countdown.hex` | 4 | raw countdown `3000` | Native `OnDuelCountdown` (`0x005CFA50`); AC sender stores milliseconds; no conversion; `remaining_independent_literals_have_explicit_field_expectations`; literal and boundary matrices |
| `S028-02BD-SC-DURABILITY-DEATH-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `durability_damage_death.hex` | 0 | empty body | Native `CGChat__OnDurabilityDamageDeath` (`0x0050C810`); AC `DurabilityDamageDeath`; literal and boundary matrices |

The constructor-specific local invariant ID
`S028-016B-SC-DUEL-WINNER-INTERIOR-NUL-CONSTRUCTOR` checks that
`WireCString::try_from_bytes(b"bad\0name")` rejects interior NUL; it is a
value-construction check, not a packet fixture. The attacker-state structured
property generates raw `u32` flags and float words, selected arrays, and record
counts 0–8; maximum count 255 and conditional-presence mismatches are explicit
named cases in `attacker_state_constructor_protects_counts_and_conditional_branches`.

The native static evidence is independently reproducible from cached inputs:
`python3 .upstream/native-12340/cache-spec-028-evidence.py`. Extracted function
windows and candidate queries are ignored research artifacts; this tracked
inventory records reviewed conclusions and limitations. No packet capture,
client execution, or fuzz assurance is claimed.
