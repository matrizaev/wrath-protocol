# SPEC-011: World framing and extended server headers

Status: implemented; native framing evidence and implementation gates closed.

**Planning/evidence status:** pure byte APIs and public fixtures are implemented.
Identity-verified build-12340 client disassembly confirms marked extended
server headers are accepted even when decoded size is at most `0x7FFF`; writer
output remains canonical. Native evidence is recorded in
[`docs/evidence/login-native-12340.md`](../../docs/evidence/login-native-12340.md).

Prerequisites: [SPEC-010](SPEC-010-world-opcode-catalogs.md). Numeric implementation order still applies.

## Goal

Read and write the unencrypted Wrath frame contract in both directions using pure byte APIs.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](../COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Client header is six bytes: u16 big-endian size including the four-byte opcode, then u32 little-endian opcode. Payload length is size minus 4; the client size field does not use the server's large-packet marker.
- Small server header is four bytes: u16 big-endian size including the two-byte opcode, then u16 little-endian opcode. Sizes through 0x7FFF use this form.
- Larger server sizes use a five-byte header: three big-endian size octets with bit 7 of the first octet set as a marker, followed by u16 little-endian opcode. Clear that marker before interpreting the 23-bit size. Reject size underflow and unencodable sizes; document acceptance of nonminimal large headers.
- Pure frame readers report complete frame length/consumed bytes or incomplete input. Exact-one-frame helpers reject trailing frames. Do not copy AzerothCore's 10240-byte client policy cap into the representable u16 wire range.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent zero-payload CMSG_CHAR_ENUM header: 00 04 37 00 00 00. Independent zero-payload SMSG_LOGOUT_COMPLETE header: 00 02 4D 00.
- At server size 0x8000 and opcode 0x1234, independent extended header is 80 80 00 34 12; test size 0x7FFF on the small side too.
- A synthetic nonminimal `SMSG_LOGOUT_COMPLETE` frame `80 00 02 4D 00` is accepted by the native message framing path; canonical output is `00 02 4D 00`.
- Test client sizes below 4, server sizes below 2, 23-bit overflow, every header/body split for client, small-server, and independent extended nonempty-body fixtures, extended-frame trailing rejection, concatenated frames, and high client opcode bits.

## Evidence record

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Reviewed two-source locations (comparison findings follow):

- `src/server/game/Server/WorldSocket.h: ClientPktHeader`
- `src/server/game/Server/Protocol/ServerPktHeader.h`
- `src/server/game/Server/WorldSocket.cpp: ReadHeaderHandler`
- `wow_world_messages/src/util/functions/shared.rs`

The mandatory review covered matching source declarations, Rust codecs/manual
helpers and tests, AzerothCore readers/writers, and identity-verified native
client instructions. Independent expected bytes and public tests are recorded
below and in the fixture README. `make check` passed before archival; local and
hosted verification status appears in [`docs/bootstrap.md`](../../docs/bootstrap.md).

## Implementation evidence update

Implemented in `src/world/framing/{mod.rs,error/mod.rs}` and exercised through
public `tests/spec_011.rs`. Fixture IDs and source review are recorded in
[`tests/fixtures/spec_011/README.md`](../../tests/fixtures/spec_011/README.md).

Mandatory two-source comparison at the pinned revisions found:

- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Server/WorldSocket.h::ClientPktHeader`,
  `src/server/game/Server/WorldSocket.cpp::ReadHeaderHandler` and
  `src/common/Utilities/ByteConverter.h::{EndianConvert,EndianConvertReverse}`
  establish client header widths, endian conversion and size-underflow check. `ClientPktHeader::IsValidSize`
  also imposes `<10240`; that is server policy, not copied as native u16
  representability. Server output is established by
  `src/server/game/Server/Protocol/ServerPktHeader.h::{ServerPktHeader,
  getHeaderLength,isLargePacket}` and `WorldSocket.cpp::Update`: encoded size
  includes opcode; `>0x7FFF` selects marked five-byte form. AC has no matching
  inbound server-header reader in these paths.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_world_messages/src/util/functions/shared.rs::{ClientHeader,ServerHeader}`
  agrees on field widths and endian order, but `ServerHeader::from_large_array`
  fails to clear marker bit. `helper/wrath/expected.rs::expect_server_message`
  selects that parser after reading the marker. `util/trait_helpers/wrath.rs::wrath_get_unencrypted_server`
  emits a five-byte extended header, but message-specific large backpatch paths
  in `smsg_compressed_update_object.rs::SMSG_COMPRESSED_UPDATE_OBJECT::write_unencrypted_server`
  and `smsg_compressed_moves.rs::SMSG_COMPRESSED_MOVES::write_unencrypted_server`
  overwrite four-byte placeholders instead of growing them to five; these are
  not expected fixtures. `traits/wrath.rs::ServerMessage::write_unencrypted_server`
  uses the generic helper. Inspected
  `util/functions/wrath/tests.rs` tests movement helpers, not frame headers; no
  matching exact-byte header test was found in inspected helper/dispatch paths.
- Independent literal fixtures `CLIENT-CHAR-ENUM`, `CLIENT-HIGH-OPCODE`,
  `SERVER-LOGOUT-COMPLETE`, `SERVER-EXTENDED-8000`, `SERVER-EXTENDED-BODY`,
  and boundary/underflow cases freeze selected layout. `SERVER-EXTENDED-NONMINIMAL` is a synthetic exact-byte
  regression for `SMSG_LOGOUT_COMPLETE`; native parser acceptance is independently
  established by the disassembly evidence below and in the native dossier.
- Native build-12340 evidence: identity-verified `WoW.exe` SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  binana profile revision `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf` labels
  `WowConnection::DoMessageReads` at `00467BA0..004680CA`. Instructions
  `00467DA9..00467DD5` choose the 3-byte size prefix solely from marker bit,
  clear that bit, decode 23-bit size and add 3; they do not reject small decoded
  sizes in extended form. The complete `80 00 02 4D 00` frame reaches the native
  message callback. `DoReads` at `00468A90..00468B23` dispatches message-type
  connections to this reader. Reproduction commands and interpretation are in
  [`docs/evidence/login-native-12340.md`](../../docs/evidence/login-native-12340.md).

The native evidence closes the nonminimal-header compatibility question. The
protocol reader accepts marked extended headers with any non-underflowing
23-bit message size; the writer remains canonical, and AzerothCore's server
writer continues to provide operational canonical-output evidence. The
wow_messages marker-bit parser defect remains corrected locally. No claim of a
native runtime injection/capture is made.
