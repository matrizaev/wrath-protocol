# SPEC-028: Combat control and duels

Status: implemented; independent review pending.

Target: unmodified WoW 3.3.5a Windows 386 build 12340. This spec owns 24
world-opcode rows. All admitted directions have typed complete-body codecs;
there are no catalog-only dispositions or unresolved layout blockers.

## Scope and wire contracts

Scalars are little-endian. Packed GUIDs use mask plus selected low-to-high
nonzero octets; decoders accept selected-zero octets and writers emit canonical
packed forms. Full GUID fields are eight little-endian bytes. All raw IDs,
flags, event/reason/type bytes, and unknown scalar bits are preserved; codec
success asserts wire shape only, not gameplay eligibility or authorization.

| Opcode | Direction / body | Wire size / conditions |
| --- | --- | --- |
| `0x013C` `SMSG_AI_REACTION` | full GUID, raw reaction `u32` | 12 |
| `0x0141` `CMSG_ATTACKSWING` | full target GUID | 8 |
| `0x0142` `CMSG_ATTACKSTOP` | empty | 0 |
| `0x0143` `SMSG_ATTACKSTART` | full attacker GUID, full victim GUID | 16 |
| `0x0144` `SMSG_ATTACKSTOP` | packed attacker GUID, packed victim GUID, raw `u32` | 6–22 |
| `0x0145` `SMSG_ATTACKSWING_NOTINRANGE` | empty | 0 |
| `0x0146` `SMSG_ATTACKSWING_BADFACING` | empty | 0 |
| `0x0148` `SMSG_ATTACKSWING_DEADTARGET` | empty | 0 |
| `0x0149` `SMSG_ATTACKSWING_CANT_ATTACK` | empty | 0 |
| `0x014A` `SMSG_ATTACKERSTATEUPDATE` | hit-info `u32`; two packed GUIDs; total damage and overkill `u32`; record count `u8`; that many 12-byte records (`school_mask u32`, exact `f32` bits, raw damage `u32`); conditionals below | 24–5196; maximum count 255 |
| `0x014E` `SMSG_CANCEL_COMBAT` | empty | 0 |
| `0x0167` `SMSG_DUEL_REQUESTED` | full arbiter GUID, full initiator GUID | 16 |
| `0x0168` `SMSG_DUEL_OUTOFBOUNDS` | empty | 0 |
| `0x0169` `SMSG_DUEL_INBOUNDS` | empty | 0 |
| `0x016A` `SMSG_DUEL_COMPLETE` | raw completion byte | 1 |
| `0x016B` `SMSG_DUEL_WINNER` | raw reason byte; opponent and initiator names as NUL-terminated byte strings | minimum 3; bounded by input and checked output size |
| `0x016C` `CMSG_DUEL_ACCEPTED` | full arbiter GUID | 8 |
| `0x016D` `CMSG_DUEL_CANCELLED` | full arbiter GUID | 8 |
| `0x01FC` `SMSG_ENVIRONMENTAL_DAMAGE_LOG` | packed victim GUID; raw type byte; amount, resisted, absorbed `u32` | 14–22 |
| `0x0254` `SMSG_ZONE_UNDER_ATTACK` | raw area ID `u32` | 4 |
| `0x0260` `SMSG_PROCRESIST` | full caster GUID, full target GUID, spell ID `u32`, raw format byte | 21 |
| `0x0298` `SMSG_RESET_RANGED_COMBAT_TIMER` | native-only raw `u32` | 4 |
| `0x02B7` `SMSG_DUEL_COUNTDOWN` | raw countdown `u32` | 4 |
| `0x02BD` `SMSG_DURABILITY_DAMAGE_DEATH` | empty | 0 |

`SMSG_ATTACKERSTATEUPDATE` conditional rules: absorb array of `count` `u32`s
when `(hit_info & 0x60) != 0`; resist array of `count` `u32`s when
`(hit_info & 0x180) != 0`; victim-state byte and two raw `u32`s always follow
records/arrays; blocked amount `u32` when `hit_info & 0x2000`; rage-gain `u32`
when `hit_info & 0x0080_0000`; and a 48-byte opaque tail when `hit_info & 1`
(`u32`, ten exact `f32` bit patterns, `u32`). Each selected array has one
entry per damage record, including zero-valued entries. `UNK19` (`0x0008_0000`)
is preserved as a raw flag but has no branch in the native reader. No catalog
membership, damage, timing, or name policy is imposed.

Every complete decoder rejects truncation and trailing bytes. Counts and
conditional sizes are checked against remaining input before allocation or
iteration; attacker-state count is wire-bounded by `u8`, and size arithmetic is
checked. Duel strings remain byte strings, not UTF-8. Packed GUID re-encoding
may canonicalize selected-zero octets. Public APIs expose exact body lengths;
encode failures return typed errors without exposing partial output.

## Evidence and decisions

Mandatory sources: matrizaev `wow_messages` revision
`c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore revision
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native target identity is SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; Binana
profile revision `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`. Native addresses and
retained extraction provenance are indexed in the
[fixture dossier](../../tests/fixtures/spec_028/README.md) and local ignored
[cache README](../../.upstream/native-12340/README.md#spec-028-retained-review).

Reviewed per-row declarations, matching AzerothCore body paths, native handler
or sender functions, comparison results, and decisions are in the dossier's
[contract table](../../tests/fixtures/spec_028/README.md#reviewed-row-contracts).
Important reconciliations:

- Native `OnUnitCombatEvent` (`0x00756800`), table-dispatched at `0x0075682D`,
  enters `0x014A` branch `0x007568A1` and calls
  `ATTACKROUNDINFO__Unpack` (`0x00755630`). The unpacker reads flags, two packed
  GUIDs, damage totals, `u8` count, 12-byte records, independently selected
  count-sized absorb/resist arrays, victim state, two `u32`s, block/rage
  conditionals, and the `UNK1` tail. Under `UNK1`, native code attempts ten
  float reads followed by a trailer, matching the ten float words declared by
  pinned wowm and emitted by AzerothCore `Unit::SendAttackStateUpdate`. Native
  `CDataStore` readers (`0x0047B290`, `0x0047B3C0`, `0x0047B440`) bounds-check
  individual reads but do not return failure status to the unpacker; the
  destination structure was zero-initialized. This read sequence corroborates
  the tail shape, but ignored read failures do not establish strict EOF
  validity. The two source oracles agree on ten float words, which define the
  strict body contract. Native code has no `UNK19` payload branch;
  preserve that bit without a branch. `HitInfoFlags` preserves all bits while
  modeling observed selectors.
- For `0x01FC`, AzerothCore writes a full GUID, and wow_messages declares a full
  GUID plus `amount, absorb, resist`; native `OnUnitCombatEvent` reads a packed
  GUID and `amount, resisted, absorbed`. Use packed GUID and native/AC scalar
  order. This is a recorded oracle divergence, not two-source agreement.
- `0x0148` and `0x0149` both dispatch to native `OnUnitCombatEvent` branch
  `0x00756A41`, which reads no payload fields. Pinned wow_messages declares both
  empty; AzerothCore emits empty packets, though its `0x0149` sender has no
  callsite in that checkout. Pinned TrinityCore 3.3.5 revision
  `92127cd6252edb96fbfa36540db0eba17d0031fa` has an exercised empty
  `0x0149` sender (`Player.cpp::SendAttackSwingCantAttack` →
  `AttackSwingCantAttack::Write`). Earlier attribution of branch `0x00756A5D`
  to `0x0149` was wrong: `0x00756819` routes that branch only for `0x01FC`
  `SMSG_ENVIRONMENTAL_DAMAGE_LOG`. Contract remains empty, now supported by
  native no-read branch plus source writers; see corrected oracle entry.
- `0x0298` has no matching wow_messages body declaration or AzerothCore body
  path. Native registration `0x0081029A` points to
  `OnResetRangedCombatTimer` (`0x008071C0–0x00807395`); entry calls
  `CDataStore::ReadU32` (`0x0047B3C0`) into the value later used by the timer
  routine. Native handler does not check read success or finish/validate the
  data store; contract admits its one evidenced `u32`, not malformed-input or
  trailing-byte behavior. This native-only body is admitted; catalog status
  alone did not establish it.
- `CMSG_ATTACKSWING` and both client duel responses serialize full GUIDs in
  native client functions. `CMSG_ATTACKSTOP` is empty in native sender and
  AzerothCore handler. These request directions are not inferred only from
  opcode names.

## Implementation and independent tests

Public codecs live under `src/world/messages/combat_control/` with shared
checked `Reader`/`Writer`, existing `Guid`, `F32Bits`, and `WireCString` types;
no feature-local byte engine, dependency, generator, runtime/session layer, or
application adapter was added. Client-originated message `OPCODE` constants use
`u32`, matching the native client-header width; server-originated constants use
`u16`. A compile-time-width regression covers all 24 direction-specific
constants. Opcode metadata now marks all 24 rows implemented; `0x0298` retains
its catalog evidence class while its codec status is implemented.

[`tests/fixtures/spec_028/native-cases.md`](../../tests/fixtures/spec_028/native-cases.md)
records every literal file exactly once, stable operation IDs, exact lengths,
fields/branches, source provenance, and test names. All 33 valid bodies have
independent literal reads and separately constructed writer comparisons, plus
encoded-length checks; all nonempty literals receive every strict-prefix and
trailing-byte test. Attacker-state literals independently select absorb bits
`0x20`/`0x40`, resist bits `0x80`/`0x100`, block `0x2000`, and rage `0x00800000`,
each with exact read/write bytes. Tests also cover all opcode values/directions,
winner terminators, 255 attacker-state records, conditional mismatches, arbitrary
input, and structured raw-bit round trips. Every public `encoded_body_len`
returns `Result<usize, CombatControlError>` per shared API contract; fixed-size
layouts return `Ok(length)`. Fixtures are synthetic expectations, not packet
captures.

## Completion record

`cargo +nightly fmt --all --check`, all-target/all-feature Clippy, all-feature
tests/doctests, warning-denied rustdoc, architecture tests, and `make check` all
passed locally. Hosted CI and fuzz smoke assurance are unavailable; this spec
does not claim either. Research artifacts stay under ignored
`.upstream/native-12340/`; upstream references remain unmodified.
