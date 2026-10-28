# SPEC-068 implementation plan — Full directional dispatch and compatibility gate

Source: [SPEC-068](../specs/SPEC-068-full-dispatch-and-compatibility-gate.md).
Apply [implementation contract](IMPLEMENTATION-CONTRACT.md), [architecture](../docs/architecture.md),
[bootstrap](../docs/bootstrap.md), [oracle policy](../docs/oracles.md), and
[shared contract](../specs/CONTRACT.md).

**Planning status: SPEC-064 owner codec dependency satisfied; SPEC-068 implementation handoff awaits approval of this revised plan.**
The bounded SPEC-064 follow-up for admitted S→C `0x0015` was approved and
implemented. Its canonical fixed-width codec, catalog status, tests, and
synthetic fixture are recorded in SPEC-064 and its fixture dossier. SPEC-068
still has no global typed dispatcher: this plan must add `0x0015` as a
successful server payload and manifest row without moving its codec from its
canonical owner. Native short-input, suffix, and EOF behavior remain unproven.

The other SPEC-068 slices remain specified but unimplemented; they do not cover
every acceptance criterion or permit a full-coverage claim. Approve this revised
SPEC-068 plan before beginning its code implementation. The existing row audit
and fixture dossiers define remaining admitted dispatch; unresolved rows stay
out rather than prompting implementer-selected layouts or exclusions. Local
fixtures are synthetic. Packet captures are optional; their absence is not a
blocker. Do not claim capture-derived behavior that evidence does not
establish. Do not execute the cached client; `docs/oracles.md` forbids it.

SPEC-064 codec implementation is complete. No SPEC-068 dispatch implementation
was performed for this planning revision.

## 1. Scope and fixed ownership

- Keep message payload ownership with the canonical owners in `COVERAGE.md`.
  SPEC-068 adds shared typed world dispatch and owns only
  `SMSG_MULTIPLE_PACKETS` (`0x04CD`); it does not add gameplay/session logic.
- Keep login message payload codecs and login framing in existing owners. SPEC-068
  adds no login dispatcher. Final integration tests exercise the existing login
  protocol/framing/crypto paths in both roles.
- Add static dispatch types/routing in
  `src/world/framing/dispatch/mod.rs` and its `error/mod.rs`, re-exported from
  `src/world/framing/mod.rs`. Put the typed child-payload sum in
  `src/world/envelope/server_payload/mod.rs`, re-exported by
  `src/world/envelope/mod.rs`; it depends on owning message codecs and SPEC-013
  envelope values, never on framing dispatch. Place `SmsgMultiplePackets` and
  its body codec in `src/world/envelope/multiple_packets/mod.rs`; both envelope
  types use the envelope-owned sum. Dispatch composes those envelope values and
  maps envelope errors, with no reverse envelope-to-dispatch dependency. Add
  `tests/spec_068.rs` and `tests/fixtures/spec_068/README.md` with literal body
  fixtures, plus the hand-maintained
  `tests/fixtures/spec_068/dispatch-manifest.tsv` defined in §6.
  Do not create feature-local readers, endian helpers, generators, dependencies,
  sockets, or reference-code runtime dependencies.
- Reuse `ClientOpcode` (`u32`), `ServerOpcode` (`u16`), opcode resolvers,
  `codec::reader::Reader`, `codec::writer::Writer`, message-family codecs,
  world framing/envelope APIs, and `wow_srp` 0.7 boundaries. Preserve raw client
  opcode width; never narrow a `u32` to resolve it.

## 2. Audited repository baseline and reconciliation items

Evidence reviewed for this handoff:

- `src/world/opcode/mod.rs`, `src/world/opcode/catalog/`,
  `src/world/messages/`, `src/world/framing/`, `src/world/envelope/`, and
  shared reader/writer APIs. No dispatch module, SPEC-068 integration test, or
  SPEC-068 fixture directory exists.
- `COVERAGE.md` records 1,310 unique reference-catalog opcode values, including
  documentation-only `0x040C`/`0x040E`; the runtime catalog has 1,308 entries.
  `COVERAGE.md` has 1,311 direction rows because `0x026F` has separate C→S and
  S→C rows. The runtime catalog currently has 1,000 `Implemented` slots and 308
  `Unimplemented` slots. Its implemented slots resolve 1,050 catalogued
  directions: 404 C→S, 544 S→C, 50 bidirectional, and two server-only with the
  opposite direction unresolved. After the 13 mail status corrections (14
  directions), the three envelope compositions, and `0x04CD`, expected baseline
  is 1,017 implemented slots / 1,068 directions. These counts include the
  SPEC-064-owned `0x0015` codec, which must be routed by this plan and included
  in the successful-dispatch manifest. These are an implementation baseline,
  not final full-coverage or native runtime membership proof. The 403-slot
  gtker gap remains a per-row evidence audit, not a batch exclusion. Login
  inventory has 16 directions over 11 opcode values.
- Source comparison found 13 SPEC-038 mail rows whose message codecs and
  `COVERAGE.md` say implemented while `world::opcode` still marks their slots
  `Unimplemented`: `0x0238–0x023B`, `0x0245–0x024A`, `0x0284`, `0x0285`, and
  `0x0297`. After confirming the owner fixture/tests and directional codecs,
  reconcile their catalog status and add dispatcher coverage; do not leave a
  type/metadata mismatch.
- `0x01F6` (`SMSG_COMPRESSED_UPDATE_OBJECT`), `0x02FB`
  (`SMSG_COMPRESSED_MOVES`), and `0x051E` (`SMSG_MULTIPLE_MOVES`) have envelope
  implementations but remain catalog-unimplemented because complete composition
  is pending. Dispatch must use SPEC-013 envelope contracts and existing typed
  inner codecs where defined; no opaque success variant may make these slots
  appear fully dispatched. Native cursor traces establish `0x01F6` and `0x02FB`
  as suffix-terminal children: each handler consumes all remaining datastore
  bytes before inflation. Do not use zlib `StreamEnd` as a child boundary or
  parse a following sibling after either compressed child. Preserve SPEC-013's
  documented raw/unknown mini-record behavior where its explicit length-delimited
  contract requires it.
- The `SMSG_CHECK_FOR_BOTS` (`0x0015`) native contract and owner codec are now
  resolved. Native registration at `0x006B995D–0x006B9964` targets handler
  `0x006B9670`. Instructions `0x006B967A–0x006B968D` read 16 bytes with
  `CDataStore::GetArray`; if the cursor exceeds datastore size, control reaches
  a common exit returning `1`, which does not establish native rejection. The
  pinned `Engine/Source/Base/CDataStore.cpp::GetArray(uint8_t*, uint32_t)`
  confirms fixed-count copy/read-cursor behavior. Instructions
  `0x006B9693–0x006B9699` pass that pointer and length 16 to helper `0x0086FAF0`.
  In the reviewed helper, `0x0086FB3E–0x0086FB4F` forwards pointer/length to
  `0x00775040`, `0x0086FBA3–0x0086FC29` compares the generated 20-byte result,
  and `0x0086FC2B–0x0086FC57` conditionally invokes an indirect callback. The
  active handler reads no further body fields and does not require
  cursor-equals-size. This proves one fixed opaque 16-byte field, not native
  short-input, suffix, or EOF policy.
  `SmsgCheckForBots` is implemented under canonical SPEC-064 ownership at
  `src/world/messages/diagnostic/`; its complete-body API enforces exactly 16
  bytes as local policy. The independent synthetic fixture
  `S064-0015-SC-RAW-16` (`10 32 54 76 98 BA DC FE 01 23 45 67 89 AB CD EF`),
  public tests, and source findings are recorded in
  `tests/fixtures/spec_064/README.md`. wowdecomp's `BotCheck.cpp` reconstructs
  the 16-byte array and `AccountData.cpp` registers/clears the handler, but its
  helper is stubbed. Pinned AzerothCore marks the slot `STATUS_NEVER` and has
  no body writer; pinned wow_messages has no matching codec. Native instruction
  review outranks those source gaps; no cross-source agreement is claimed. Add
  the owner codec to SPEC-068 typed server dispatch and manifest after approval
  of this plan; do not claim capture or native EOF behavior.
- Current unresolved/non-codec rows are not all final catalog dispositions.
  SPEC-061, -062, -064, and -066 owner dossiers identify remaining questions;
  SPEC-064 has 73 other unresolved catalog rows. `0x0015` is implemented and
  is not among those unresolved rows. Reconcile the full 1,308-entry runtime
  catalog row-by-row and apply the single post-codec catalog-only review
  required by CONTRACT.md. Reuse reviewed owner dossiers; retain all rows and
  evidence gaps. Do not infer a body from `STATUS_NEVER`, `Handle_NULL`, names,
  or missing source declarations.
- Owner sources remain pinned: wow_messages
  `c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
  `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wowdecomp
  `b1c71b8bd108823bca952f16c6f83a7ad33b9648`. Reuse the existing ignored native
  cache; the client image SHA-256 is
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

Planning baseline command, previously run from repository root:

```sh
cargo test --locked --test architecture --test spec_007 --test spec_010 --test spec_013 --test spec_031 --test spec_032 --test spec_037 --test spec_042 --test spec_045 --test spec_056 --test spec_058
```

Observed result: all 11 selected test targets passed (14 architecture, 16 SPEC-007,
23 SPEC-010, 10 SPEC-013, 16 SPEC-031, 57 SPEC-032, 10 SPEC-037, 73 SPEC-042,
21 SPEC-045, and 15 SPEC-056 plus 4 SPEC-058 tests); no warnings. The prior
plan review reran these targets and reproduced all 11 passes. These targets cover
current dispatch/framing, catalog resolution, and inspected remainder-consuming
owners. The direct server suffix-consumer inventory in §4 was cross-checked
against world-message remainder reads: all remaining-byte fields/arrays and
remainder-derived record streams are listed there; `remaining()` uses limited to
count feasibility or count-bounded parsing do not make a child terminal. Recheck
that distinction when adding any new dispatch arm.

Native trace completed for this revision using existing cache only. Commands:

```sh
sha256sum .upstream/native-12340/client-12340.pe .upstream/native-12340/client-12340.text.disassembly.txt
git -C .upstream/wowdecomp rev-parse HEAD
git -C .upstream/wow_messages rev-parse HEAD
git -C .upstream/azerothcore-wotlk rev-parse HEAD
```

Observed results, in command order: image SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, `.text`
SHA-256 `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`,
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`,
`c649e09477528a36472f8c05baff60c0fc7db4d6`, and
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. No client execution,
re-disassembly, or new extraction was performed.

For `0x01F6`, native `ObjectCompressedUpdateHandler` (`0x4D74D0`) reads the
inflated-size u32 through `0x47B3C0` (`0x4D74DC–0x4D74E2`), computes
`end - cursor` (`0x4D74E7–0x4D74EA`), then calls `CDataStore::GetDataInSitu`
`0x47B6B0` with that entire remainder (`0x4D74ED–0x4D74F4`). The helper's
native instructions (`0x47B6BC–0x47B6DF`) validate the requested span, expose
the current data pointer, and advance the datastore cursor by the requested
byte count. The handler passes that pointer and full length to inflater
`0x778180` (`0x4D7531–0x4D753B`) before invoking `ObjectUpdateHandler`
`0x4D73A0`; it does not restore the source cursor or derive a child boundary
from inflater `StreamEnd`.

For `0x02FB`, native registration maps the opcode to wrapper `0x716AD0`
(`0x742903`); that wrapper invokes shared handler `0x7169A0` in compressed mode.
The shared handler reads the declared inflated u32 (`0x7169AB–0x7169B1`),
computes the remaining source span (`0x7169C8–0x7169D0`), and calls the same
`GetDataInSitu` helper with that full span (`0x7169D5–0x7169DC`) before calling
inflater `0x778180` (`0x7169E1–0x7169F0`). Subsequent mini-record iteration is
over inflated bytes (`0x716A32–0x716A78`); no compressed-input-consumed value
restores or advances the original datastore cursor. Thus both native handlers
make their source child terminal regardless of zlib `StreamEnd`; they do not
establish native rejection/acceptance of bytes after the compressed stream.
This agrees with `tests/fixtures/spec_013/native-cases.md`'s recorded full-
remainder input and lack of consumed-input comparison. The pinned wowdecomp
`Engine/Source/Base/CDataStore.cpp::GetDataInSitu` at line 476 corroborates the
helper semantics. The local `flate2` `total_in()`/`StreamEnd` API and
`decompress_zlib` trailing-input check are implementation details, not evidence
for a native prefix boundary; no consumed-prefix API is planned.

The previous `make check`, full `cargo test --all-features`, and feature-matrix
checks were not run for this planning-only change. No benchmark is relevant:
planned work changes protocol dispatch/correctness, not a performance contract.

## 3. Public dispatch API and representation

Use static, hand-maintained opcode matches in `world::framing::dispatch`.
Every admitted and implemented catalog direction has one typed arm. Resolve
catalog status/direction before body parsing with `resolve_client_opcode` or
`resolve_server_opcode`; unknown, known-unimplemented, wrong-direction,
unresolved, and disputed outcomes remain distinct. Catalog metadata now marks
`0x0015` implemented; its body codec belongs to canonical SPEC-064 and must be
called by a typed S→C dispatch arm. Other catalog rows without admitted codecs
remain resolver errors. No fallback body parser and no opaque “known packet”
variant.

Public types and caller contract:

- `ClientWorldMessage`: owned enum with one variant per admitted C→S payload.
- `ServerWorldPayload`: owned enum in `world::envelope::server_payload` with
  one variant per admitted typed S→C child payload, including SPEC-013's
  compressed and multiple-move compositions and SPEC-064's `SmsgCheckForBots`
  (`0x0015`), excluding recursive `SMSG_MULTIPLE_PACKETS`. This envelope-owned
  representation depends only on owning message/envelope codecs; framing
  dispatch depends on it, never the reverse.
- `ServerWorldMessage`: dispatch enum in `world::framing::dispatch`:
  `Payload(ServerWorldPayload)` or `MultiplePackets(SmsgMultiplePackets)`.
  `opcode()` returns the exact typed direction-specific opcode.
  `encode_body(self, compression_level)` consumes the owned value, so non-`Copy`
  owner codecs need no clone.
- `SmsgMultiplePackets`: representation and compound body codec in
  `world::envelope::multiple_packets`; private flat typed-payload arena plus
  private sequence-end offsets. Public construction is
  `SmsgMultiplePackets::try_new(sequences: Vec<Vec<ServerWorldPayload>>) ->
  Result<Self, EnvelopeError>`, where outer element 0 is root and every next
  element is the nested child sequence that follows a terminal `0x04CD` marker
  after the previous sequence's messages. One outer element means no nested
  marker; empty inner sequences are valid, including an empty root. Empty outer
  vector is invalid. The type has read-only `sequence_count()` and
  `sequence(index) -> Option<&[ServerWorldPayload]>` methods; index order is
  root-to-deepest child. No offsets, marker entries, or mutable sequence access
  escape. `EnvelopeError` owns constructor failures: empty chain, fallible arena
  allocation with source, existing checked-length overflow, and
  `SuffixConsumerNotLast { sequence_index, message_index, opcode }`. Add the
  needed typed variants to `src/world/envelope/error/mod.rs`; dispatch wraps
  `EnvelopeError` as a source and never owns envelope construction errors.
  Validate branch-aware suffix-consuming payload placement before accepting
  values; a suffix child must be final message in final sequence, with no
  sibling or nested marker after it. A nested marker is not a
  `ServerWorldPayload`, so callers cannot place a wrapper as an ordinary child.
  Decoder-produced values use the same representation and invariants. This
  nonrecursive chain keeps ownership, traversal, equality, cloning, and drop
  stack-safe. Provide checked `encoded_body_len()` and body encoding without
  depending on framing; dispatch checks the existing server frame-body maximum
  using its framing owner before parsing or serializing a result. Do not add a
  nesting-depth cap.
- `WorldDecodeLimits` carries the caller-selected decompression output limit;
  no hidden default or protocol-validity cap. `decode_client_body(opcode, body,
  &limits)` and `decode_server_body(opcode, body, &limits, &context)` decode
  complete supplied bodies. Define `ServerDecodeContext<'a>` with public
  borrowed fields `expected_addon_counts: &'a [usize]` and
  `kick_reason_contexts: &'a [KickReasonContext]`; use one entry for each
  `SMSG_ADDON_INFO` (`0x02EF`)
  occurrence and one for each `SMSG_KICK_REASON` (`0x03C5`) occurrence, each in
  wire traversal order,
  including nested `0x04CD` children; use empty slices when no such message occurs.
  This concrete context is not a generic codec configuration. Missing or unused
  entries return typed context errors.
  Dispatch selects fixed movement/spline `kind` arguments from the opcode; it
  never asks callers to infer them. Context cursors are local, so failed decode
  leaves caller context unchanged. `ClientWorldMessage::encode_body(self,
  compression_level)` and `ServerWorldMessage::encode_body(self,
  compression_level)` return complete body bytes only. Require caller's
  `ZlibCompressionLevel` because client codecs such as auth-session/ticket/
  account-data and server compressed envelopes use prepared compression;
  noncompressed variants ignore it. Callers compose `PreparedClientFrame` /
  `PreparedServerFrame` and header crypto using existing APIs.

Make no generic codec trait. For server sequence parsing, expose crate-private
`decode_from_reader(&mut Reader, &WorldDecodeLimits, &mut ServerDecodeCursor)`
entry points in owning message modules and route them through one static opcode
match. `ServerDecodeCursor` borrows `ServerDecodeContext` and owns local indexes
for its two ordered context slices. Existing public complete-body decoders use
that same field parser and then `Reader::finish()`.
This is required because complete-body decoders reject suffixes, while
`SMSG_MULTIPLE_PACKETS` supplies one shared stream and each child codec must
advance exactly through its own fields. Apply §4's branch-aware suffix-terminal
classification. For a suffix-terminal child, bound its complete-body decoder to
the entire remaining child stream, require that owner codec to accept that whole
slice, and end the sequence on success. For conditional layouts, inspect only
the already-defined selector/result fields needed to choose terminal versus
ordinary parsing; do not scan for opcode-looking bytes. A suffix-terminal child
must be final in the final sequence, so no sibling or nested `0x04CD` marker may
follow. Raw bytes cannot reveal whether opcode-shaped field bytes were intended
as a wrapper; decoder treats them according to the selected body layout. Do not
probe arbitrary prefixes or retry other codecs. Reader position supplies
absolute child error offsets. A child's u16 opcode itself guarantees progress
even for a valid empty-body payload.

`DispatchError` lives at
`src/world/framing/dispatch/error/mod.rs`, is non-exhaustive, and uses
`thiserror` 2.x. Preserve
`OpcodeError`, family-specific payload error sources, an
`Envelope(#[from] EnvelopeError)` variant, compression/output-limit and
allocation distinctions, and a boxed typed
child-dispatch source carrying child opcode and absolute body offset. Do not
flatten errors to strings. `world::framing::dispatch` may depend on
`world::envelope`; neither `world::envelope` nor its child-payload sum imports
or returns `DispatchError`. Parsing uses local readers and encoding uses private
buffers; returned errors expose no partial body/frame and do not advance cipher
state. Existing documented `wow_srp` panic propagation remains unchanged.

`SMSG_ADDON_INFO` requires caller-supplied expected addon count
(`src/world/messages/authentication/addon_info.rs::SmsgAddonInfo::decode_body`);
`SMSG_KICK_REASON` requires caller-supplied `KickReasonContext`
(`src/world/messages/lfg/kick_reason.rs::SmsgKickReason::decode_body`). These are
actual current decoder preconditions, not optional future extension points.

## 4. `SMSG_MULTIPLE_PACKETS` fixed wire contract

Native build-12340 evidence already frozen in SPEC-068:

- Reuse identity-verified ignored artifacts
  `.upstream/native-12340/client-12340.pe` (SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`) and
  `.upstream/native-12340/client-12340.text.disassembly.txt` (SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`). The
  retained Binana profile revision is
  `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`; its symbols are locators, not wire
  proof. The cache README documents VMA `0x00401000`, tool/version, hashes, and
  limits. Do not reacquire or re-disassemble the client.
- Reviewed `.text` instructions: `CGUnit_C__Initialize` (`0x742220`) registers
  `0x04CD` to handler `0x714AD0` at `0x742A32–0x742A3C`; handler loop and child
  dispatch are `0x714AE8–0x714B0B`, calling `NetClient__ProcessMessage` at
  `0x714AF4–0x714AFB`. The child processor reads the little-endian u16 opcode at
  `0x631FFD` and dispatches it at `0x632001–0x632009`. No generic child
  length/count exists. These ranges are direct locators into the retained
  disassembly, where control flow and instructions were reviewed.
- Nested `0x04CD` consumes the remaining child stream and is terminal; its
  descendants are the next flat sequence. Unknown, wrong-direction,
  known-unimplemented, malformed, or truncated children return typed errors at
  the child opcode/body offset; never skip them.
- Pinned wow_messages has no declaration/codec. Pinned AzerothCore marks the
  slot `STATUS_NEVER` and has no writer. Neither contradicts the higher-priority
  native contract. No two-source agreement is claimed.

### Native compressed-child cursor boundaries

For both `0x01F6` and `0x02FB`, native handlers pass all bytes remaining in the
source datastore to `CDataStore::GetDataInSitu` before invoking the inflater.
The helper advances the original datastore cursor by the requested full length.
Consequently the native child consumes its entire enclosing suffix even if the
zlib decoder reaches `StreamEnd` earlier; no native prefix boundary is
established. The handler does not expose or use inflater-consumed input to
restore the cursor. This establishes terminal composition only, not whether the
client accepts trailing compressed bytes. The tracked disassembly trace, exact
image/disassembly hashes, pinned sources, helper semantics, and probe commands
are recorded in §2. Do not infer a sibling boundary from local `flate2` behavior.

### Admitted server suffix-consuming child inventory

The shared child stream has no generic child length. This inventory covers all
admitted S→C layouts whose field presence, extent, or record stream depends on
remaining bytes. Enforce terminal placement by decoded branch where noted, not
by opcode alone: a terminal child must be last in its sequence and no later
sequence may follow it. Count-bounded arrays with explicit wire counts that use
`remaining()` only for feasibility are not terminal for that reason. Do not
infer boundaries by searching payload bytes for opcode values.

| Server child | Consumed suffix / condition | Source contract |
| --- | --- | --- |
| `0x003F` `SMSG_TRANSFER_PENDING` | Optional `entry:u32, source_map:u32` is selected by any bytes after destination `map:u32`; if present, exactly eight bytes are consumed. | `src/world/messages/transfer/pending/mod.rs:44–80`; `specs/COVERAGE.md` row `0x003F`; `tests/fixtures/spec_022/README.md`. |
| `0x0067` `SMSG_CONTACT_LIST` | Optional 16-byte module key is selected by any bytes after counted relations; partial key is invalid. | `src/world/messages/social/contact_list.rs:147–279`; `specs/COVERAGE.md` row `0x0067`; `tests/fixtures/spec_043/README.md`. |
| `0x0099` `SMSG_CHANNEL_NOTIFY` | `ChannelNotification::Unknown` (selector `> 0x24`) owns all remaining opaque bytes; selector `2` (`YouJoined`) selects an optional extra `CString` whenever bytes remain. Other selectors have explicit field boundaries and are not terminal. | `src/world/messages/channel/notification/mod.rs:459–502`; `specs/COVERAGE.md` row `0x0099`; `tests/fixtures/spec_045/README.md`. |
| `0x00FD` `SMSG_TUTORIAL_FLAGS` | Entire remaining byte sequence is `tutorial_data`; arbitrary lengths, including unaligned lengths. | `src/world/messages/client_settings/tutorial.rs:136–185`; `specs/COVERAGE.md` row `0x00FD`; `tests/fixtures/spec_056/README.md`. |
| `0x0121` `SMSG_TRADE_STATUS_EXTENDED` | 21-byte prefix plus zero or more complete 73-byte records through body end. | `src/world/messages/trade/status_extended/mod.rs:145–193`; `specs/COVERAGE.md` row `0x0121`; `tests/fixtures/spec_037/README.md`. |
| `0x0130` `SMSG_CAST_FAILED` | Zero, one, or two optional `u32` tail words selected by remaining bytes after the six-byte base; partial words and bytes after two words fail. | `src/world/messages/spell_cast/cast_failure.rs:85–142`; `specs/COVERAGE.md` row `0x0130`; `tests/fixtures/spec_030/README.md`. |
| `0x0138` `SMSG_PET_CAST_FAILED` | Zero, one, or two optional `u32` tail words selected by remaining bytes after the six-byte base; partial words and bytes after two words fail. | `src/world/messages/spell_cast/pet_cast_failure.rs:49–95`; `specs/COVERAGE.md` row `0x0138`; `tests/fixtures/spec_030/README.md`. |
| `0x01EE` `SMSG_AUTH_RESPONSE` | For results `0x0C`, `0x11`, or `0x1B`, remaining length selects result-only/extension shape; a following child is indistinguishable from optional response fields. Other raw result values have fixed one-byte result-only shape. | `src/world/messages/authentication/response.rs:174–245`; `specs/COVERAGE.md` row `0x01EE`; `tests/fixtures/spec_014/README.md`. |
| `0x01F6` `SMSG_COMPRESSED_UPDATE_OBJECT` | After the leading inflated-length u32, native `GetDataInSitu` consumes all source bytes remaining before inflation; the compressed child is terminal regardless of zlib `StreamEnd`. No following sibling is parsed. | Native `ObjectCompressedUpdateHandler` `0x4D74D0`, `GetDataInSitu` `0x47B6B0`, and helper semantics in §2/above; `src/world/envelope/mod.rs::CompressedUpdateObject`; `tests/fixtures/spec_013/native-cases.md`. |
| `0x0134` `SMSG_SPELL_COOLDOWN` | Full GUID and flags, then zero or more 8-byte records through body end. | `src/world/messages/spell_state/cooldown.rs:36–153`; `specs/COVERAGE.md` row `0x0134`; `tests/fixtures/spec_031/README.md`. |
| `0x020C` `SMSG_UPDATE_ACCOUNT_DATA` | After full GUID/type/time/decompressed-size prefix, zero-size opaque bytes or nonzero zlib stream occupy the remaining input; current codec exposes no shorter consumed boundary. | `src/world/messages/client_settings/account_data.rs:350–448, 580–657`; `specs/COVERAGE.md` row `0x020C`; `tests/fixtures/spec_056/README.md`. |
| `0x02FB` `SMSG_COMPRESSED_MOVES` | In compressed mode, native handler consumes all source bytes remaining after the inflated-length u32 before inflation; the child is terminal regardless of zlib `StreamEnd`. Mini records are parsed from inflated bytes, with no following source sibling. | Native wrapper/shared handler `0x716AD0`/`0x7169A0`, `GetDataInSitu` `0x47B6B0`, and helper semantics in §2/above; `src/world/envelope/mod.rs::CompressedMoves`; `tests/fixtures/spec_013/native-cases.md`. |
| `0x0262` `SMSG_DISPEL_FAILED` | Two full GUIDs followed by one or more u32 spell IDs through body end. | `src/world/messages/combat_log/dispel_failed.rs:1–103`; `specs/COVERAGE.md` row `0x0262`; `tests/fixtures/spec_032/README.md`. |
| `0x0321` `MSG_RAID_TARGET_UPDATE` S→C | After marker and optional setter GUID, zero or more 9-byte entries through body end. | `src/world/messages/group/raid_target.rs:112–241`; `specs/COVERAGE.md` row `0x0321`; `tests/fixtures/spec_042/README.md`. |
| `0x0495` `SMSG_AURA_UPDATE_ALL` | Packed unit GUID followed by aura records until body end. | `src/world/messages/spell_state/aura_update.rs:300–369`; `specs/COVERAGE.md` row `0x0495`; `tests/fixtures/spec_031/README.md`. |
| `0x02E6` `SMSG_WARDEN_DATA` | Entire remaining byte sequence is opaque `encrypted_data`; no inner parsing. | `src/world/messages/warden/mod.rs:15–53`; `specs/COVERAGE.md` row `0x02E6`; `tests/fixtures/spec_058/README.md`. |
| `0x03AE` `SMSG_RAID_READY_CHECK_CONFIRM` | Optional raw state byte is selected by any bytes after the full GUID; partial/no-tail distinction depends on stream remainder. | `src/world/messages/group/raid_ready_check.rs:114–160`; `specs/COVERAGE.md` row `0x03AE`; `tests/fixtures/spec_042/README.md`. |
| `0x03C5` `SMSG_KICK_REASON` | Empty body selects absent/default reason; otherwise reads a reason byte. In `Active` context, any remaining bytes after that byte select a 16-byte token seed; inactive context rejects suffix bytes. Reason presence itself depends on remaining bytes, so this opcode is terminal in either context. | `src/world/messages/lfg/kick_reason.rs:10–88`; `specs/COVERAGE.md` row `0x03C5`; `tests/fixtures/spec_053/README.md`. |
| `0x041A` `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` | Result zero requires a fixed GUID and is not terminal; nonzero result selects an optional GUID whenever bytes remain and is terminal. | `src/world/messages/social/player_metadata.rs:397–474`; `specs/COVERAGE.md` row `0x041A`; `tests/fixtures/spec_043/README.md`. |

Keep exact parsed-record progress/bounds from each owner. Do not add a zlib
prefix decoder or consumed-prefix envelope API: native source cursors consume the
full suffix for both compressed children, and zlib `StreamEnd` is not their
proven child boundary. Pass the entire remaining child stream to the existing
strict complete-body decoder and end the sequence on success. Trailing bytes
after `StreamEnd` remain a typed local `CompressionError::TrailingInput` under
the existing exact-body contract; this does not claim native rejection. Preserve
distinct `IncompleteStream`, malformed-stream, `OutputLimitExceeded`, and
allocation errors. No extra byte engine, field cap, or recursive parser is
introduced.

The server frame permits at most 8,388,605 body bytes (23-bit declared size
including the two-byte opcode). Enforce this existing native framing bound for
standalone `0x04CD` bodies and encoded results; it is not an arbitrary nesting
limit. `SERVER_BODY_MAXIMUM` is currently private to `world::framing`; expose
that existing constant as `pub(crate)` (do not duplicate or introduce another
cap) so dispatch can reject an overlong body before parsing/returning it with
typed `FrameError::ServerFrameTooLarge` context. Test maximum and
maximum-plus-one. At most `floor(8,388,605 / 2) = 4,194,302` child wrapper
opcodes fit in one such body. Check lengths/additions and `try_reserve` before
allocations. Use an iterative flat parse/encode loop, not call-stack recursion.
The flat representation must also drop, compare, and clone without recursive
nested values.

## 5. Composed envelopes and owner boundaries

- Reuse existing strict `compression::decompress_zlib`; do not add a zlib
  prefix-decompression API or consumed-prefix envelope methods. Native
  `0x01F6` and compressed-mode `0x02FB` handlers pass the entire remaining source
  suffix to `GetDataInSitu`, which advances the source cursor to its end before
  inflation. Their enclosing compound child is therefore terminal; zlib
  `StreamEnd` does not identify a following-child boundary.
- Dispatch gives each compressed child the entire remaining child stream and
  ends that sequence on successful complete-body decode. Existing
  `CompressedUpdateObject::decode_body` and `CompressedMoves::decode_body`
  validate declared inflated size, caller output limit, checksum/stream
  completion, mini-record boundaries where applicable, and exact input
  consumption. Extra bytes after zlib `StreamEnd` return the existing typed
  `CompressionError::TrailingInput`; that local strict-body policy does not
  claim native rejection of such input.
- `SMSG_COMPRESSED_UPDATE_OBJECT`: decode the complete envelope, then decode its
  complete inflated body with SPEC-026's typed `SmsgUpdateObject` codec; encode
  in reverse order using one prepared compressed result. Preserve caller output
  limit and declared-versus-actual length checks.
- `SMSG_MULTIPLE_MOVES` and `SMSG_COMPRESSED_MOVES`: use SPEC-013's exact
  `u32 + MiniMoveMessage[*]` / `u32 + zlib(MiniMoveMessage[*])` contracts (no
  invented second compressed-region u32). Respect each mini record's explicit
  u8 length and u16 opcode. Dispatch admitted child bodies through static typed
  payload decoders; preserve length-delimited unknown mini children exactly as
  SPEC-013 requires. Known-unimplemented child behavior stays typed and
  distinct; never count its raw bytes as a typed codec.
- Keep Warden's outer body as SPEC-058's typed byte-remainder field. Do not
  invent Warden command parsing or cryptography.
- Preserve every owner's selector, raw-bit, update-field, count, sentinel,
  context, and output-limit contracts. Contextual/compressed owner APIs must
  receive the caller's explicit limits; no arbitrary cap or application policy.

If owner contracts or existing public APIs contradict these compositions, stop
at that exact row and return to planning; do not rewrite an owning wire contract
inside SPEC-068 implementation.

## 6. Ordered implementation slices

1. **Catalog reconciliation.** Build a checked table from `opcode_catalog()` and
   `COVERAGE.md`; verify 1,308 runtime slots, 1,000/308 current statuses, all
   direction claims, the two documentation-only candidates, and both `0x026F`
   directions. Reconcile the 13 SPEC-038 mail status mismatches after confirming
   owner codecs. Keep `0x04CD` and the three envelope-composition status changes
   atomic with their completed typed dispatch/composition in slice 5; do not
   mark them implemented earlier. Keep new/native membership claims out of
   runtime metadata unless evidenced by the owning spec. Preserve the already
   implemented SPEC-064 status for `0x0015`; its dispatch arm belongs in slice 4
   and its manifest row in slice 6. Do not classify its admitted native
   contract as catalog-only.
2. **Error and public API layer.** Add the dispatcher facade, the two directional
   enums, envelope-owned `ServerWorldPayload` in
   `world::envelope::server_payload`, typed error mapping, explicit
   `WorldDecodeLimits`, and concrete `ServerDecodeContext` from §3. Define
   `SmsgMultiplePackets` construction/accessors in the envelope layer and return
   envelope-owned `EnvelopeError` for its constructor/validation failures;
   dispatch wraps that source. Reuse current readers/writers/resolvers. Public
   methods remain body-only; frame, crypto, and application orchestration remain
   separate. Preserve acyclic dependency direction: dispatch may use envelope;
   envelope never imports dispatch.
3. **Shared-reader server parsing.** Add crate-private shared-Reader parser entry
   points to each admitted S→C codec, preserving its exact existing field logic.
   Refactor complete-body methods to call the same parser plus `finish()`. Thread
   the local context cursor from §3 through contextual `0x02EF` and `0x03C5`
   decoders; missing/unused context is typed and caller inputs remain unchanged.
   Apply §4's branch-aware suffix-terminal inventory in parser progress and
   sequence representation validation, including optional-remainder branches
   for `0x003F`, `0x0067`, `0x0099`, `0x0130`, `0x0138`, `0x01EE`, `0x03AE`,
   `0x03C5`, and `0x041A`. Conditional nonterminal branches remain eligible for
   later siblings only where §4 identifies a fixed boundary. Add
   compressed/output limits only at actual existing uses. No parser accepts
   malformed data by retrying candidate lengths.
4. **Static bidirectional dispatch.** Before writing match arms, populate the
   §6 dispatch manifest mechanically from the frozen `COVERAGE.md` direction
   rows, owning public message declarations and exact fixture dossiers; this is
   transcription, not a new evidence/selection phase. Then hand-map each
   implemented catalogued C→S/S→C direction to its owning typed payload,
   preserving distinct MSG layouts and one numeric opcode arm per direction.
   Use the direction-specific owner opcode constant (`OPCODE`, `SERVER_OPCODE`,
   or an explicitly documented composition opcode) without narrowing casts.
   Catalog entries without an admitted codec remain resolver errors; they do
   not get placeholder enum variants. Add the `0x0015` arm using the existing
   SPEC-064 `SmsgCheckForBots` codec and its direction-specific opcode; do not
   move its codec into SPEC-068 or classify its admitted native contract as
   catalog-only. Do not guess any other arm.
5. **Compound compositions.** Add the flat `SmsgMultiplePackets` decoder and
   encoder; compose compressed update-object and movement envelopes using their
   existing strict complete-body APIs as specified in §5. Validate terminal
   nested markers, branch-aware suffix-consuming child placement, and range
   invariants in envelope-owned constructors. Decoding a suffix-terminal child
   assigns the complete remaining child stream to its complete-body codec and
   ends the sequence; this includes `0x01F6` and `0x02FB`, whose native source
   cursors consume the full remainder before inflation. Encoding rejects both a
   later sibling and any later nested sequence marker after such a child.
6. **Integration tests, fixtures, and exhaustive dispatch manifest.** Add the
   SPEC-068 literal dossier, public tests in §7, and the hand-maintained
   `tests/fixtures/spec_068/dispatch-manifest.tsv`. Manifest columns are exact
   `protocol_family`, opcode wire width/value, `direction`, fully qualified
   public payload type and dispatch variant, owning `SPEC-NNN`, concrete decode
   context, encode options, and all stable fixture IDs plus fixture paths.
   Include one row for every admitted world direction (including both
   rows for each bidirectional opcode), every existing login direction, and the
   three composed envelopes; use `SPEC-013` as owner for its composition
   payloads and SPEC-068 for `0x04CD`. Include SPEC-064's implemented `0x0015`
   codec as a successful-dispatch manifest row, with fixture
   `S064-0015-SC-RAW-16` at
   `tests/fixtures/spec_064/smsg-check-for-bots-raw-16.hex`. The baseline is
   1,068 world directions plus 16 login directions = 1,084 rows; the three
   envelope rows, `0x04CD`, and `0x0015` are included in 1,068.
   Final cardinality is that baseline plus each further direction admitted by
   §7; counts are not a support cap.
   No wildcards, opcode ranges, `C↔S` shorthand, unresolved fixture
   candidates, or catalog-only rows in the successful-dispatch manifest. Expand
   every owner-dossier fixture-ID template to exact IDs; each manifest row names
   the independently expected read/write fixtures and every branch fixture used.
   This is hand-maintained test evidence, never input to production dispatch or
   a generator.

   Table-drive the manifest through the public decoder/encoder and assert exact
   typed enum variant, opcode, direction, bytes, and lengths; a matching opcode
   or round trip alone is insufficient. Cross-check its unique direction keys
   and cardinality against `opcode_catalog()` plus the 16 login pairs. A
   missing, duplicate, wrong-direction, wrong-type, wrong-owner, or nonexistent
   fixture ID must fail tests. Exercise every static dispatch arm with its owner
   fixture and production dispatcher; keep independent read/write expectations.
   Add every §4 suffix-consumer branch to public `0x04CD` tests: exact bytes
   decode/encode as one terminal child, including opcode-looking bytes retained
   inside field data. For `0x01F6` and `0x02FB`, constructor values followed by a
   sibling or later nested sequence must return typed `SuffixConsumerNotLast`.
   Also test raw compound inputs that append `4D 00` after each valid zlib stream:
   the whole remaining suffix belongs to the compressed child and its existing
   strict decoder returns a child-dispatch error preserving
   `CompressionError::TrailingInput { trailing_bytes: 2 }`; do not parse a
   successful logout-complete sibling or claim native rejection. For every
   remaining terminal branch value—including absent optional fields whose
   presence is selected by remaining bytes—construction with a following sibling
   and construction with a later nested sequence must return typed
   `SuffixConsumerNotLast`; also prove conditional fixed-layout branches of
   `0x0099`, `0x01EE`, and `0x041A` still permit following siblings.
   Through public APIs, construct, traverse, encode, compare and drop empty,
   single, nested-empty, and deep `SmsgMultiplePackets` values; assert exact
   `sequence_count`/`sequence(index)` results and typed constructor failures for
   empty outer input and both suffix-placement violations. Synthetic vectors
   are independent source-derived expectations; packet captures are optional
   and separate corroboration.
7. **One-time final catalog review.** After all planned codec implementation,
   independently reassess every catalog-only row once, including prior final
   dispositions. Current cross-view audit identifies 148 runtime-unimplemented
   rows already labeled reviewed catalog-only in COVERAGE, 129 labeled plain
   unimplemented, 15 implementation-stage rows, 13 mail-status mismatches, and
   three partially composed envelopes (308 total). Reconcile these categories
   against the actual runtime catalog as work proceeds; do not treat these
   coverage labels as proof. For each row, retain native/wowdecomp/AzerothCore/
   wow_messages evidence, direction/layout decision, trace limits, and fixture
   provenance where a codec is admitted. If review discovers an additional
   build-12340 message/opcode absent from both references, stop SPEC-068 codec
   work before implementing it; record the evidence and coverage/inventory
   impact, then return to planning. Create or update a numbered spec under its
   canonical owner and create or revise its implementation plan to freeze the
   contract and update the inventory. Resolve any resulting SPEC-068 contract
   or acceptance changes outside implementation, then revise/reapprove this plan.
   Resume only after required approvals. Do not implement newly discovered
   message codecs under SPEC-068 or claim completion until canonical-owner work
   and affected plan approvals are complete. The `0x0015` owner dependency is
   satisfied; its codec remains in SPEC-064 and its typed dispatch/manifest row
   is required here. Do not move its codec into SPEC-068 or batch-exclude the
   403 gtker-gap rows.
8. **Completion gate.** Require all admitted directions to have exact-byte
   integration witnesses; no unknown/raw success for known packets; zero
   unresolved catalog dispositions; known oracle regressions; documented fuzz
   gap; all local format/lint/test gates; supported feature matrix; and updated
   fixture/coverage/bootstrap evidence. Packet captures are not required. Do not
   call a passing build or catalog count proof of compatibility.

## 7. Exact `0x04CD` fixtures and regression matrix

Add independently specified body literals (hex is child stream only; no frame
header):

| Fixture ID | Bytes | Length | Expected structure |
| --- | --- | ---: | --- |
| `S068-04CD-SC-EMPTY` | empty | 0 | Empty root sequence. |
| `S068-04CD-SC-ONE-MOVIE` | `64 04 78 56 34 12` | 6 | `SMSG_TRIGGER_MOVIE` (`0x0464`), body u32 `0x12345678`. |
| `S068-04CD-SC-TWO-MESSAGES` | `64 04 78 56 34 12 4D 00` | 8 | Movie then empty `SMSG_LOGOUT_COMPLETE` (`0x004D`). |
| `S068-04CD-SC-NESTED` | `64 04 78 56 34 12 CD 04 4D 00` | 10 | Movie then terminal nested `0x04CD` containing logout-complete. |
| `S068-04CD-SC-NESTED-EMPTY` | `CD 04 CD 04` | 4 | Two nested wrapper opcodes ending in an empty child sequence. |
| `S068-04CD-SC-NESTED-TRUNCATED-BODY` | `CD 04 64 04 78 56 34` | 7 | Nested movie body truncates at absolute child offset 4. |
| `S068-04CD-SC-WRONG-DIRECTION` | `ED 01` | 2 | Known C→S `CMSG_AUTH_SESSION` (`0x01ED`) rejected in S→C stream. |
| `S068-04CD-SC-UNKNOWN-CHILD` | `FF FF` | 2 | Unknown u16 opcode at body offset 0. |
| `S068-04CD-SC-KNOWN-UNIMPLEMENTED` | `CA 04` | 2 | Known S→C `0x04CA` returns known-unimplemented, never skipped. |
| `S068-04CD-SC-TRUNCATED-OPCODE` | `64` | 1 | Typed truncated child opcode. |
| `S068-04CD-SC-TRUNCATED-BODY` | `64 04 78 56 34` | 5 | Typed truncated movie body at child offset 2. |

The following independent compound literals pin suffix ownership. Each is one
root child only: bytes resembling `SMSG_LOGOUT_COMPLETE` (`4D 00`) are part of
the listed suffix field/record, not a second child. Length includes the child
opcode. Optional-remainder rows are terminal even when their encoded branch
contains a fixed-size optional field, because a following child would affect
branch selection. The `0x0121` vector is `21 01` + 21-byte body prefix
`01 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F 10 11 12 13 14` + one
73-byte item record (`4D` slot followed by 72 zero bytes).

| Fixture ID | Exact bytes | Length | Expected sole child |
| --- | --- | ---: | --- |
| `S068-04CD-SC-SUFFIX-003F-TRANSPORT` | `3F 00 EF CD AB 89 44 33 22 11 4D 00 00 00` | 14 | Destination map `0x89ABCDEF`; transport entry `0x11223344`, source map `0x4D`. |
| `S068-04CD-SC-SUFFIX-0067-MODULE-KEY` | `67 00 05 00 00 80 00 00 00 00 4D 00 11 22 33 44 55 66 77 88 99 AA BB CC DD EE` | 26 | Empty contact list with 16-byte module key beginning `4D 00`. |
| `S068-04CD-SC-SUFFIX-0099-JOINED-EXTRA` | `99 00 02 78 00 A5 44 33 22 11 88 77 66 55 4D 00` | 16 | Selector 2, channel `x`, `YouJoined` fields, optional extra text `M`. |
| `S068-04CD-SC-SUFFIX-0099-UNKNOWN` | `99 00 FE 78 00 4D 00` | 7 | Unknown notification selector `FE`, channel `x`, opaque payload `4D 00`. |
| `S068-04CD-SC-SUFFIX-00FD` | `FD 00 11 4D 00` | 5 | Tutorial data `11 4D 00`. |
| `S068-04CD-SC-SUFFIX-0121` | `21 01` + prefix/record as specified above | 96 | One trade item, slot `4D`; all 72 remaining record bytes zero. |
| `S068-04CD-SC-SUFFIX-0130` | `30 01 FE 44 33 22 11 66 4D 00 00 00` | 12 | Cast-failed base plus one optional tail word `0x4D`. |
| `S068-04CD-SC-SUFFIX-0138` | `38 01 FE 44 33 22 11 66 4D 00 00 00` | 12 | Pet-cast-failed base plus one optional tail word `0x4D`. |
| `S068-04CD-SC-SUFFIX-01EE-OK` | `EE 01 0C 4D 00 00 00 A5 11 22 33 44 55` | 13 | Auth success result with complete 10-byte extension; billing-time begins `4D 00`. |
| `S068-04CD-SC-SUFFIX-0134` | `34 01 01 02 03 04 05 06 07 08 A5 4D 00 00 00 78 56 34 12` | 19 | One cooldown record: spell ID `0x4D`, time `0x12345678`. |
| `S068-04CD-SC-SUFFIX-020C-ZERO` | `0C 02 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F 10 00 00 00 00 4D 00` | 24 | Account-data zero-size opaque remainder `4D 00`. |
| `S068-04CD-SC-SUFFIX-0262` | `62 02 01 02 03 04 05 06 07 08 11 12 13 14 15 16 17 18 4D 00 00 00` | 22 | `SmsgDispelFailed` IDs `[0x4D]`. |
| `S068-04CD-SC-SUFFIX-02E6` | `E6 02 44 4D 00` | 5 | Warden `encrypted_data` remainder `44 4D 00`. |
| `S068-04CD-SC-SUFFIX-0321` | `21 03 01 4D 00 01 02 03 04 05 06 07` | 12 | Full-list marker `1`, one entry index `4D`, GUID `0x0706050403020100`. |
| `S068-04CD-SC-SUFFIX-0495` | `95 04 00 4D 00 00 00 00` | 8 | Empty packed unit GUID, one removal record at slot `4D`. |
| `S068-04CD-SC-SUFFIX-03AE` | `AE 03 EF CD AB 89 67 45 23 01 4D` | 11 | Ready-check confirm GUID `0x0123456789ABCDEF`, optional state `4D`. |
| `S068-04CD-SC-SUFFIX-03C5-ACTIVE` | `C5 03 07 4D 00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E` | 19 | Active kick-reason context, reason `07`, 16-byte token seed beginning `4D 00`. |
| `S068-04CD-SC-SUFFIX-041A-NONZERO` | `1A 04 01 00 00 00 4D 00 66 55 44 33 22 11` | 14 | Nonzero declined-name result with optional GUID beginning `4D 00`. |

Add compound negative vectors proving compressed children are terminal under
this local whole-body contract. Each vector appends `4D 00` after the valid
SPEC-013 stored-block stream; those bytes resemble `SMSG_LOGOUT_COMPLETE`, but
native handlers consume the entire suffix before inflation, so they are not
parsed as a following child. The independent zlib bytes derive from
`P013-CU-EMPTY` / `P013-CM-EMPTY` (Python standard-library zlib level 0), not
captures. Local strict complete-body decode returns `TrailingInput` with two
bytes; this is not a claim that native rejects such input.

| Fixture ID | Exact bytes | Length | Expected result |
| --- | --- | ---: | --- |
| `S068-04CD-SC-TERMINAL-EXTRA-01F6` | `F6 01 04 00 00 00 78 01 01 04 00 FB FF 00 00 00 00 00 04 00 01 4D 00` | 23 | One `0x01F6` child receives full suffix and fails with typed `TrailingInput { trailing_bytes: 2 }`; no sibling. |
| `S068-04CD-SC-TERMINAL-EXTRA-02FB` | `FB 02 00 00 00 00 78 01 01 00 00 FF FF 00 00 00 01 4D 00` | 19 | One `0x02FB` child receives full suffix and fails with typed `TrailingInput { trailing_bytes: 2 }`; no sibling. |

Add exact compound control literals for conditional branches that are not
suffix-terminal, proving branch-aware rather than opcode-wide classification:

| Fixture ID | Exact bytes | Length | Expected two children |
| --- | --- | ---: | --- |
| `S068-04CD-SC-NONSUFFIX-0099-FIXED` | `99 00 00 78 00 08 07 06 05 04 03 02 01 4D 00` | 15 | Selector-0 `Joined` with GUID `0x0102030405060708`, then logout-complete. |
| `S068-04CD-SC-NONSUFFIX-01EE-UNKNOWN` | `EE 01 7F 4D 00` | 5 | Unknown result `7F` result-only, then logout-complete. |
| `S068-04CD-SC-NONSUFFIX-041A-ZERO` | `1A 04 00 00 00 00 08 07 06 05 04 03 02 01 4D 00` | 16 | Result-zero fixed GUID `0x0102030405060708`, then logout-complete. |

Bytes use existing owner contracts/constants and are synthetic independent
expectations, not native captures. Add exact encode fixtures constructed
independently from message values. Add server-frame fixtures through
`PreparedServerFrame`: empty body `00 02 CD 04` (4 wire bytes), one-movie body
`00 08 CD 04 64 04 78 56 34 12` (10 wire bytes), and nested body
`00 0C CD 04 64 04 78 56 34 12 CD 04 4D 00` (14 wire bytes). For every body
fixture test decode, encode, exact body/frame length, every strict prefix,
malformed nested payload, known wrong-direction, unknown raw u32 client opcode
(including `> u16::MAX`), trailing bytes on complete body APIs, size-limit
overflow, and child error offset/context.
Ensure nested marker cannot be followed by sibling entries in its containing
sequence. Verify caller-selected decompression output-limit errors remain
separate from malformed compression.

Add a deep nesting regression with 131,072 nested child wrappers (262,144 body
bytes), encode/decode/equality/drop it through the iterative flat representation,
and keep it well below the 8,388,605-byte frame body maximum. Also test the
body/frame maximum and maximum-plus-one checks without introducing a depth cap.

The `dispatch-manifest.tsv` is the exhaustive successful opcode/direction-to-
type/owner/fixture-ID crosswalk, not a prose-only checklist. Current planned
baseline is 1,068 implemented world directions plus 16 login directions = 1,084
rows; the three envelope compositions, `0x04CD`, and SPEC-064-owned `0x0015`
are included in the world count. The `0x0015` row uses
`S064-0015-SC-RAW-16` and the public `SmsgCheckForBots` codec. Add one row for
every further direction admitted by §7. Each referenced owner README and
literal file remains the bytes/provenance source. For each world row, the manifest's fully qualified
payload type and dispatch variant must match the direction-specific owner
opcode constant (`OPCODE`, `SERVER_OPCODE`, or the explicit composition mapping)
in the named canonical owner. Login rows name existing complete-packet types
and their owner IDs. The test-only reader consumes this TSV and its exact fixture
paths; an exhaustive public-enum match asserts the declared variant, never a
`Debug`-string comparison. The exact 0x04CD fixture IDs are those listed in
this section. Include `0x0015` as successful S→C dispatch using the SPEC-064
codec and fixture; assert its decoded type, opcode, direction, bytes, and length.

For the dispatch map, table-drive every admitted direction using each exact
fixture ID and production decoder/encoder. For the suffix-terminal inventory,
exercise every valid owner branch through `0x04CD`, not only representative
variants: transfer transport absent/present (`S022-003F-SC-ABSENT/PRESENT`),
contact module key absent/present (`S043-0067-SMSG-CONTACT-LIST-EMPTY/MIXED-KEY`),
channel selector-2 extra absent/present and unknown fallback, all zero/one/two
optional tail-word shapes for `0x0130`/`0x0138`, every auth-response shape
(`A14-AUTH-OK-RESULT/TAIL`, `A14-AUTH-QUEUE-SHORT/FULL`,
`A14-AUTH-SYSTEM-RESULT/EXTENSION`), ready-check state absent/present,
all kick-reason empty/byte/seed forms under matching contexts, and declined-name
result-zero/nonzero with optional GUID forms. Link each exact source fixture ID
in the dispatch manifest and each compound wrapper literal in the SPEC-068
dossier. Cover all 16 login directions through existing login/framing APIs;
cover plaintext and encrypted world headers, successive header progression,
complete frames, compression limits, update fields, flags, Warden opaque bodies,
and both roles. Unknown, wrong, unresolved/disputed, and known-unimplemented
outcomes each get explicit public assertions. `0x0015` must resolve and decode
through its SPEC-064 owner codec using the independent fixture; it must not
return known-unimplemented. Full-coverage closure remains pending until this
plan's dispatch work and all other SPEC-068 gates pass. Existing owner tests
remain required; round trips do not replace literal integration witnesses.

Use existing `proptest` for arbitrary byte inputs and structured nested bodies.
No fuzz target or smoke infrastructure exists; record that gap and do not claim
fuzz assurance or add an unapproved fuzz dependency/toolchain.

## 8. Optional packet-capture corroboration (not a gate)

Packet captures are not required by SPEC-068, its acceptance tests, or its final
closure. No usable build-12340 capture corpus was located in the bounded searches
already performed; this is not an evidence gap or blocker. The tracked
[manual capture scenarios](../docs/evidence/spec-068-capture-scenarios.md) remain
an optional guide if targeted corroboration is useful.

The required evidence remains reviewed native traces, pinned-source comparison,
and independent exact-byte fixtures/tests under `CONTRACT.md`. A capture, if
provided, is supplementary evidence for only the observed packet path and shape;
it does not replace native traces or fixture coverage. Keep capture provenance
and sensitive data handling separate from required fixture evidence. Do not
claim capture-derived interoperability, packet-boundary, or EOF behavior when
those properties were not established by the reviewed evidence.

## 9. Verification and stop conditions

While implementing, run focused public tests (`cargo test --test spec_068`,
`cargo test --test spec_010`, `cargo test --test spec_013`) and
`cargo test --test architecture`. Before completion run, all green and with no
new warnings:

```sh
cargo +nightly fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
make check
```

Run default/no-default/supported feature combinations separately where defined.
No fuzz smoke command is available; report that gate as unavailable. Record
local outcomes separately from hosted CI and fuzz assurance; optional captures
are not a required gate.

Stop and return to planning if a frozen owner contract/native trace contradicts
these steps, an admitted server child's boundary or terminal behavior remains
unestablished, a compound envelope requires changing another owner's wire
contract, optional capture evidence contradicts an expected fixture, or review
finds an additional build-12340 message/opcode absent from both references. For
that discovery, record evidence and coverage/inventory impact; create or update
a numbered spec under the canonical owner and create or revise its implementation
plan to freeze the contract and update the inventory. Resolve any resulting
SPEC-068 contract or acceptance changes outside implementation, then revise and
reapprove this plan. Do not implement the new codec under
SPEC-068 or resume affected work until required approvals are complete. Do not
weaken lint/architecture rules or mark unresolved/opaque-only rows complete.
Update `COVERAGE.md`, SPEC-068's fixture dossier, and `docs/bootstrap.md` only
during the later implementation. Do not alter SPEC-064's dossier or archived
spec as part of SPEC-068; its owner follow-up requires separate explicit
approval. Do not edit these records as part of this planning-only task. Archive only after every acceptance and
required evidence gate passes; no commits or consumer changes.
