# SPEC-018: Shared Wrath movement information

Status: unimplemented.

**Planning/evidence status:** native branch/layout review recorded; jump-angle
labels remain unknown and are modeled as ordered raw slots. Numeric order and
independent fixture/test obligations still block implementation.

Prerequisites: [SPEC-017](implemented/SPEC-017-queries-and-template-responses.md). Numeric implementation order still applies.

## Goal

Establish the shared movement structure before implementing player movement, update blocks, or vehicles.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Review the two physical masks separately: u32 movement flags followed by u16 extra movement flags, then u32 timestamp and four f32 position/orientation words. Combining masks in a Rust value must not hide their wire order or bit semantics.
- ON_TRANSPORT selects packed transport GUID, four position/orientation words, transport time and raw u8 seat; extra INTERPOLATED_MOVEMENT adds a second transport time only inside that transport block. Interpolation without ON_TRANSPORT adds no bytes.
- SWIMMING or FLYING or extra ALWAYS_ALLOW_PITCHING selects exactly one pitch word. All wire f32 words use `F32Bits`; preserve signed zero and NaN payloads without numeric policy. The falling-time word is always-present raw u32. FALLING selects z-speed, ordered raw f32 slots A/B, and XY-speed; native evidence does not assign A/B sine/cosine names. SPLINE_ELEVATION selects one additional f32 word.
- Native client `CGUnit_C__OnMoveEvent` calls shared reader `0x004F4D40`: fall time is read with the u32 getter, and FALLING selects four f32 words in z/slot-A/slot-B/XY physical order. `CMovementShared__UpdateFallState` stores the fall word as integer `FallTime`; do not decode it numerically as f32. Native copies slots A/B in that order but does not name them sine/cosine. AC and WowPacketParser name them sine then cosine; wow_messages places cosine before sine. Expose physical slots A/B and make no trig-label claim; zero/default fixtures cannot resolve names.
- Native outgoing builder `0x0071EF80` prepends the outer mover GUID and calls `0x007164B0`/writer `0x004F4ED0`; it serializes fall time as u32 and FALLING slots in the same physical z/A/B/XY order. `ClientServices__Send` carries the resulting CDataStore. Native writer confirms C→S applicability; it supplies no sine/cosine labels.
- Preserve unknown mask bits where their layout is understood. Do not import contradictory-motion, speed, map-coordinate, anticheat, or active-mover rules from server handlers.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Hand-build every conditional shape, including interpolation bit without ON_TRANSPORT, transport with/without second time, each pitch trigger, and combinations.
- Use fall time `0x01020304` and unequal slot A/B words; test transport seat as raw u8 including `0xFF`, plus zero/high-octet packed GUIDs. Preserve physical slot order without sine/cosine aliases.
- Assert base and branch lengths and all strict prefixes. Preserve representable opposing motion bits without applying server gameplay sanitization.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Reviewed source locations and native functions:

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`: `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm`, generated Wrath reader/writer/size, and `wow_world_messages/src/manual/wrath/movement_info.rs`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`: `src/server/game/Server/WorldSession.cpp: ReadMovementInfo, WriteMovementInfo`; `src/server/game/Entities/Object/Object.h:288–339`.
- Original build-12340 client `CGUnit_C__OnMoveEvent` (`0x00740D30–0x007410A9`), reader `0x004F4D40`, outgoing writer `0x004F4ED0` via message builder `0x007164B0`, packed-GUID helpers `0x0076DC20/0x0076DD00`, byte/word/dword/float getters `0x0047B340/0x0047B380/0x0047B3C0/0x0047B440`, and `CMovementShared__UpdateFallState` (`0x00988990`); see [native evidence dossier](../tests/fixtures/spec_018/README.md).

Source declarations, Rust codecs/manual helpers and test coverage have been
reviewed for the shared record. Pinned wow_messages has no MovementInfo runtime
codec tests or packet-byte fixtures; see the dossier. Keep sine/cosine names
unresolved and use physical slots A/B; do not promote either oracle's naming to
native fact. Native exact-EOF behavior is unestablished; nested codecs return
consumed length and enclosing complete decoders enforce local boundaries. Add
independent expected bytes and full conditional/error tests before implementation.
Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
