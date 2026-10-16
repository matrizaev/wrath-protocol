# SPEC-022: World transfers, teleports and bind metadata

Status: implemented.

Prerequisite: [SPEC-021](SPEC-021-monster-and-spline-movement.md).
All19 owned opcode slots are resolved:16 admitted slots /17 directional bodies,
and3 reviewed catalog-only/nonblocking slots without codecs. No later-spec
behavior, runtime/session state machine, application conversions or policy added.

## Architecture and API

`world::messages::transfer` owns concrete owned body types and non-exhaustive
`TeleportError`. Private codec modules use concise family-relative semantic names
per `src/AGENTS.md`; module-level docs record native names, directions and opcodes.
Per-message private modules expose immutable validated values,
constructors, borrowed observations, `decode_body`, `encode_body`, exact
`encoded_body_len`, and direction-width-specific `OPCODE` constants. Body bytes
exclude opcode/header; framing/crypto remain separate. Shared checked
`codec::{Reader,Writer}`, raw wire strings/GUIDs/vectors and SPEC-018 movement
are reused, with no new byte helper, dependency, production macro or generator.
Public examples are doctests. Caller policy handles permissions, map availability,
transfer ordering, transport route selection and bind eligibility.

## Final wire contract

[Shared contract](../CONTRACT.md) is normative. Scalars are little-endian;
float words preserve IEEE-754 bits, including signed zero/nonfinite values.
Catalog IDs/control metadata are raw, not closed DBC/application enums.
P denotes packed GUID (canonical1..9 bytes), M denotes reviewed SPEC-018
MovementInfo (30..88). Selected-zero GUID octets are accepted and canonically
omitted when encoding; nested transport GUID is distinct from outer mover.

| Opcode | Direction | Public type | Ordered body fields | Bytes |
| --- | --- | --- | --- | ---: |
|0008|C→S|`CmsgWorldTeleport`|time:u32,map:u32,unknown:u64,XYZO:f32×4|32|
|0009|C→S|`CmsgTeleportToUnit`|raw NUL-terminated name|1+name octets|
|003E|S→C|`NewWorld`|map:u32,XYZO:f32×4|20|
|003F|S→C|`TransferPending`|map:u32, optional entry:u32 + source-map:u32|4 or12|
|0040|S→C|`TransferAborted`|map:u32,reason:u8, selected argument:u8|5 or6|
|00C5|S→C|`MsgMoveTeleportServer`|P,M|31..97|
|00C6|C→S|`MsgMoveTeleportCheatClient`|XYZO:f32×4|16|
|00C7|C→S|`MsgMoveTeleportAckClient`|P,counter:u32,time:u32|9..17|
|00C7|S→C|`MsgMoveTeleportAckServer`|P,counter:u32,M|35..101|
|00DC|C→S|`MsgMoveWorldportAck`|empty|0|
|0155|S→C|`SmsgBindpointupdate`|XYZ:f32×3,map:u32,area:u32|20|
|0157|S→C|`SmsgBindzonereply`|first:u32,second:u32 (uninterpreted)|8|
|0158|S→C|`SmsgPlayerbound`|full GUID:u64,area:u32|12|
|01B5|C→S|`CmsgBinderActivate`|full GUID:u64|8|
|0200|S→C|`SmsgLfgTeleportDenied`|raw error:u32|4|
|02EB|S→C|`SmsgBinderConfirm`|full GUID:u64, no area tail|8|
|0370|C→S|`CmsgLfgTeleport`|raw control:u8|1|

003F has no presence octet or mask. Empty remainder after map means absent;
nonempty remainder selects exactly two words. A4-byte prefix of12-byte form is
independently valid. Partial selected tails and bytes beyond12 fail.
`TransferTransport` couples entry/map; lengths derive from optional content.

0040 selects exactly one raw argument for reason7/8/9 (expansion/difficulty/unique
message). All other reasons, including unknowns, have no tail per native/AC
switch default. `TransferAbortReason::try_new` protects this invariant, retaining
raw reason in mismatched-presence errors. No shared closed DungeonDifficulty
restriction or fabricated argument for an unknown selector.

0370 preserves every control octet without a bool accessor or normalization.
AC converts through signed-char `>0`; that interpretation is not a codec rule.
0200 preserves full u32 errors; no suffix is selected by its numeric catalog.
0009 has no hidden255-byte/UTF-8 restriction and no interior NUL in constructed
names. Framing's own bounds remain distinct from body/string validity.

## Evidence and corrections

Mandatory inspected pins:

- wow_messages fork `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Original Windows x86 build12340 client SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  LLVM18.1.3 / Binana profile `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.

[Final source/native comparison and bounded dispositions](../../tests/fixtures/spec_022/contracts.md)
records per-message definition/codec/read/write/size symbols, operational AC
paths, conditional/helper comparisons, unknown rules and independent fixture IDs.
[Native instruction/physical table research](../../tests/fixtures/spec_022/native-review.md)
retains exact functions/addresses, source gaps and historical investigations;
its provisional gates are superseded by final contracts. [Fixture dossier](../../tests/fixtures/spec_022/README.md)
records every literal, derivation, status and regression. Missing AC/gtker bodies
are explicitly distinguished from two-source agreement. Original cached image,
30 boundary-aligned excerpts, initialized tables/strings, PE mappings,
reproducer and hashes persist under ignored `.upstream/native-12340/`.

Required corrections, not source-layout guesses:

-0008 native `CCommand_WorldTeleport`00407210..00407511 emits32 bytes including
 eight zero octets; preserve raw u64 metadata. AC's24-byte reader misaligns XYZO;
 it is not client encoding. Fixture `WORLD-TELEPORT-NATIVE-WRITER`.
-C5 original00742354 registration→00741B60→00740D30→004F4D40 and AC
 `Unit::SendTeleportPacket` establish S→C P+M. Bounded outgoing-producer review
 closes gtker C→S candidate without a client echo codec.
-C6 original `port`00406F90 computes C6 at00407159..00407163 and sends16-byte
 XYZO through00406F40→00632B50. Correct C→S direction, contrary to gtker.
-C7 standard outgoing manager type0/queued path uses P,counter,time;
 normal server direction is P,counter,M. Alternate full-GUID branch requires
 nonzero manager type not provided by reviewed standard initialization; bounded
 constructor/type-path review closes that applicability gate. No body-length
 heuristic or opaque alternate codec. Candidate bytes remain historical research;
 new concrete native manager/endpoint evidence reopens review.
-DC native `LoadNewWorld` writes opcode alone00403CA6..00403CD0. S→C candidate
 closed by bounded receiver review; object mirror-field DC hits are not packets.
-0157 original006E8855 registration and006E308C..006E30AD read two u32 words.
 Neither source has matching body; missing declaration is not exclusion evidence.
-02EB original006E3D9B..006E3DC9 and AC `Player::SetBindPoint` agree on full
 GUID alone. Reject gtker's added area, not an optional extension.

No capture, original server, native exact-EOF or universal nonexistence claim.

## Reviewed catalog-only / nonblocking

0154 `CMSG_SETDEATHBINDPOINT`,0156 `CMSG_GETDEATHBINDZONE`,032E
`MSG_DELAY_GHOST_TELEPORT` retain metadata and `ReviewedCatalogOnly` evidence,
with `Unimplemented` codec status. No typed messages/empty codecs/opaque success
or invented packet fixtures. Both pinned sources contain only catalogs/NULL
registration; bounded original registration, dispatch, actual bind/console
producer and material-literal review admits no endpoint/body. Individual literal
disambiguation and indirect-path limits are recorded in the linked final review.
These3 rows are excluded from codec denominator, not claimed codec-supported.
New concrete build-specific endpoints reopen them. Opposite C5/C6/DC direction
exclusions have the same bounded, reopenable review, not a universal absence claim.

## Bounds, errors and failure effects

Complete decoders borrow input, allocate only retained CString after terminator/
EOF validation, and never mutate caller state. Fixed bodies and nested P/M use
checked readers and bounded fields; no wire counts or compression introduced.
Returned errors distinguish read truncation/trailing, output size/capacity,
primitive/string, nested movement, and abort argument coupling, preserving typed
sources/raw context. Fallible size/capacity preparation precedes fresh output;
failed encoding exposes no prefix. No irreversible crypto state, caller buffer
mutation or retry/recovery promise beyond these pure operations.

## Tests and verification

`tests/spec_022.rs`:17 public tests plus facade doctest. Independent synthetic
literals verify separate reads/writes, exact sizes, header/opcode widths/directions,
every representative prefix/trailing boundary and3F's shorter valid prefix.
All130 independent SPEC-018 shapes run through both nested server bodies with
zero/sparse/full GUIDs. Counter/time are unequal. Tests exhaust abort selectors/
argument octets and LFG controls; cover raw maxima/nonfinite/signed-zero words,
missing CString NUL/interior NUL, empty and70000-byte names, selected-zero GUID
canonicalization, nested error sources, complete failure/retry observations and
catalog exclusions. Arbitrary-input and structured nested properties exercise all
17 decoder surfaces. Fixtures are not copied from oracle encoders or captures.

Named native/packing regressions include
`world_teleport_native_32_bytes_not_ac_24_byte_shape_regression`,
`new_world_and_native_computed_client_port_have_distinct_prefixes`,
`bind_metadata_0157_two_words_and_02eb_no_area_native_regressions`,
`teleport_ack_directions_keep_counter_timestamp_order_and_worldport_has_no_tail`,
`native_teleport_server_mask03_means_adjacent_guid_octets_not_sparse_mask05` and
`noncanonical_packed_guid_zero_octets_canonicalize_in_each_teleport_body`.

Local `cargo test --test spec_022 --test architecture` and `make check` pass:
nightly formatting, all-target/all-feature warning-denied Clippy, all-feature
unit/integration tests/doctests (including architecture), warning-denied rustdoc.
No features/new dependencies/lint exemptions. Hosted CI and fuzz infrastructure
remain unavailable; property tests are not fuzz assurance.

### Review-gate repair (P1)

SPEC-022 review found `scripts/spec-loop.sh::run_pi` could accept approval text
from assistant `aborted`/`length` responses or aborted `agent_settled` events
when JSON-mode Pi exited zero. Repair rejects any error/abort/truncation within
an invocation, clears stale response text, and publishes only latest completed
`stop` text after stream EOF and observed non-aborted settlement/model metadata.
Pipeline failures also clear the response file. No codec/wire contract changed.
Pi's installed `docs/{cli-integration,json}.md` and
`dist/core/agent-session.js::_emitAgentSettled` establish JSON exit-status and
settlement semantics; no runtime Pi dependency added to crate tests.

`scripts/spec-loop.test.cjs` replays actual `run_pi` with fake Pi and no Git
writes:22 regressions cover failed/partial/stale approvals, aborted settlement,
late failure, missing settlement/model, repeated assistant events, empty/tool
turns, nonzero process exits, and successful implementation/review markers.
Script executes these regressions at startup before any guarded commit path.
Local `node --test scripts/spec-loop.test.cjs` and `bash -n scripts/spec-loop.sh`
pass. Script-specific gate supplements unchanged crate `make check`.
