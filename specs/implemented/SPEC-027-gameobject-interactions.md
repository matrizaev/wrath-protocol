# SPEC-027: Gameobject interactions and notifications

Status: implemented and archived; local gates pass. Independent review remains
pending; this handoff marks implementation ready for review, not approved.
Evidence is recorded below and in the
[fixture/source dossier](../../tests/fixtures/spec_027/README.md).

Prerequisite: [SPEC-026](SPEC-026-object-update-and-destruction.md).
SPEC-027 owns 11 world opcode slots: ten admitted wire bodies and one reviewed
catalog-only/nonblocking row.

## Scope and disposition

| Opcode | Message | Direction | Final disposition |
| --- | --- | --- | --- |
| `0x0014` | `CMSG_CREATEGAMEOBJECT` | C→S | Reviewed catalog-only / nonblocking; no guessed body |
| `0x0032` | `SMSG_DESTRUCTIBLE_BUILDING_DAMAGE` | S→C | Implemented |
| `0x00B1` | `CMSG_GAMEOBJ_USE` | C→S | Implemented |
| `0x00B3` | `SMSG_GAMEOBJECT_CUSTOM_ANIM` | S→C | Implemented |
| `0x00B4` | `CMSG_AREATRIGGER` | C→S | Implemented |
| `0x01DF` | `SMSG_GAMEOBJECT_PAGETEXT` | S→C | Implemented |
| `0x0215` | `SMSG_GAMEOBJECT_DESPAWN_ANIM` | S→C | Implemented |
| `0x0278` | `SMSG_PLAY_OBJECT_SOUND` | S→C | Implemented |
| `0x02A7` | `SMSG_GAMEOBJECT_RESET_STATE` | S→C | Implemented; native-reviewed |
| `0x02B8` | `SMSG_AREA_TRIGGER_MESSAGE` | S→C | Implemented |
| `0x0481` | `CMSG_GAMEOBJ_REPORT_USE` | C→S | Implemented |

The `0x0014` disposition is bounded to unmodified build-12340 client behavior;
it is not an empty-payload codec, proof of universal nonexistence, or a
restriction on custom servers. Evidence and limitations are in the dossier.
Reopen on concrete sender, receiver, body, or capture evidence.

## Wire contract

- `Guid` is an opaque raw `u64`; full GUIDs use exactly eight little-endian
  bytes. Do not substitute packed GUIDs.
- `CMSG_GAMEOBJ_USE` (`0x00B1`) and `CMSG_GAMEOBJ_REPORT_USE` (`0x0481`) each
  contain one full GUID: 8 bytes.
- `SMSG_GAMEOBJECT_CUSTOM_ANIM` (`0x00B3`) contains full GUID then raw
  little-endian `u32 animation_id`: 12 bytes. Public API uses lossless
  `GameObjectAnimationId` newtype.
- `CMSG_AREATRIGGER` (`0x00B4`) contains raw little-endian `u32 trigger_id`:
  4 bytes. Public API uses lossless `AreaTriggerId` newtype.
- `SMSG_GAMEOBJECT_PAGETEXT` (`0x01DF`),
  `SMSG_GAMEOBJECT_DESPAWN_ANIM` (`0x0215`), and
  `SMSG_GAMEOBJECT_RESET_STATE` (`0x02A7`) each contain one full GUID: 8 bytes.
- `SMSG_PLAY_OBJECT_SOUND` (`0x0278`) contains raw little-endian `u32
  sound_id`, then full GUID: 12 bytes. Public API uses lossless `ObjectSoundId`
  newtype.
- `SMSG_DESTRUCTIBLE_BUILDING_DAMAGE` (`0x0032`) contains packed `building`,
  `attacker`, and `player` GUIDs, followed by signed little-endian wire
  `i32 change` and raw little-endian `u32 spell_id`. A packed GUID is one mask
  byte followed by each selected GUID octet in ascending octet order. Each
  occupies 1–9
  bytes; body length is 11–35 bytes. Decoding accepts selected zero octets;
  encoding emits canonical packed GUIDs. Preserve every signed wire `change`
  value and all `spell_id` bits; public API uses lossless `SpellId` newtype,
  with no gameplay-range restriction.
- `SMSG_AREA_TRIGGER_MESSAGE` (`0x02B8`) contains a little-endian `u32 count`
  including its required final NUL, followed by exactly `count` bytes. Count
  is at least one; body length is `4 + count`. Preserve raw content bytes,
  including interior NUL and non-UTF-8 bytes. No arbitrary codec text cap.
  Decoder verifies declared span against input before allocation, requires final
  NUL, and rejects trailing bytes.

All ten admitted body codecs have exact-slice decoders and owned encoders.
Each message exposes `try_new` with flat fields in wire order and
`encoded_body_len() -> Result<usize, GameObjectError>`; fixed-size forms use
the same fallible observation as variable-size bodies. Distinct
`GameObjectAnimationId`, `AreaTriggerId`, `ObjectSoundId`, and `SpellId` newtypes
preserve every `u32` value without cross-namespace mixing. Damage bits remain
representable.
Codecs do not apply spawn, range, ownership, lock/key, DBC, destructible-state,
text-encoding, or authorization policy.

## Evidence and source decisions

Mandatory pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` and
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. The native image is
build-12340 Windows 386, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

The [dossier](../../tests/fixtures/spec_027/README.md) records exact declarations,
manual/generated codec paths, AzerothCore readers/writers and helper semantics,
native registration/sender/reader paths, comparison decisions, independent
fixture IDs, and the bounded `0x0014` exclusion. Native cache artifacts are
reproducible from `.upstream/native-12340/cache-spec-027-evidence.py`; cached
static code/data is evidence for review, not proof by itself.

Material source differences:

- No matching wow_messages declaration/codec exists for `0x0032`. AzerothCore
  `GameObject::ModifyHealth` accepts signed `int32 change` and writes its
  negation's 32-bit representation followed by `uint32 spellId`. Thus its API
  argument is not emitted verbatim; codec models signed wire `change`, without
  converting it to the method argument. Native `BuildingDamageHandler` compares
  the first scalar as signed and negates it on one branch. Preserve all signed
  wire values without assigning branch labels beyond observed control flow.
  AzerothCore's
  `8+8+8+4+4` packet reservation is capacity, not fixed body size.
- The `0x02A7` wow_messages declaration and generated codec are Vanilla-only;
  AzerothCore has no body writer in the reviewed server paths. Native build-12340
  registration and `GameObjectResetStateHandler` prove a Wrath S→C receiver that
  reads one full GUID. Do not claim an AzerothCore writer or two-source body
  agreement.
- The generated `0x02B8` Rust reader accepts body sizes only through 8004 and
  converts message bytes to UTF-8 `String`. The pinned legacy helper also has
  allocation/terminator behavior not suitable as our boundary validator.
  AzerothCore's single-line sender shape agrees with the count-plus-final-NUL
  declaration, but `WorldSession::SendAreaTriggerMessage` passes each
  newline-bounded `line.data()` (`char const*`) to `ByteBuffer.h:228–230`, not
  its exact `std::string_view` overload. For input `A\nB`, first packet count is
  2 but C-string serialization writes `A 0A 42 00`; counted span ends in LF and
  `42 00` remain outside count. This is an AC sender defect, not an alternate
  layout. Regression `S027-02B8-SC-AC-MULTILINE-MISMATCH-READ` verifies only
  local final-NUL rejection, not native acceptance/rejection. Native shared
  receiver consumes exactly count bytes and does not explicitly validate final
  NUL or compare handler cursor to packet end; outer-dispatch EOF behavior
  remains unknown. Local codec uses shared checked `WireSizedNul`, raw bytes,
  final-NUL validation, exact body boundary, and no inherited 8000-byte cap.
- Native initialized dispatch-table extraction resolves shared handler
  `0x00526530` cases: `0x0278 -> 0x00526852`, `0x02B8 -> 0x005268E7`.
  Case instructions and exact table bytes are retained under ignored native
  cache. Native read behavior agrees with reviewed source field order.

## Architecture, errors, and tests

Production owner: `src/world/messages/gameobject/mod.rs`; family error:
`src/world/messages/gameobject/error/mod.rs`. The codecs reuse shared `Reader`,
`Writer`, `Guid`, and `WireSizedNul`; no new dependency or local byte engine.

`GameObjectError` retains shared read, write, and primitive error sources.
`decode_body` failures do not mutate caller state; encoders construct owned
buffers and expose no partial output. Packed-damage size arithmetic is checked.
Sized-NUL decode validates count feasibility before allocation. No reader/writer
progress contract is exposed because each method operates on a complete slice
or returns an owned body.

Public integration tests: `tests/spec_027.rs` (21 tests). The dossier indexes 35
independent valid literal fixtures, including positive and negative signed
building changes, zero-ID animation/trigger/sound cases, and Guid(0)/Guid(u64::MAX)
full-GUID bodies for every admitted message carrying a full GUID. Tests cover
read/write expectations, successful decode encode/length/redecode checks for
all valid literals, exact sizes, all strict prefixes, trailing bytes, malformed
counted-NUL inputs (including the
source-derived AzerothCore multiline mismatch witness), canonical packed-GUID
output, signed `i32` extremes and both signs, raw `u32` boundaries, the
8000-byte area message, distinct ID-newtype APIs
(`gameobject_id_newtypes_keep_distinct_namespaces_and_all_u32_bits`), and
proptests. Fixture data is synthetic, not native capture. Arbitrary-input tests
are not fuzz assurance;
repository fuzz infrastructure remains unavailable.

Focused local result: `cargo test --test spec_027` and
`cargo clippy --test spec_027 --all-features -- -D warnings` pass. Final local
gates pass: nightly fmt check, all-target/all-feature Clippy, all-feature tests
and doctests, warning-denied rustdoc, architecture tests, and `make check`.
No package features are declared; `cargo test --no-default-features` also
passes, so no separate feature matrix applies. Hosted CI and fuzz smoke
infrastructure are unavailable. This ready-for-review handoff does not claim
review approval or hosted results. Status is tracked in
[`docs/bootstrap.md`](../../docs/bootstrap.md) and [PLAN.md](../PLAN.md).
