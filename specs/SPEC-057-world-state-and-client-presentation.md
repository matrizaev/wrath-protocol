# SPEC-057: World state, instances and client presentation

Status: **unimplemented as canonical full feature**. SPEC-071 delivers
`CMSG_OPENING_CINEMATIC`, `SMSG_TRIGGER_CINEMATIC`,
`CMSG_NEXT_CINEMATIC_CAMERA`, `CMSG_COMPLETE_CINEMATIC`, `SMSG_PLAY_MUSIC`, and
`SMSG_PLAY_SOUND` provisionally; no owner-spec promotion or full compatibility
claim.

**Planning/evidence status:** remaining source-backed candidate contracts and
explicit blocking research obligations remain. See the
[SPEC-071 cinematic review](../docs/evidence/spec-071-cinematic-review.md)
and [fixture dossier](../tests/fixtures/spec_057/README.md).

Prerequisites: [SPEC-056](implemented/SPEC-056-account-cache-and-client-settings.md). Numeric implementation order still applies.

## Goal

Cover world-state/UI/instance/difficulty/phase/time and cinematic/sound/weather/animation presentation packets.

## Scope

Own the following 29 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0043` | `SMSG_GAMETIME_UPDATE` | S→C | catalog-only |
| `0x0044` | `CMSG_GAMETIME_SET` | C→S | catalog-only |
| `0x0045` | `SMSG_GAMETIME_SET` | S→C | catalog-only |
| `0x0046` | `CMSG_GAMESPEED_SET` | C→S | catalog-only |
| `0x0047` | `SMSG_GAMESPEED_SET` | S→C | catalog-only |
| `0x0048` | `CMSG_SERVERTIME` | C→S | catalog-only |
| `0x0049` | `SMSG_SERVERTIME` | S→C | catalog-only |
| `0x00F9` | `CMSG_OPENING_CINEMATIC` | C→S | SPEC-071 provisional empty body from native-only sender; AC handler/wowm declaration absent |
| `0x00FA` | `SMSG_TRIGGER_CINEMATIC` | S→C | gt-layout |
| `0x00FB` | `CMSG_NEXT_CINEMATIC_CAMERA` | C→S | gt-layout |
| `0x00FC` | `CMSG_COMPLETE_CINEMATIC` | C→S | gt-layout |
| `0x01FD` | `CMSG_CHANGEPLAYER_DIFFICULTY` | C→S | catalog-only |
| `0x020E` | `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT` | S→C | catalog-only |
| `0x0277` | `SMSG_PLAY_MUSIC` | S→C | SPEC-071 provisional raw-u32 codec; native/AC/wowm agree; EOF unproven |
| `0x02C2` | `SMSG_INIT_WORLD_STATES` | S→C | gt-layout |
| `0x02C3` | `SMSG_UPDATE_WORLD_STATE` | S→C | gt-layout |
| `0x02D2` | `SMSG_PLAY_SOUND` | S→C | SPEC-071 provisional raw-u32 codec; native/AC/wowm agree; EOF unproven |
| `0x02F4` | `SMSG_WEATHER` | S→C | gt-layout |
| `0x02F5` | `SMSG_PLAY_TIME_WARNING` | S→C | catalog-only |
| `0x0314` | `SMSG_GAMETIMEBIAS_SET` | S→C | catalog-only |
| `0x0326` | `SMSG_GHOSTEE_GONE` | S→C | catalog-only |
| `0x0329` | `MSG_SET_DUNGEON_DIFFICULTY` | C↔S | gt-layout; MSG review |
| `0x0403` | `SMSG_FORCE_DISPLAY_UPDATE` | S→C | catalog-only |
| `0x0412` | `SMSG_OVERRIDE_LIGHT` | S→C | gt-layout |
| `0x0424` | `SMSG_SUMMON_CANCEL` | S→C | catalog-only |
| `0x04D7` | `CMSG_FORCE_ANIM` | C→S | catalog-only |
| `0x04D8` | `SMSG_FORCE_ANIM` | S→C | catalog-only |
| `0x04F9` | `MSG_VIEW_PHASE_SHIFT` | unresolved MSG | catalog-only |
| `0x050A` | `SMSG_CAMERA_SHAKE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- World state initialization/update uses map/zone/area identifiers, counted state/value pairs and field-specific width/order; UI timers and phase masks retain raw values.
- Difficulty/instance/reset/bind result selectors and calendar-like time fields are distinct; do not enforce reset permission or convert host local time in a codec.
- Weather, sounds/music/visuals/camera, mirror-like presentation timers, cinematics/movies and animation messages retain their ID/GUID/f32/flag fields. A presentation payload is not proof that the referenced client asset exists.
- Catalog-only game-time/speed/server-time/phase/forced-display/animation forms need native layout evidence. No gameplay scheduling, sound playback, map state or client UI orchestration.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze multi-state initialization, individual updates, phase-bit combinations and every difficulty/reset result tail.
- Use asymmetric time words, signed/floating weather values, music/sound/cinematic IDs and GUID-targeted presentation forms.
- Test empty complete-movie/cinematic packets separately and preserve representable unknown world-state IDs and asset references.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.
SPEC-071's first-login cinematic consumer review is recorded in
[its evidence note](../docs/evidence/spec-071-cinematic-review.md). That narrow
review does not complete SPEC-057 or promote its provisional rows.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/MiscHandler.cpp`
- `src/server/game/Entities/Player/Player.cpp`
- `src/server/game/Server/Packets/WorldStatePackets.cpp`
- `src/server/game/Server/Packets/InstancePackets.cpp`

Blocking rows (18):

- `0x0043` `SMSG_GAMETIME_UPDATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0044` `CMSG_GAMETIME_SET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0045` `SMSG_GAMETIME_SET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0046` `CMSG_GAMESPEED_SET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0047` `SMSG_GAMESPEED_SET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0048` `CMSG_SERVERTIME` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0049` `SMSG_SERVERTIME` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00F9` `CMSG_OPENING_CINEMATIC` — SPEC-071 provisional native-only empty-body codec; canonical source gap remains because AzerothCore has `STATUS_NEVER`/`Handle_NULL` and wowm has no declaration. See [cinematic review](../docs/evidence/spec-071-cinematic-review.md).
- `0x01FD` `CMSG_CHANGEPLAYER_DIFFICULTY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x020E` `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02F5` `SMSG_PLAY_TIME_WARNING` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0314` `SMSG_GAMETIMEBIAS_SET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0326` `SMSG_GHOSTEE_GONE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0403` `SMSG_FORCE_DISPLAY_UPDATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0424` `SMSG_SUMMON_CANCEL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04D7` `CMSG_FORCE_ANIM` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04D8` `SMSG_FORCE_ANIM` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04F9` `MSG_VIEW_PHASE_SHIFT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_OPENING_CINEMATIC` (C→S)

Provisional codec `CmsgOpeningCinematic` is an exact empty body based on native
`Script_OpeningCinematic`, which writes opcode-only datastore before calling
`ClientServices__Send`. AzerothCore registers `STATUS_NEVER`/`Handle_NULL`;
pinned wowm has no declaration. Native-only evidence does not establish a
Rustshire invocation or transport EOF policy. See
[cinematic review](../docs/evidence/spec-071-cinematic-review.md).

Fixture `S057-00F9-CS-OPENING-CINEMATIC-EMPTY`; test
`cinematic_client_requests_are_distinct_empty_bodies`.

### `SMSG_TRIGGER_CINEMATIC` (S→C declaration)

Definition: `wow_message_parser/wowm/world/cinematic/smsg_trigger_cinematic.wowm:66–70`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_trigger_cinematic.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
cinematic_sequence_id: CinematicSequenceId<u32; numeric catalog>
```

### `CMSG_NEXT_CINEMATIC_CAMERA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/cinematic/cmsg_next_cinematic_camera.wowm:4–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_COMPLETE_CINEMATIC` (C→S declaration)

Definition: `wow_message_parser/wowm/world/cinematic/cmsg_complete_cinematic.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_PLAY_MUSIC` (S→C)

Provisional codec `SmsgPlayMusic` in
`src/world/messages/presentation/audio.rs` reads/writes one raw u32 sound ID.
Native receiver, AzerothCore sender, and wowm/generated codec agree on a
four-byte body; no sound-kit catalog validation. See
[audio evidence review](../docs/evidence/spec-071-audio-review.md).

Fixtures `S057-0277-SC-PLAY-MUSIC-ZERO/RAW/MAX`; test
`standalone_music_and_sound_preserve_raw_u32_ids`.

### `SMSG_INIT_WORLD_STATES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/world/smsg_init_world_states.wowm:10–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_init_world_states.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
area: Area<u32; numeric catalog>
sub_area: Area<u32; numeric catalog>
amount_of_states: u16; count/length for states
states: WorldState[amount_of_states]
```

### `SMSG_UPDATE_WORLD_STATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/world/smsg_update_world_state.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
state: WorldState
```

### `SMSG_PLAY_SOUND` (S→C)

Provisional codec `SmsgPlaySound` in
`src/world/messages/presentation/audio.rs` reads/writes one raw u32 sound ID.
Native receiver, AzerothCore sender, and wowm/generated codec agree on a
four-byte body. Keep separate from `SMSG_PLAY_OBJECT_SOUND`, which carries a
source GUID. See [audio evidence review](../docs/evidence/spec-071-audio-review.md).

Fixtures `S057-02D2-SC-PLAY-SOUND-ZERO/RAW/MAX`; test
`standalone_music_and_sound_preserve_raw_u32_ids`.

### `SMSG_WEATHER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/world/smsg_weather.wowm:70–76`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_weather.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
weather_type: WeatherType<u32; numeric catalog>
grade: f32 bits
change: WeatherChangeType<u8; numeric catalog>
```

### `MSG_SET_DUNGEON_DIFFICULTY_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/world/msg_set_dungeon_difficulty.wowm:10–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
difficulty: DungeonDifficulty<u32; numeric catalog>
```

### `MSG_SET_DUNGEON_DIFFICULTY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/world/msg_set_dungeon_difficulty.wowm:1–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
difficulty: DungeonDifficulty<u32; numeric catalog>
unknown1: u32
is_in_group: Bool<u32>
```

### `SMSG_OVERRIDE_LIGHT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/cinematic/smsg_override_light.wowm:9–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_override_light.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
default_id: u32
id_override: u32
fade_in_time: Seconds
```

### `SMSG_CAMERA_SHAKE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/cinematic/smsg_camera_shake.wowm:2–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_camera_shake.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
camera_shake_id: u32
unknown: u32
```
