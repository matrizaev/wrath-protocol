# SPEC-057: World state, instances and client presentation

Status: **implemented and archived**.

Implemented 21 codec-bearing opcode slots across 22 directional body contracts
and closed eight additional owned slots as reviewed catalog-only/nonblocking
at implementation stage. This does not claim crate-wide protocol coverage,
native captures, execution, fuzz assurance, or native packet-boundary/EOF
policy.

## Scope and ownership

This spec owns 29 build-12340 world opcode slots listed below. Public wire types
and codecs are in `src/world/messages/presentation/`; application/gameplay
conversion remains caller-owned. No runtime/session/socket orchestration,
content catalog validation, authorization, or gameplay policy is implemented.

| Opcode | Message | Direction | Disposition |
| --- | --- | --- | --- |
| `0x0043` | `SMSG_GAMETIME_UPDATE` | S→C | Implemented, 8 bytes: encoded-time u32 + timezone u32 |
| `0x0044` | `CMSG_GAMETIME_SET` | C→S | Reviewed catalog-only/nonblocking; no admitted body |
| `0x0045` | `SMSG_GAMETIME_SET` | S→C | Implemented, 8 bytes: encoded-time u32 + timezone u32 |
| `0x0046` | `CMSG_GAMESPEED_SET` | C→S | Reviewed catalog-only/nonblocking; no admitted body |
| `0x0047` | `SMSG_GAMESPEED_SET` | S→C | Implemented, 4 raw binary32 bytes |
| `0x0048` | `CMSG_SERVERTIME` | C→S | Reviewed catalog-only/nonblocking; no admitted body |
| `0x0049` | `SMSG_SERVERTIME` | S→C | Implemented, 8 bytes: encoded-time u32 + last-tick u32 |
| `0x00F9` | `CMSG_OPENING_CINEMATIC` | C→S | Implemented native-only, empty body on reviewed sender path |
| `0x00FA` | `SMSG_TRIGGER_CINEMATIC` | S→C | Implemented, raw sequence u32 |
| `0x00FB` | `CMSG_NEXT_CINEMATIC_CAMERA` | C→S | Implemented, empty body |
| `0x00FC` | `CMSG_COMPLETE_CINEMATIC` | C→S | Implemented, empty body |
| `0x01FD` | `CMSG_CHANGEPLAYER_DIFFICULTY` | C→S | Implemented, raw u32 |
| `0x020E` | `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT` | S→C | Implemented, selector-dependent tails |
| `0x0277` | `SMSG_PLAY_MUSIC` | S→C | Implemented, raw sound-kit u32 |
| `0x02C2` | `SMSG_INIT_WORLD_STATES` | S→C | Implemented, bounded u16-counted raw records |
| `0x02C3` | `SMSG_UPDATE_WORLD_STATE` | S→C | Implemented, two raw u32s |
| `0x02D2` | `SMSG_PLAY_SOUND` | S→C | Implemented, raw sound-kit u32 |
| `0x02F4` | `SMSG_WEATHER` | S→C | Implemented, u32 + raw f32 + raw u8 |
| `0x02F5` | `SMSG_PLAY_TIME_WARNING` | S→C | Implemented, raw flags u32 + seconds i32 |
| `0x0314` | `SMSG_GAMETIMEBIAS_SET` | S→C | Reviewed catalog-only/nonblocking; no admitted body |
| `0x0326` | `SMSG_GHOSTEE_GONE` | S→C | Reviewed catalog-only/nonblocking; unrelated literal disambiguated |
| `0x0329` | `MSG_SET_DUNGEON_DIFFICULTY` | C→S and S→C | Implemented: one u32 request; three-u32 response |
| `0x0403` | `SMSG_FORCE_DISPLAY_UPDATE` | S→C | Implemented, packed GUID |
| `0x0412` | `SMSG_OVERRIDE_LIGHT` | S→C | Implemented, three raw u32s |
| `0x0424` | `SMSG_SUMMON_CANCEL` | S→C | Implemented, active native empty-body action |
| `0x04D7` | `CMSG_FORCE_ANIM` | C→S | Reviewed catalog-only/nonblocking; no native sender/body contract |
| `0x04D8` | `SMSG_FORCE_ANIM` | S→C | Reviewed catalog-only/nonblocking; native handler is unsupported/no-op stub |
| `0x04F9` | `MSG_VIEW_PHASE_SHIFT` | MSG unresolved | Reviewed catalog-only/nonblocking; no endpoint/body contract |
| `0x050A` | `SMSG_CAMERA_SHAKE` | S→C | Implemented, two raw u32s |

Catalog-only rows remain visible in coverage/opcode inventories and are excluded
from codec/fixture counts. Their dispositions do not claim no traffic or
universal nonexistence. The crate-wide independent reassessment of catalog-only
rows remains a later full-coverage gate under [CONTRACT.md](../CONTRACT.md).

## Public codec contracts

- `time.rs`: server game-time update/set, game-speed, server-time and play-time
  warning. Raw calendar/tick/flag words stay uninterpreted; game-speed uses
  `F32Bits` so all bit patterns survive.
- `cinematic/`: three client empty-body requests and server trigger with raw
  `CinematicSequenceId(u32)`. Named cinematic assets do not constrain wire
  validity.
- `difficulty.rs`: raw `u32` request selectors; `MSG_SET_DUNGEON_DIFFICULTY`
  client/server directions remain distinct types; server difficulty-result
  selector preserves decoded unknown values and only reads tails for native
  branches 0, 1, 6, and 8. Its public `Unknown(u32)` variant cannot encode a
  selector 0–9: both length observation and encoding return
  `known difficulty result selector {selector} cannot use the unknown variant`.
- `audio.rs`: music and sound each carry one raw sound-kit u32. Object-sound
  messages are distinct and not included.
- `world_state.rs`: map/zone/area IDs and state/value words preserve all raw u32s.
  Initialization count is u16; each record is eight bytes. Maximum valid body
  is 524294 bytes. Construction rejects more than 65535 entries; decoding
  proves count feasibility against remaining bytes before fallible reservation
  or iteration. Count and body-size arithmetic are checked.
- `weather.rs`: raw u32 weather ID, `F32Bits` intensity, raw u8 abrupt selector.
  No enum/catalog or boolean canonicalization.
- `camera.rs`: force-display target uses shared packed-GUID codecs; selected zero
  octets decode and canonicalize on write. Camera shake retains both raw u32s.
- `lighting.rs`: override-light fields are three raw u32s.
- `signals.rs`: summon-cancel is empty because active native handler signals
  `SCRIPT_EVENT_CANCEL_SUMMON` without body reads.

`SMSG_FORCE_ANIM` is deliberately not implemented. Its registered handler at
`0x00714B20` (wowdecomp label `Packet_SMSG_UNKNOWN_1240`) reads a full GUID and
bounded string but does not use either field or perform an animation action. Under CONTRACT.md, a genuinely
no-op/unsupported handler does not establish a body. The former candidate
fixtures are quarantined in `tests/fixtures/spec_057/unresolved/` and are not
accepted wire examples.

All complete-body decoders reject truncation and trailing bytes through shared
codec readers. Only `SMSG_GAMETIME_UPDATE`, `SMSG_GAMETIME_SET`,
`SMSG_GAMESPEED_SET`, and `SMSG_SERVERTIME` have native `IsRead` checks proving
full-body consumption; suffix rejection elsewhere is local complete-body API
policy, not a native framing/EOF claim. Output codecs prepare exact sizes and
write into owned buffers; no caller buffer or crypto state is involved.

## Evidence and source comparison

Native build 12340 is primary. Full pins, row-by-row four-source comparisons,
exact handler/sender paths, branch layouts, source disagreements, catalog-only
evidence and trace limits are in
[the evidence dossier](../../docs/evidence/spec-057-review.md). The dossier also
links the focused SPEC-071 cinematic/audio reviews without changing their
bounded scope. Pinned references:

- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- Native PE SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

`[KNOWN-ORACLE-BUGS.md](../KNOWN-ORACLE-BUGS.md#oracle-057-raw-client-presentation-values-and-counted-world-state-bounds)` records closed-enum rejection of raw values, world-state count/size/narrowing defects, and generated Bool32 panic/loss. These are corrected locally; wow_messages was not modified.

## Fixtures and tests

Independent synthetic body literals and fixture IDs are indexed in
[`tests/fixtures/spec_057/README.md`](../../tests/fixtures/spec_057/README.md).
They include fixed-field bytes, zero/max/raw IDs, every difficulty-result
branch, empty/count/multiple world-state bodies, packed-GUID selected-zero,
noncanonical weather and Bool32 values, and empty active signals. None are
native captures or generated from upstream serializers.

Public tests live in `tests/spec_057.rs` and cover exact read/write bytes and
lengths, all fixed-layout truncation points, forbidden suffixes, nested/count
boundaries through `u16::MAX`, maximum-plus-one constructor rejection,
unknown values, state-specific result tails, and arbitrary input. The full
world-state maximum-count output is compared with independently assembled
expected bytes. The one-record `u32::MAX` map/zone/area fixture exercises every
truncation boundary. `proptest` coverage is not fuzz assurance; no approved fuzz
harness or smoke command exists.

## Completion record

After review follow-up (row-by-row wowdecomp findings, retained native-cache
inventory, and an explicit canonical packed-GUID encoded-length assertion),
local validation passed:

1. `cargo +nightly fmt --all --check`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo test --all-features`, including doctests
4. `make check`, including architecture tests
5. `cargo test --test spec_057` (13 tests) and `cargo test --test architecture` (14 tests)
6. `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`

A review follow-up corrected opcode catalog metadata for all 15 implemented
slots: status is now `Implemented`, and `0x0329` direction claims are both
reviewed. `tests/spec_010.rs` resolves all 22 SPEC-057 directions through the
public client/server resolvers; its independent catalog fixture now records
949 implemented and 361 unimplemented codec slots. This targeted synchronization
does not claim completion of SPEC-010's native catalog census.

Hosted CI, fuzzing, native execution, packet captures and native EOF behavior
are not claimed.
