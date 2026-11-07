# Known oracle defects and regression obligations

Companion to [CONTRACT.md](CONTRACT.md). Corrections here and in owning specs
override source-layout candidate appendices. This is a reviewed defect ledger,
not a claim that all oracle bugs have been found or that every owning codec
is implemented. Any unimplemented regression obligations remain required;
completion status is tracked in owning specs. ORACLE-002's regressions are
implemented and tested.
Durable literal inputs and per-case evidence status live under
[`tests/fixtures/`](../tests/fixtures/README.md). Saved source-conflict cases
under `unresolved/` must not be mistaken for accepted or rejected native bytes.

## Snapshot and review rules

- Current message reference: matrizaev/wow_messages commit
  `c649e09477528a36472f8c05baff60c0fc7db4d6` (`Fix Wrath monster movement codecs`).
  Verify any working copy against this exact revision; no branch name substitutes
  for the revision in an evidence claim.
- Independent source: AzerothCore
  `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Previous reference was `2d00529538f64ad12a84ae61be2ff07a4a3c566f`, a separate
  flag-if/else codegen branch, not the monster-move fix. Comparing both snapshots
  found only two changed `.wowm` files: `smsg_monster_move.wowm` and
  `smsg_monster_move_transport.wowm`. Login layouts, world opcode ownership,
  aliases, remaining `.wowm` layouts and update-field groups are unchanged.
  The changed movement declarations, nested record and fixture counts have been
  re-reviewed; generic generated-code behavior is not thereby verified.
- A fix in the reference does not establish a fix in this library. Each owning
  spec must add named public-codec regressions using independent expected bytes,
  plus its full branch/direction/error matrix, before completion.
- When a reference changes, compare definitions, nested helpers, generated
  readers/writers/size computations and tests. Do not replace revision strings
  without checking the affected contracts. Do not copy codegen's expanded
  selector lists as native validity restrictions or lose any-bit/negation rules.

## ORACLE-054: Achievement sentinel, calendar, and size discrepancies

Owner: [SPEC-054](implemented/SPEC-054-achievements.md). Reference status:
defective at pinned wow_messages revision
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Native dispositions and exact
source locations are recorded in the [evidence dossier](../docs/evidence/spec-054-review.md).

- Generated achievement arrays recognize only `0xFFFFFFFF`, while native
  handlers terminate on any negative signed i32. The generated progress-array
  helper converts flags with `u32 != 0`, losing the original word, and its
  writer emits only 0/1; native retains raw u32 flags. Local codecs preserve
  both native semantics.
- Generated calendar conversion validates civil fields. Native reads the
  packed u32 and extracts masked components, with all-ones component sentinels
  and no invalid-date rejection. Local `PackedCalendarTime` remains raw.
- Generated `size()` methods for all-achievement and inspect-achievement
  responses count completed IDs as four bytes, omit completed dates, and omit
  both four-byte sentinels, although generated writers emit those bytes. Local
  checked encoded lengths match output. Regression
  `achievement_data_length_counts_full_records_and_both_terminators` checks
  independent fixture lengths and bytes.
- Generated server-first reader uses one-byte link type and generic UTF-8
  CString handling; native reads u32 link and uses a 96-byte byte-string
  destination. Local codec follows native widths and bounded `WireCString`.

Pinned wow_messages tree has no matching standalone achievement tests or
fixtures; generated testcase rendering panics for the array fields. Local
regressions use independent literal fixtures. See SPEC-054 for implementation
status and explicit limits; this entry does not claim capture or fuzz evidence.

## ORACLE-002: Challenge result catalog and security state

Owner: [SPEC-002](implemented/SPEC-002-login-logon-challenge-replies.md).
Reference status: defective at the pinned message revision. Local codec and
ORACLE-002 public regressions are implemented under SPEC-002.

- **Missing result 19:** gtker `login/common.wowm` protocol-8 `LoginResult` and
  `version_8/cmd_auth_logon_challenge_server.rs` stop at 10. AC
  `AuthSession::LogonChallengeCallback`, `AuthSession.cpp:362`, actually writes
  `WOW_FAIL_UNLOCKABLE_LOCK`, defined as 19 in `Authentication/AuthCodes.h:48`.
  Complete reply is **`00 00 19`**, three bytes, not unsupported result or success.
  Supplemental Whoa `6923b07f6c6d3d923a20c9d866c7fcb3da443b17`,
  `src/net/grunt/Grunt.hpp::Result`, also names value 25 decimal, and its
  `CmdAuthLogonChallenge` takes the nonzero-result failure branch.
- **Independent-bit clearing:** gtker `version_8/security_flag.rs::clear_pin`,
  `clear_matrix_card`, `clear_authenticator` and the corresponding
  `CMD_AUTH_LOGON_CHALLENGE_Server_SecurityFlag` methods use `reverse_bits()`
  instead of complement. Starting at mask 07, clearing PIN sets mask to 00,
  not 06. The wrapper keeps matrix/authenticator optional records and writes
  their 13 bytes after mask 00, creating inconsistent mask/tail output.
  Its public `new(inner, ...)` can also construct inconsistent states.
  Do not copy these helpers or APIs; local immutable construction derives known
  presence bits from selected independent records.

Regression fixtures, covered by SPEC-002 public tests:
`CHALLENGE-FAIL-UNLOCKABLE`, `CHALLENGE-MASK-0` through `CHALLENGE-MASK-7` in
the [tracked dossier](../tests/fixtures/spec_002/README.md).
Mask 6 is the correct independently constructed matrix/authenticator output
when PIN is absent; do not require a speculative mutable flag API to test it.
The dossier records exact offsets, array bytes, source functions and lengths.
A temporary public-API probe replayed all eight literals and reproduced both
reference defects; it is not native-client evidence. Public codec regressions
for all eight masks and result 19 live in `tests/spec_002.rs`. AC only assigns
security masks 0 and 4, so its PIN/matrix serializer branches do not provide
all-mask evidence. Subsequent original native instruction review establishes
reserved `00`, three-byte nonzero-result failures, generator/prime lengths
0–255, independent blocks/high bits, and nonzero matrix count. [Native dossier](../docs/evidence/login-native-12340.md)
records stronger native evidence; SPEC-002 implementation and tests are
complete. No native execution or capture is claimed.

## ORACLE-003/004: Native proof tails and reconnect telemetry

Mandatory pins: wow_messages c649e09477528a36472f8c05baff60c0fc7db4d6 / AC
015976f5298ad374c4e6f8a8d22665946cb4ec32. Exact codecs/handlers compared in
[native dossier](../docs/evidence/login-native-12340.md). Identity-verified
original CmdAuthLogonProof008CC7A0 reads u16 only for result04; reconnect
CmdAuthReconnectProof008CCA50 reads u16 only for result0. `wow_messages`
universal failure padding is wrong: S01 success32/result04=4/otherfailure2; S03 success4/
anyfailure2. AC `HandleLogonProof`'s two padded failure branches emit result04;
version-invalid result09 is unpadded. No padded non-04 branch appears in that
handler. These exercised AC outputs agree with native; native evidence closes
unexercised result values. No optional-tail/EOF/buffer-length fallback. Native
ProveVersion reconnect branch
emits u8 K +K30-byte telemetry records (58+30*K); gtker zero-key constant and AC
fixed58 receive struct are incomplete, not native absence evidence.

[Logon IDs/matrix](../tests/fixtures/spec_003/README.md),
[reconnect IDs/matrix](../tests/fixtures/spec_004/README.md): former version-fail
observations now accepted2-byte/padded-trailing regressions, plus result04
contrast and unequal K2/K255 records. Native client survey04 applicability is
separately established by original writers despite missing protocol8 export.
Instruction/source review, not native execution or local codec tests.

## ORACLE-005: Realm enclosing boundary and metadata loss

Reference realm reader ignores advertised u16 region/padding and uses closed
Bool/type/category/population abstractions; footer writer always0 loses AC0010.
Original CmdRealmList008CC250 preserves raw metadata/float words, flag04 selects
build, native string capacity256 yields field-specific255 bound. Protect footer
from nested reads, validate count feasibility, require exact advertised body.
[Native/source comparison](../docs/evidence/login-native-12340.md),
[REALM-* / L005-* literal expectations and public regressions](../tests/fixtures/spec_005/README.md).
SPEC-005 codecs and exact-byte tests are implemented. No application population/lock/build eligibility filters.

## ORACLE-009: Primitive string, calendar and NamedGuid helpers

[Detailed mandatory/native comparison](../docs/evidence/wire-primitives-12340.md)
records exact helper files/functions. Sized-NUL helper subtracts1 unchecked,
allocates before feasibility and interprets terminator through panicking Bool;
unsized helper hides256 cap and can discard bytes without validating NUL.
Use distinct raw WireCString/WireSizedNul and shared bounded readers.
Calendar helper treats high8 as civil year; original WowDecodeTime0076C970 /
WowEncodeTime0076CA50 uses five-bit year, component all-ones sentinels and retains
high bits. Raw calendar words need no Gregorian validation. NamedGuid's
nonzero→unprefixed UTF8 name is false for native Wrath chat; SPEC-044 owns
context/GUID-kind u32-sized spans, no generic NamedGuid primitive.
[49 P009-* literals](../tests/fixtures/spec_009/README.md) include corrected
canonicalization/raw calendar/sized-string regressions. SPEC-009 implements the
public primitive codecs; `tests/spec_009.rs` covers all49 literals, independent
writes, canonical output, boundaries and arbitrary/structured inputs. Fuzz
infrastructure remains absent; property tests are not fuzz assurance.

## ORACLE-013: Compressed-movement inflated prefix

Owner: [SPEC-013](implemented/SPEC-013-compression-and-compound-envelopes.md).
Reference status: gtker generated reader conflicts with build-12340 client;
AzerothCore has no `SMSG_COMPRESSED_MOVES` writer. SPEC-013 implements native
inflated-prefix handling and records the correction in `P013-CM-GUID-BOUNDARIES`.

- `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm:27–33`
  declares a `u32 size` before mini records for both move packets.
  `wow_world_messages/src/world/wrath/smsg_compressed_moves.rs::read_inner`
  reads outer inflated size, inflates, then reads a second u32 before mini
  records. Its compressed tests are tagged 1.12 and do not establish Wrath bytes.
- Original build-12340 client registration in
  `CGUnit_C__Initialize` (`0x7428F9–0x742913`) maps `0x02FB` to compressed
  wrapper `0x716AD0` and `0x051E` to uncompressed wrapper `0x716AF0`; both call
  `0x7169A0` with mode 1/0. The shared handler reads one leading u32. Mode 1
  uses that value as inflated-output size, inflates remaining zlib input, and
  begins its record loop at inflated offset 0. Mode 0 instead replaces the loop
  extent with actual bytes remaining after the word. The loop at
  `0x716A32–0x716A78` reads each u8 mini length then dispatches those bounded
  bytes through `NetClient__ProcessMessage`; it does not consume an inner u32.
  Therefore `SMSG_COMPRESSED_MOVES` is
  `u32 inflated_length + zlib(MiniMoveMessage[*])`, not
  `u32 inflated_length + zlib(u32 mini_region_length + MiniMoveMessage[*])`.
- Local contract: compare actual inflated output with the leading declared
  length; parse mini records from byte 0; reject malformed/trailing zlib input
  and child-boundary failures. Preserve caller output-limit exhaustion as a
  distinct error. Independent `P013-CM-GUID-BOUNDARIES` proves the first
  inflated byte is the first mini length and agrees semantically with
  `P013-MM-GUID-BOUNDARIES`. No AzerothCore writer or Wrath capture is available
  for this opcode; native receiver disassembly is the direct layout evidence.

## ORACLE-037: Open-window tail and close-result width

Owner: [SPEC-037](implemented/SPEC-037-trade.md).
Reference status: defective at the pinned message revision; local correction is implemented and covered by independent public fixtures.

- gtker `world/trade/smsg_trade_status.wowm` and
  `world/wrath/smsg_trade_status.rs::{read_inner,write_into_vec,size}` omit the
  trade-ID word on status 2 OPEN_WINDOW, emitting/sizing four bytes.
  AC `WorldSession::SendTradeStatus`, `TradeHandler.cpp:35–62`, writes status u32
  followed by trade-ID u32 for that branch; `HandleBeginTradeOpcode` exercises
  it for both peers. The applicable pre-4.2.2 WowPacketParser
  `TradeHandler::HandleTradeStatus` also reads that word. Correct body length is
  **8**; missing selected word is truncation, not a valid status-only reply.
- The same gtker reader reads CLOSE_WINDOW inventory result u32 then **`as u8`**
  before converting to InventoryResult; its `util/functions/base.rs::read_bool_u8`
  **panics** on target-error octets other than 0/1 (`invalid integer for bool: 254`
  for FE), rather than preserving them or returning a typed error. AC explicitly
  writes uint32 result, uint8 target-error,
  uint32 limited-item ID (native passes it to the item DB lookup). Retain all
  bits of those non-layout scalars. An unknown inventory-result value does not
  select an unknown tail or justify narrowing.

Required independent regressions:

```text
TRADE-STATUS-02: 02 00 00 00 44 33 22 11
TRADE-CLOSE-RAW: 0c 00 00 00 04 01 00 00 fe 88 77 66 55
```

The first carries trade ID 11223344. The second carries inventory result
00000104 (not 04), target-error FE and limited-item ID 55667788. They are
synthetic representation tests, not claims that native servers emit those raw
values.
Native build-12340 `CGTradeInfo__OnTradeStatus` and its initialized selector
and jump tables establish status-1 full GUID, status-2 trade ID, status-12
u32/u8/u32, and status-22/23 slot tails. Direct PE table extraction corrected
an earlier provisional inversion: selector 11 is no-tail; selector 12 takes the
close tail. This agrees with wowdecomp, AzerothCore and applicable WPP; no
native status-layout discrepancy remains.

SPEC-037 implements the correction and all eleven other trade rows. Its tracked
dossier contains 44 independent fixtures, including all status/error cases,
all client request bodies, and zero/one/two-record extended updates. Native
extended-update input is a 21-byte prefix plus zero or more 73-byte records to
the enclosing message end; fixed-seven wow_messages/AC output is not a native
validity cap. Full source review and evidence limits are in
[the dossier](../tests/fixtures/spec_037/README.md). Temporary public-API probing
reproduced the reference's short OPEN_WINDOW write, narrowed inventory result,
and FE Bool panic; panic catching was limited to external research.

## ORACLE-014: Auth response shapes and addon records

Owner: [SPEC-014](implemented/SPEC-014-world-authentication-and-addons.md). Local codecs and public regression tests are implemented. Authentication compression routes through `world::envelope`; local `make check` passes. Hosted CI has not run.

The pinned Wrath declarations/codecs are incomplete for exercised build-12340 behavior:

- `smsg_auth_response.wowm` and `wow_world_messages/src/world/wrath/smsg_auth_response.rs::read_inner` require 10 bytes after AUTH_OK and only support queue's 5-byte tail. Native `RealmConnection__HandleAuthResponse` (`0x00464640–0x00464725`) reads result u8; complete AC writer forms include AUTH_OK with no tail or 10 bytes in 4/1/4/1 order, and AUTH_WAIT_QUEUE with queue-position u32 + migration u8, or the same 10-byte success block followed by that 5-byte queue block. AC `WorldSession::SendAuthWaitQueue` writes result-only AUTH_OK and 5-byte WAIT_QUEUE; `WorldSessionMgr::AddQueuedPlayer` uses `WorldSession::SendAuthResponse(AUTH_WAIT_QUEUE,false,position)`, which writes the full 15-byte tail. Thus native/AC-emitted AUTH_OK length 1 and queue body length 16 contradict the pinned generated reader's mandatory/maximum sizes. Native checks only minimum bytes before consuming fields and does not enforce exact EOF; its permissive handling of partial/trailing bytes does not prove those are valid forms. Local codec follows complete writer shapes and strict exact boundaries.
- AC `SharedDefines.h:3585–3589` assigns `AUTH_FAILED=0x0D` and `AUTH_SYSTEM_ERROR=0x11`; pinned wow_messages `smsg_auth_response.rs::SMSG_AUTH_RESPONSE::as_int` maps `AuthFailed=13` and `AuthSystemError=17`. SPEC-014 retains independent result-only regressions for both, preventing a result-selector mix-up. AC `WorldSession::SendAuthResponse(AUTH_SYSTEM_ERROR,false)` writes result plus 10 success fields and 5 queue fields (16-byte body). Native auth-response handler selects optional tail parsing only for AUTH_OK and AUTH_WAIT_QUEUE; it does not parse this error tail. SPEC-014 preserves this observed AC writer extension as named fields solely for byte fidelity; it does not claim native semantic consumption or generalize tail to other results. `WorldSocket::SendAuthResponseError` separately writes one-byte result errors. In AC's non-cluster path `_authCrypt` initializes after account lookup and before post-account auth errors; unknown-account response precedes initialization. `WorldSocket` queues output according to `_authCrypt.IsInitialized()`, so auth-error frame encryption is path-dependent and separate from body layout.
- Wrath `SMSG_ADDON_INFO` wowm uses `AddonArray`; generated Rust writes fixed 8-byte records, hardcodes banned count to zero, and `read_inner` panics. This is contradicted by native `ClientConnection__HandleAddonInfo` (`0x00464410–0x00464457`) delegating to reader `0x005F79A0`, and AC `WorldSession::SendAddonsInfo`. There is no on-wire addon-record count: native iterates contextual local addons. Each record has state u8, raw uses-CRC/key selector u8, optional key selector u8, optional 256-byte key, u32 update flag, URL selector u8, and optional CString. Native helper `0x0047B480` reads URL through a 256-byte destination; a well-formed URL whose NUL fits that capacity has at most 255 URL octets. This does not claim explicit native rejection of longer strings. AC writer sets URL selector to zero for enabled addons and one for disabled addons; its nonzero branch emits empty CString. Nonempty URL output is native-reader evidence, not exercised AC output. A u32 banned count follows; each banned record is 44 bytes: u32 ID, 16-byte name hash, 16-byte version hash, u32 timestamp, u32 banned status. AC writer and native reader agree on key/update/ban widths and conditions. Native's trailing-byte behavior remains unestablished; local decoder follows shared exact-boundary contract.
- For `CMSG_AUTH_SESSION`, native `RealmConnection__HandleAuthChallenge` (`0x00464830–0x00464A3D`) emits build `0x3034`, a 20-byte proof and invokes `GetAddOnInfoRequest` (`0x005F5440–0x005F5612`). Native helper branches to its epilogue without writing any addon suffix when global word `0x00C24928` is zero or has its low bit set (`0x005F5450`/`0x005F5458` → `0x005F5608`); that word's container representation is unresolved. Otherwise it emits the record-shaped stream: u32 addon count, repeated NUL-terminated name + u8 + u32 + u32, then u32 current time, with a declared expanded-size word and compressed bytes. Inflated length is `8 + Σ(name_octets + 10)`; core body length is `56 + account_octets + 1`; the present-suffix form adds four declared-size bytes plus compressed bytes. Native disassembly reviewed so far does not show an explicit zero-size word. AC `WorldSession::ReadAddonsInfo` returns when size is zero, and wow_messages skips decompression for zero; these are implementation evidence, not native evidence. Static disassembly does not establish server acceptance of arbitrary trailing tails. AC and native treat account as C-string bytes; pinned generated Rust converts it to UTF-8, so the local codec retains raw bytes. The 3.3.5 wowm intentionally exposes compressed bytes, not typed addon records; older-build AddonInfo source fixtures are not Wrath evidence.

Native image provenance: build-12340 client SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; radare2 5.5.0. AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`; wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6`. Disassembly/source observations are not execution or packet captures. [Twenty-six synthetic literals](../tests/fixtures/spec_014/README.md) are exercised by public tests in [`tests/spec_014.rs`](../tests/spec_014.rs), covering independent reads/writes, exact lengths, result and selector branches, raw bytes, prefix/trailing errors, count feasibility, string/compression boundaries, caller output limits and arbitrary input. These are not captures. Local `make check` passes formatting, Clippy, all tests/doctests (including architecture checks), and warning-denied rustdoc. Hosted CI has not run; no fuzz assurance is claimed.

## ORACLE-015: Character creation outfit byte is not constant

Owner: [SPEC-015](implemented/SPEC-015-character-screen.md). Local codec and
named public regression are implemented. Mandatory pins: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

- `world/character_screen/cmsg_char_create.wowm:46–59` specifies `outfit_id = 0`.
  Generated `world/wrath/cmsg_char_create.rs::{read_inner,write_into_vec,size}`
  reads/discards the byte, writes constant zero and accounts for one byte. No
  Wrath fixture is attached; the earlier declaration's fixture is Vanilla.
- AC `WorldSession::HandleCharCreateOpcode`, `CharacterHandler.cpp:275–288`,
  reads raw `CharacterCreateInfo::OutfitId`, declared `uint8` in
  `Server/WorldSession.h:362`. No wire constant validation occurs.
- Original build-12340 `ClientServices__RequestCharacterCreate`
  (`0x006B1620–0x006B1785`) serializes input bytes `+0x30..+0x38`; instructions
  `0x006B173F–0x006B1747` load outfit from `+0x38` and call byte writer
  `0x0047AFE0`, without substituting zero. Client SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  static instruction review, not capture/execution evidence.

Preserve raw outfit `u8`; UI/default choices are not wire constraints. Independent
`S015-0036-CS-CMSG_CHAR_CREATE-RAW-OUTFIT`, 11 body bytes:

```text
58 00 fe fd fc fb fa f9 f8 f7 a5
```

Named `char_create_preserves_nonzero_outfit_instead_of_treating_it_as_reserved`
in `tests/spec_015.rs` asserts independent reads/writes, exact length, every
prefix/tail failure, and all 256 outfit bytes. This also fixes the initial local
codec's unsupported constant rejection. Values are synthetic, not a claim that
normal native UI emits every outfit byte. [Fixture dossier](../tests/fixtures/spec_015/README.md).

## ORACLE-018: MovementInfo fall-time type and jump-slot labels

Owner: [SPEC-018](implemented/SPEC-018-movement-info.md). Shared codec and public
regressions are implemented in `tests/spec_018.rs`: integer fall time/ordered
slots, four-byte pitch size, all branch combinations and raw mask preservation. References: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, build-12340 client
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

- Pinned `common_movement_3_3_5.wowm` and generated Wrath codec type fall time
  as f32. AC `MovementInfo::fallTime` is u32 and `ReadMovementInfo` reads it as
  u32. Native client reader `0x004F4D40` uses `CDataStore::Get(uint32_t*)`
  (`0x0047B3C0`) for the always-present word; `CMovementShared__UpdateFallState`
  (`0x00988990`) stores it as integer `FallTime`. Model lossless raw u32, not a
  numeric f32. The generated `MovementInfo_MovementFlags::size` reports 10 bytes
  for the pitch branch although reader/writer process one f32 (4 bytes), so
  `MovementInfo::size` overstates that branch by 6 bytes. Generated flag
  `clear_*` helpers use `reverse_bits()` rather than complement masks; do not
  copy them or their value-transform APIs.
- Middle jump fields disagree by name/order: AC `ReadMovementInfo` names sine
  then cosine; pinned wow_messages declaration and generated I/O both name
  cosine then sine. Native reader `0x004F4D40` reads four f32 words
  z/A/B/XY, and outgoing writer `0x004F4ED0` writes same physical order. Native
  `GetMoveStatus` helper `0x00987140` obtains A/B from movement-state offsets
  `+0x70/+0x74`; no inspected native routine names them sine/cosine. Do not
  declare either oracle's labels native fact or call either field order a
  proved wire defect. Expose ordered raw slots A/B.
- Native writer is reached through outgoing builder `0x007164B0` from
  `0x0071EF80`; `ClientServices__Send` (`0x006B0B50`) forwards resulting
  CDataStore. This and `CGUnit_C__OnMoveEvent` establish C→S and S→C use of the
  shared record. AC anti-cheat flag removals occur after parsing and are not
  wire validation. Native reader does not establish exact EOF; local enclosing
  codecs apply the shared exact-boundary rule.

[Native/source dossier and synthetic candidates](../tests/fixtures/spec_018/README.md)
retain both slot-value fixtures without calling either a capture or malformed
input. No native execution is claimed.

## ORACLE-019: Missing swim/fly transition update body and MSG direction review

Owner: [SPEC-019](implemented/SPEC-019-player-movement.md). Local24 codecs and
28 public tests implemented. Same pinned wow_messages/AC revisions and native
image identity as ORACLE-018. [Per-row dossier](../tests/fixtures/spec_019/README.md)
records sources, instruction ranges, all conditional fixtures and limitations.

-034A has no pinned gtker Wrath body; AC names it but registers Handle_NULL.
  Original client007424E5 registers00741B60. Callback reads packed mover GUID
  and calls00740D30, which reads MovementInfo before dispatch. Byte map00741209
  selects case00740FE8, calling006EF1C0–006EF220: state comes from parsed extra
  flag4000, with no extra boolean/counter/speed read. Implement S→C packed GUID
  +MovementInfo, not a catalog-only exclusion or guessed client echo. No AC
  sender or gtker body agreement is claimed. Named regression
  `transition_native_server_receiver_admission_and_no_guessed_client_direction`,
  fixture base `S019-034A-SC`, checks all130 nested shapes,4000 on/off and
  unknown adjacent bits, exact lengths/truncation/trailing and wrong C→S lookup.
- Other23 ordinary MSG body declarations agree on packed GUID +MovementInfo
  in both directions. Independent native send operands and receiver cases,
  shared AC receiver/broadcast, counter/speed selector exclusions and native
  packed/record helpers close direction review. SPEC-018 corrections remain
  required: integer fall time, raw jump slots A/B and four-byte pitch sizing.
  Independent `S019-OPCODE-{CS,SC}-S018-MI-SHAPE-*` read/write/length/prefix/
  trailing fixtures and each `*_both_directions` test exercise corrected body
  codecs. Do not reuse older-build client layouts without outer mover GUID.

No capture, native execution or exact native EOF assurance is claimed. Fuzz
infrastructure/hosted CI remain unavailable; local `make check` passes.

## ORACLE-020: Missing transition commands, pitch ACK and collision update

Owner: [archived SPEC-020](implemented/SPEC-020-movement-control-and-acknowledgements.md).
All80 admitted opcode rows /81 directions implemented;18 reviewed catalog-only
nonblocking rows are not codec coverage. Pinned
wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` supplies no bodies
for033E/033F/045D/0518. AC pin remains
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; native build12340 image identity,
exact functions, source gaps and independent fixture IDs are preserved in
[native endpoint review](../tests/fixtures/spec_020/native-controls.md).

-033E/033F native `OnForceMoveChange` reads packed mover GUID and u32
counter only (5–13 canonical bytes). Enable/disable comes from opcode, not an
extra boolean. AC has server registrations but no exercised writer found.
-045D native pitch sender and AC `HandleForceSpeedChangeAck` agree on packed
GUID, u32 counter, corrected MovementInfo, one f32 rate (39–105). Missing gtker
declaration is not grounds for exclusion or use of full GUID.
-0518 native `OnSpeedChangeEvent` and AC0517 ACK broadcast agree on packed
GUID, MovementInfo, one f32 height (35–101). Unlike0516/0517, no counter.
S→C admitted; MSG name does not establish a client sender.

Named public regressions in `tests/spec_020_controls.rs` cover both transition
opcodes, pitch ACK and no-counter collision update. Independent fixture bases
`S020-{033E-SC,033F-SC,045D-CS,0518-SC}` plus all130 SPEC-018 literal shapes
exercise bytes, lengths, every prefix/tail, direction, raw bits, canonical GUIDs,
boundaries and arbitrary/structured input. No source-generated expected bytes,
capture, native EOF or fuzz assurance claim. [Final contracts](../tests/fixtures/spec_020/contracts.md)
and [bounded endpoint review](../tests/fixtures/spec_020/catalog-review.md) close
remaining scope. Further native/source corrections are implemented:
- EC/ED require outer packed mover GUID;02CA/0346/038D also omit it in gtker.
- F0/F6/02CF/02D0/02D1/0345/0382/0384 use packed, not full, GUIDs.
- 0345 apply tail is native float0/1 (3F800000 for true), not integer Bool32;
  other flag ACK tails preserve raw float words as well. Regression
  `flag_ack_float_one_is_not_integer_bool32_and_guid_prefix_regressions`.
- 0159 preserves raw zero/nonzero octets rather than closed Bool. Regression
  `metadata_bodies_have_raw_noncanonical_control_byte_and_independent_widths`.
- Missing CD/CF/D1/D3/D5/D8 speed updates and D9/0341/0342 movement updates
  are admitted S→C from original receivers. No guessed C→S body follows.
The per-kind independent fixture/prefix/raw-bit/property matrix in
`tests/spec_020_complete.rs` covers these corrections across all130 nested shapes.
No canonicalization of application values, frame/runtime ownership or dependency added.

### ORACLE-020-COMPUTED: Native charm-port sender missed by literal screening

The initial local00E0 exclusion was wrong, not a verified absence in the native
client. Both source pins lack a body (AC has NULL); original `charmport`
registration00407891→004071F0 sets EAX1, then00406F90 computes00C6+001A
at00407159..00407163.00407187 writes00E0,00407194/004071A5 append XYZ/
orientation float words,004071B1 sends through00406F40→00632B50. Admit C→S
exact16-byte four-float body, no GUID/map/counter/M. No two-source body agreement
or native exact-EOF claim. Full identity, instruction/dataflow and remaining18
exclusion recheck: [correction dossier](../tests/fixtures/spec_020/native-computed-opcodes.md).
Public `CmsgMoveCharmPortCheat`, independent `S020-00E0-CS-COMPUTED-CONSOLE`
fixture, named `computed_native_charmport_opcode_has_typed_four_float_body_regression`
and arbitrary/structured properties implement correction. Literal misses, names
and generic allowlists alone never close computed-opcode paths.

## ORACLE-025: Values type requirement, partial GUID panic, and record ranges

Owners: [SPEC-025](implemented/SPEC-025-update-field-catalog-and-masks.md),
[SPEC-026](implemented/SPEC-026-object-update-and-destruction.md).
Pinned wow_messages common update-mask macro requires field2 OBJECT_FIELD_TYPE
on every mask, including VALUES deltas; otherwise it returns `Missing object TYPE`.
AC `Object::BuildValuesUpdate` selects changed/notified fields without requiring
field2, so ordinary sparse updates need not repeat type. Keep a raw sparse
UpdateFields core independent of type; never synthesize missing type, reject
valid deltas or introduce a caller-owned object cache into protocol decoding.

`helper/update_mask_common/inners.rs::get_guid` also unwraps a missing upper word
when lower exists. Low-only mask is a structurally valid partial field, not a
complete GUID. Its named getter must return typed `PartialField`; high-only
presence must not silently become None. Both absent is None, both present is
one low/high little-endian GUID. No partial state is fabricated by whole-field
setters: prepare both words and capacity before mutating.

The same pinned Wrath helper has over-wide record search ranges:
`VisibleItemIndex::last()` returns `first + 2` for a two-word record, and
`SkillInfoIndex::last()` returns `first + 3` for a three-word record. Their
`from_range` readers consume only their expected two/three words, but the
inclusive map range also captures the next record's first word when present.
Local array views enforce exact strides and do not copy that range.

Native build-12340 `0x004D3F10` rejects mask counts above 42; `0x004D53C0`
scans only the selected object field count, with maximum observed count 1326.
The pinned wow_messages generic helper reads any u8 count up to 255 and parses
all set bits; it does not enforce the native count limit. Local SPEC-025 caps N
at 42 and preserves all mask-representable indices 0..=1343, K<=1344, maximum
raw subrecord length 5545. This type-independent raw preservation does not
claim the native client scans/applies tail bits above an object's field count.

[Core dossier](../tests/fixtures/spec_025/README.md) freezes 17 literal cases,
including native max-count/index, count-43 rejection, packed-neighbor bytes,
padding canonicalization and explicit zero. [Complete
VALUES bodies](../tests/fixtures/spec_026/README.md) freeze
`OBJECT-VALUES-NO-TYPE` (17 bytes) and `OBJECT-VALUES-PARTIAL-GUID` (21 bytes).
Public pinned-reference probing reproduced the no-TYPE rejection and
`object_guid()` unwrap panic. These are synthetic structural regression bytes,
not native captures or claims that AC normally changes GUID halves
independently. The [SPEC-025 review](../tests/fixtures/spec_025/source-review.md)
closes catalog span/type and native mask-bound review without claiming field
semantics; remaining packet update branches are implemented and reviewed by SPEC-026.

## ORACLE-021: Monster movement defects fixed in the reference

Owner: [SPEC-021](implemented/SPEC-021-monster-and-spline-movement.md).
Local codecs/regressions implemented in `tests/spec_021.rs`; `make check` passes.
Reference `c649e09477` fixes older monster defects but still has count-zero path,
02C9 outer-GUID and031A GUID-packing discrepancies. [Final source/native contracts](../tests/fixtures/spec_021/contracts.md)
and [literal/endpoint review](../tests/fixtures/spec_021/native-review.md) record corrections.

-02C9 `CMSG_MOVE_SPLINE_DONE`: gtker omits outer packed mover GUID in declaration,
reader/writer/size. Native71F229→71EFAC→7164B0→4F4ED0 then71F257, and AC
TaxiHandler.cpp204..216 agree on packed GUID + MovementInfo + u32 spline counter.
Regression `spline_done_outer_packed_guid_then_all_130_nested_shapes_then_counter_regression`;
fixture base `S021-02C9-CS`,35..101 canonical bytes.
-031A `SMSG_SPLINE_MOVE_ROOT`: gtker declares full GUID8; native741C3F→76DC20
and AC Unit.cpp14514..14516 use packed GUID1..9. Regression
`root_is_packed_pitch_native_admitted_and_sync_float_precedes_guid`, fixture
`S021-031A-SC`, sparse `05 11 33` and zero/full masks.
-045E native/AC body admitted; gtker lacks declaration. Packed GUID + f32,
`MM-PITCH-RATE`; no guessed counter or application rate validation.
-Zero counts in either mode require one full vector; pinned helper's empty path
branch is not native-correct. `MM-LINEAR-ZERO` and `MM-CATMULL-ZERO-NATIVE-READ`
are independently read/written, with missing-vector/trailing/count regressions.

Older defects and required contracts (now exercised locally):

| Previous defect | Required local contract / regression |
| --- | --- |
| STOP still had a movement tail | STOP ends at selector; reject appended tail and require movement data for non-STOP selectors; `MM-STOP` |
| Transport seat omitted | Signed `i8` seat follows transport packed GUID and precedes unknown byte; `MM-TRANSPORT-STOP` |
| ENTER_CYCLE selected animation; animation ID was `u32` | Only ANIMATION selects `u8` ID + `u32` start time; `MM-ENTER-CYCLE`, `MM-ANIMATION` |
| Smooth paths passed through packed-path helper | Either FLYING or CATMULLROM selects count full vectors; test each bit, both and unrelated bits; `MM-FULL` |
| Packed offsets decoded without correct sign/fraction semantics | Full destination first, then signed 11/11/10-bit quarter-unit midpoint offsets; `MM-LINEAR-SIGNED` |
| Count/allocation or tail handling relied on permissive helpers | Check count arithmetic and remaining bytes before allocation; every strict prefix, oversized count, trailing bytes and failed-write effects |
| Linear count-zero helper omitted destination | AC `WriteLinearPath` writes destination unconditionally after count; native `CGUnit_C__OnMonsterMove` reads three floats unconditionally in packed mode. The path region is 16 bytes at count zero, not 4; `MM-LINEAR-ZERO`. Do not reuse the pinned helper's empty-vector branch unchanged. |

Reference evidence:

- `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:31–70`;
  eight attached Wrath fixtures.
- `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move_transport.wowm:21–42`;
  one attached signed-seat/STOP fixture.
- `wow_world_messages/src/world/wrath/monster_move_data.rs`,
  `smsg_monster_move.rs`, `smsg_monster_move_transport.rs`;
  `wow_world_messages/src/util/functions/wrath.rs` and `wrath/tests.rs`.

Independent evidence:

- `src/server/game/Movement/Spline/MovementPacketBuilder.cpp`:
  `WriteCommonMonsterMovePart`, `WriteStopMovement`, `WriteLinearPath`,
  `WriteCatmullRomPath`, `WriteCatmullRomCyclicPath`, `WriteMonsterMove`.
- `src/server/game/Movement/Spline/MoveSplineInit.cpp:114–170`: prefix and seat.
- `src/server/game/Movement/Spline/MoveSplineFlag.h`: ANIMATION,
  ENTER_CYCLE, Mask_CatmullRom and `uint8 getAnimationId()`.
- `src/server/shared/Packets/ByteBuffer.h:494–501`: XYZ packing formula.

Required representation separates STOP from moving variants, packed destination
and offsets from full-vector nodes, and independently selected animation and
parabolic tails. It must not treat raw flags as mutually exclusive selectors.
Create-object spline data (`PacketBuilder::WriteCreate`, SPEC-026) is a different
wire structure, not reusable MonsterMoveData.

Native `CGUnit_C__OnMonsterMove` resolves packed linear count zero: it reads a
full destination after count, matching AC `WriteLinearPath`; see `MM-LINEAR-ZERO`.
The native handler also reaches count-at-most-one processing for packed and full
paths. For CatmullRom cyclic paths, AC includes one fake point in count (last
zero point for ground, first point for flying); native reads counted vectors,
then cyclic processing copies internal points without additional wire reads.
For smooth count zero, native reads one initial full vector before its
count-at-most-one branch; `MM-CATMULL-ZERO-NATIVE-READ` freezes this 12-byte
conditional region. AC normal sender applicability is resolved: `MoveSplineInit::Launch`
validates `args.path.size() > 1`; CatmullRom storage is `path_size + 2` points
(noncyclic) or `path_size + 3` (cyclic), while `WriteCatmullRomPath` emits
`point_count - 3`, so normal output counts are at least one and two respectively.
The unresolved no-node fixture was derived from the low-level writer formula but
is unreachable through validated Launch and is not a normal AC packet shape.
No native server-side writer is claimed. SPEC-018 separately resolved integer fall-time/physical jump slots; its trig
labels remain unknown. SPEC-021's pitch-rate slot is admitted by native/AC above.

### Independent monster-move body fixtures

All are hand-constructed from the reviewed field tables and packing arithmetic,
not copied from oracle encoders or captures. Target build 12340, S→C. Bytes are
payloads only; opcode/header bytes belong to framing tests. Chosen nonzero
unknown byte is retained metadata, not an imposed constant. Packed GUID zero
uses a single zero presence mask.

#### MM-STOP — opcode `0x00DD`, 19 bytes

Mover 0, unknown `0x5A`, start `(1,2,3)`, spline ID `0x11223344`, STOP.

```text
00 5a
00 00 80 3f 00 00 00 40 00 00 40 40
44 33 22 11
01
```

#### MM-TRANSPORT-STOP — opcode `0x02AE`, 21 bytes

Mover/transport 0, seat -2, unknown `0x5A`; remaining fields match MM-STOP.

```text
00 00 fe 5a
00 00 80 3f 00 00 00 40 00 00 40 40
44 33 22 11
01
```

#### MM-ENTER-CYCLE — opcode `0x00DD`, 43 bytes

Start `(10,11,12)`, ID `0x11223344`, NORMAL, flags `0x00100000`, duration
`0x01020304`, one destination `(14,15,16)`. No animation bytes.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 00 10 00
04 03 02 01
01 00 00 00
00 00 60 41 00 00 70 41 00 00 80 41
```

#### MM-ANIMATION — opcode `0x00DD`, 48 bytes

Same common fields and destination; flags `0x00200000`, animation ID `0x6B`,
start time `0x11223344`. Exactly five extra animation bytes.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 00 20 00
6b 44 33 22 11
04 03 02 01
01 00 00 00
00 00 60 41 00 00 70 41 00 00 80 41
```

#### MM-LINEAR-SIGNED — opcode `0x00DD`, 47 bytes

Same common fields; flags 0, duration `0x01020304`, count 2, destination
`(14,15,16)`, one packed offset `(-0.25,1.5,-128)`. Quantized components
`(-1,6,-512)` give word `0x800037FF`. Relative midpoint is `(12,13,14)`;
the optional absolute observation is `(12.25,11.5,142)`, not the stored offset.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 00 00 00
04 03 02 01
02 00 00 00
00 00 60 41 00 00 70 41 00 00 80 41
ff 37 00 80
```

#### MM-FULL — opcode `0x00DD`, 55 bytes

Same common fields; FLYING flags `0x00002000`, duration `0x01020304`, count 2,
full vectors `(1.25,-2.5,3.75)` and `(-4,5.5,-6.25)`. Replacing flag word with
`00 00 04 00` (CATMULLROM) or `00 20 04 00` (both) keeps this exact path tail
and size. Add unrelated bits without changing the selected path layout.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 20 00 00
04 03 02 01
02 00 00 00
00 00 a0 3f 00 00 20 c0 00 00 70 40
00 00 80 c0 00 00 b0 40 00 00 c8 c0
```

## ORACLE-022: `MSG_MOVE_TELEPORT` native S→C and reviewed C→S exclusion

Owner: [SPEC-022](implemented/SPEC-022-world-transfer-and-teleports.md); opcode catalog
correction belongs to implemented SPEC-010. Native target: build-12340 client
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
reviewed with Binana profile `3.3.5a-windows-386` and radare2 5.5.0.
References: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` and
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.

- Native `CGUnit_C__Initialize` (`0x00742220–0x00742BA3`) registers opcode
  `0x00C5` at `0x00742354` to callback `0x00741B60`. Callback reads packed GUID
  using `0x0076DC20`, resolves the unit, and dispatches to
  `CGUnit_C__OnMoveEvent` (`0x00740D30`); that handler invokes native
  `MovementInfo` reader `0x004F4D40`. This establishes native S→C direction and
  outer field order packed GUID then MovementInfo. It does not establish native
  exact-EOF behavior.
- AC `Unit::SendTeleportPacket`, `src/server/game/Entities/Unit/Unit.cpp:15985–16001`,
  constructs `MSG_MOVE_TELEPORT`, writes `GetPackGUID()` and
  `BuildMovementPacket`, then calls `SendMessageToSet`. The builder's fields
  match SPEC-018's MovementInfo layout. `WorldPacket` capacity 38 is reserve
  capacity, not fixed body size. AC's opcode table marks inbound handling
  STATUS_NEVER/Handle_NULL; that does not negate the server writer.
- Pinned gtker `msg_move_teleport.wowm` comment says “There does not appear to
  be a client version of this MSG,” but declares `cmsg`; generated Wrath opcode
  dispatch routes `0x00C5` through `ClientOpcodeMessage`. Its
  `msg_move_teleport_server.rs::read_inner` parses packed GUID + MovementInfo
  and accepts body sizes 31–97. Layout and size range agree with native
  MovementInfo (30–88 bytes) plus packed GUID (1–9 bytes). Native establishes
  S→C use alone does not disprove C→S use. Subsequent bounded original outgoing
  producer/console review closes the C→S candidate as reviewed nonblocking;
  [final contracts](../tests/fixtures/spec_022/contracts.md) record exact paths,
  source gaps, limits and reopening conditions. SPEC-018 owns nested branches.

The independent `MOVE-TELEPORT-SERVER-TO-CLIENT-BASE` fixture is 33 synthetic
bytes (packed GUID plus 30-byte base MovementInfo), not a capture. Public local
codec/regressions are implemented in `tests/spec_022.rs`, including all130 nested
shapes. Catalog records corrected S→C admission and implemented codec. No
native execution or native trailer-rejection claim is made. Full comparison and fixture derivation:
[tracked dossier](../tests/fixtures/spec_022/README.md).

### ORACLE-022-PORT-BIND: Missing client sender, missing bind reply, extra area

Owner: [SPEC-022](implemented/SPEC-022-world-transfer-and-teleports.md), implemented.
Same wow_messages/AC/native-image pins as ORACLE-022 above.
[Native follow-up](../tests/fixtures/spec_022/native-review.md) records exact
instructions, jump-table bytes and source comparisons; [final contracts](../tests/fixtures/spec_022/contracts.md)
close its historical gates. Named public regressions are in `tests/spec_022.rs`.

-00C6 `MSG_MOVE_TELEPORT_CHEAT`: pinned `.wowm`/shared codec declares S→C only,
 but original `port` computes C6 at00407159..00407163 and writes XYZO before
 sending through00406F40→00632B50. C→S16-byte body is implemented; bounded
 receiver review closes opposite S→C candidate. AC has NULL/no body agreement.
 `S022-00C6-CS-NATIVE-PORT` has an independent16-byte client regression.
-0157 `SMSG_BINDZONEREPLY`: both source projects lack body codecs/writers;
 original006E8855 registration,006E2E90 dispatch tables and006E308C..006E30AD
 establish two u32 words S→C (8 bytes). Not catalog-only exclusion or guessed
 single area word. `S022-0157-SC-TWO-WORDS` tests unequal ordered raw words.
-02EB `SMSG_BINDER_CONFIRM`: pinned Wrath codec requires12 bytes including
 area; AC `Player::SetBindPoint` writes full GUID alone. Original02EB dispatch
 selects006E3D9B..006E3DC9, reading only full GUID. Correct body is8 bytes, no
 optional area extension. `S022-02EB-SC-NO-AREA` tests high GUID bytes and
 trailing-area rejection. Reference comment cites arcemu for the faulty field.

Production codecs and independent synthetic regressions are implemented. Native
C7's alternate full-GUID branch requires nonzero manager type; reviewed standard
initializer passes zero and normal queued path uses packed GUID/counter/time.
Bounded applicability closure is in final contracts, with no length heuristic.
DC is client-only empty, not a server echo;0040 preserves raw selected argument
and default no-tail reasons.0008 retains32 native bytes despite AC24-byte reader.
All19 rows are resolved (16 codec slots /17 directions;3 reviewed exclusions).
Local `make check` passes; no capture or native exact-EOF/fuzz assurance claim.

## ORACLE-017: Query reply conditional tails

Owner: [SPEC-017](implemented/SPEC-017-queries-and-template-responses.md). Pins unchanged:
wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`, AC
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Public regressions implemented.

- Wrath `msg_corpse_query_server.wowm` and generated codec put unknown u32
  outside found branch, wrongly requiring five-byte missing response. AC
  `QueryHandler.cpp::HandleCorpseQueryOpcode` emits zero alone. Original
  build-12340 `005266F2..00526741` tests result zero before all six words;
  zero jumps to `00526787`, returning without a final read. Native nonzero
  octets all select 25-byte found form. Named regression
  `corpse_query_missing_has_no_unconditional_unknown_word`, fixtures
  `S017-0216-SC-{MISSING,FOUND}-*` prove corrected lengths and raw preservation.
- `smsg_name_query_response.wowm` forces result zero and its generated reader
  always parses strings, omitting native nonzero-result forms. It also treats
  declined selector as closed 0/1. AC `NameQueryResponse::Write` returns after
  any nonzero result and appends five strings after any nonzero declined octet.
  Original `ReceiveName` `006357FD..00635960` confirms packed GUID, those
  branches and exact five-string loop. Regressions
  `name_response_nonzero_results_stop_after_packed_guid` and
  `name_response_declined_nonzero_reads_exactly_five_raw_strings` exhaust all
  octets with independent `S017-0051-SC-{MISSING,PRESENT,DECLINED}-*` literals.
  Raw catalog octets/strings are preserved; reference UTF-8, catalog closure
  and generated length cap are not native validity.

- `SMSG_PAGE_TEXT_QUERY_RESPONSE` (`005B`):
  `queries/smsg_page_text_query_response.wowm` and shared
  `smsg_page_text_query_response_vanilla_tbc_wrath.rs::{read_inner,write_into_vec,size}`
  require an unconditional CString/u32 tail and reject four-byte replies.
  Original `ReceivePageText` `006352A0..006352B9` selects single-item mode;
  `PageTextCache_C__AddItems` `0067E5A3..0067E634` tests key bit31 and
  skips unpack for marked keys. Ordinary keys invoke `0098E4D0..0098E519`
  for CString + u32. AC `QueryHandler.cpp::HandlePageTextQueryOpcode:361–396`
  emits ordinary-key text/next-page fields even on lookup failure (policy
  text), so does not exercise the marked branch. Supplemental TrinityCore
  `92127cd6252edb96fbfa36540db0eba17d0031fa`,
  `QueryPackets.cpp::QueryPageTextResponse::Write:90–106`, independently emits
  only the marked u32 when missing. Correct body lengths: four missing,
  nine plus raw text bytes present. Regression
  `page_text_high_bit_missing_and_present_empty_regression`, independent
  `S017-005B-SC-{MISSING,EMPTY-PRESENT}-{READ,WRITE,LENGTH,PREFIX,TRAIL}`
  (`34 12 00 80` / `34 12 00 00 00 78 56 34 12`). No reference
  264-byte cap, UTF-8 restriction or AC policy string becomes wire validity.
- `SMSG_ITEM_TEXT_QUERY_RESPONSE` (`0244`):
  `queries/smsg_item_text_query_response.wowm:9–24` and Wrath
  `smsg_item_text_query_response.rs::{read_inner,write_into_vec,size}` close
  result over zero/one and cannot preserve other nonzero octets. Original
  `ReceiveItemText` `00635A40..00635AA9` reads result at `00635A5E`, then
  `00635A63..00635A67` branches on zero/nonzero: every nonzero returns
  without more reads; zero reads full GUID and CString at `00635A6F/00635A82`.
  AC `ItemHandler.cpp::HandleItemTextQuery:1461–1481` exercises zero/one only;
  no AC sender agreement for 2..255 claimed. Preserve all nonzero result
  octets in one-byte no-tail form; zero requires ten plus raw text bytes.
  Regression `item_text_response_result_branch_raw_strings_and_all_nonzero_results`
  exhausts 1..255, independently encodes each octet and rejects appended tails.
  `S017-0244-SC-{PRESENT,MISSING}-*` retain independent 11/one-byte literals;
  present empty/raw/8001-byte text tests reject reference UTF-8/265-byte caps
  as native rules. Native destination capacity is not a wire limit.

Both corrections are implemented, not outstanding local work. Catalog evidence
stays `CorrectionRequired` to identify incompatibility in pinned reference;
codec status stays `Implemented`. Public catalog regression and independent
snapshot track both rows (822 layout candidates, 15 corrections).

Exact native identity, helpers, function ranges, reference test applicability
and fixture derivation are in owning spec and
[fixture dossier](../tests/fixtures/spec_017/README.md). No capture, fuzz or
native exact-EOF assurance claimed.

## ORACLE-023: Taxi and mount source corrections

Owner: [SPEC-023](implemented/SPEC-023-taxi-and-mount-messages.md), implemented.
Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and native build-12340 image
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Full comparisons, native endpoints, independent bodies, and bounded exclusions
are recorded in [contracts](../tests/fixtures/spec_023/contracts.md),
[native review](../tests/fixtures/spec_023/native-review.md), and
[fixture dossier](../tests/fixtures/spec_023/README.md).

- `SMSG_SHOWTAXINODES` (`01A9`): source candidate always reads GUID/node and
  sizes mask from remaining bytes. Native `006D6075..006D60A8` selects those
  fields only when display word is nonzero; both branches read fixed 14-u32
  mask. Regression `show_nodes_native_zero_branch_still_has_fixed_fourteen_word_mask_regression`
  and independent menu/zero fixtures preserve 72/60-byte forms.
- `CMSG_ACTIVATETAXIEXPRESS` (`0312`): old 1.2 candidate contains a total-cost
  word; Wrath body is full GUID, u32 node count, and that many u32 nodes. Native
  `006D6430..006D64D1` reads no total cost. Count/length bounds and zero/three
  node forms have independent fixtures and named regression
  `single_hop_and_express_have_distinct_counts_no_old_total_cost`.
- Closed mount/reply enums and Bool-like status collapse valid raw values.
  Preserve full u32 result words and the raw `SMSG_TAXINODE_STATUS` octet;
  regressions exhaust all result/mode/status octets and retain high bits.
- `SMSG_DISMOUNTRESULT` (`016F`) lacks a matching Wrath body codec, but native
  `006E83CD -> 006E3468..006E3491 -> 00401170 -> 006CEE10..006CEE2C` proves
  four-byte S→C result. Implemented from native evidence; no source agreement
  claimed. Five other historical command rows are reviewed catalog-only /
  nonblocking under bounded native review, not universal absence claims.

Local public-codec regressions and independent expected bytes are in
`tests/spec_023.rs`; all 21 catalog rows retain final disposition in
[COVERAGE.md](COVERAGE.md). Static native evidence is not execution/capture or
proof of native EOF behavior; fuzz infrastructure remains unavailable.

## ORACLE-017-TEMPLATES: Query template width and presence defects

Owner: [SPEC-017](implemented/SPEC-017-queries-and-template-responses.md).
Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` remains
defective; local corrected codecs and named public regressions implemented.
Pinned AC `015976f5298ad374c4e6f8a8d22665946cb4ec32` operational writers
and original build-12340 receiver establish corrections:

- `SMSG_GAMEOBJECT_QUERY_RESPONSE` uses **24** data words, not six.
  AC `QueryHandler.cpp::HandleGameObjectQueryOpcode`,
  `SharedDefines.h::MAX_GAMEOBJECT_DATA`; native unpack loop
  `0098D841..0098D857` and writer loop `0098D6F2..0098D711`.
  Regression `gameobject_response_has_twenty_four_data_words_and_full_wrath_tail`,
  independent `S017-005F-SC-PRESENT` (150 bytes).
- `SMSG_CREATURE_QUERY_RESPONSE` family stays u32. Generated reader narrows
  to u8/closed enum. Native `0098D5CB..0098D5D1` reads full word; AC writes
  uint32. Regression `creature_response_preserves_family_word_leader_octet_and_final_movement`,
  `S017-0061-SC-PRESENT` (93 bytes, family 89ABCDEF).
- `SMSG_ITEM_NAME_QUERY_RESPONSE` inventory type is **u32**, not u8.
  AC `ItemHandler.cpp::HandleItemNameQueryOpcode`, native unpack
  `0098D8F8..0098D8FE` and writer `0098D8A4..0098D8AA` agree.
  Regression `item_name_response_inventory_is_u32_not_u8`, independent
  `S017-02C5-SC-PRESENT` (11 bytes, inventory 89ABCDEF).
- All three select missing solely by key bit31: marked key is exactly four
  bytes; ordinary key requires full tail. Reference's template readers use
  remaining body size, and item-name codec requires a universal tail.
  Native single-item callbacks and AddItems branch ranges in owning spec
  resolve selector. AC emits marked missing creature/gameobject responses;
  no exercised missing item-name sender is claimed. Regression
  `template_response_high_bit_not_remaining_length_selects_missing`,
  `S017-{005F,0061,02C5}-SC-MISSING`.

Raw names, leader octet, catalog/flag words and float payloads survive.
Generated UTF-8 checks/caps and client destination-buffer sizes do not become
wire restrictions. Complete local decoding rejects tails; original native EOF
policy remains unknown. [Fixture dossier](../tests/fixtures/spec_017/README.md)
records independent synthetic provenance, not captures or fuzz assurance.

## ORACLE-017-ITEM-INSPECT: Signed counts and fixed inspect slots

Owner: [archived SPEC-017](implemented/SPEC-017-queries-and-template-responses.md).
Public codecs and regressions implemented. Same mandatory pins and native image
identity as above; complete contracts and missing source paths recorded in spec.

- 0058 reference infers presence by remaining length, narrows full-width class/
  quality/inventory/level/skill/faction/school/trigger/link words, assumes UTF-8
  and allocates unsigned stat count before feasibility. Original unpacker
  `0098D910..0098DDA7` uses key-selected full template and signed count predicate
  (`0098DAB3..0098DAE3`); native cache packer `0098DEFE..0098DF44` agrees.
  Nonpositive counts select zero records; positive selects exactly N eight-byte
  records. AC normal nonnegative counts agree; no exercised negative sender
  claimed. Preserve raw nonpositive count and catalogs; no ten-record wire cap.
  `item_template_signed_nonpositive_stat_counts_skip_records`,
  `item_template_count_feasibility_includes_suffix_before_reservation`,
  `item_template_full_wrath_tail_and_full_width_catalog_regression`,
  `item_template_missing_is_key_selected_not_length_selected` exercise independent
  `S017-0058-SC-{MISSING,PRESENT,ZERO,NEGATIVE}-*` and checked8*N+313 suffix.
- 0115 has no matching Wrath gtker/AC body. Vanilla SMSG_INSPECT full-GUID alias
  is inapplicable. Supplemental WPP `ReadInspectPart` loops32 slots; original
  `006CDF30..006CE067` loops exactly19. High13 outer bits select no records
  in native receiver and are retained; do not adopt higher-slot bodies. Local
  GUID mismatch/null-cache exits are discard policy, not valid short packets.
  Preserve signed item words instead of native's application-level negation.
  Independent `S017-0115-SC-{EMPTY,SPARSE,FULL,HIGH-MASK}-*` and public
  `inspect_high_outer_bits_do_not_select_nonexistent_slots`,
  `inspect_sparse_slots_and_high_enchantment_bit_exact_bytes`,
  `inspect_all_slots_and_all_submask_bits_independent_maximum_fixture`,
  `inspect_selected_zero_guid_octets_canonicalize_without_losing_mask_bits`
  cover masks0/18/31, enchantments0/15/present zero, all19 slots, full16 submask,
  raw words and packed GUID canonicalization. No original server/capture claim.

Receiver-established syntax resolves these predicates; unknown native EOF
policy remains distinct from complete local trailing-byte rejection. Fuzz
infrastructure unavailable; property tests are not fuzz assurance.

## ORACLE-030: `SMSG_SPELL_FAILED_OTHER` omits cast-count and result

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md); local codec implemented. Pinned wow_messages declares `SMSG_SPELL_FAILED_OTHER` (`0x02A6`)
as only `Guid caster; Spell id;`, but both the pinned AzerothCore writer and the
identity-verified build-12340 client establish a four-field body.

- AzerothCore `Spell::SendInterrupted`, `Spell.cpp:5176–5190`, writes packed
  caster GUID, `u8(m_cast_count)`, `u32(m_spellInfo->Id)`, and `u8(result)` for
  both `SMSG_SPELL_FAILURE` and `SMSG_SPELL_FAILED_OTHER`.
- Native registration at `0x0081012E` selects handler `0x00806AD0`. The handler
  calls packed-GUID reader `0x0076DC20` at `0x00806AE2`, then reads u8 at
  `0x00806AF0`, u32 at `0x00806AFB`, and u8 at `0x00806B06`. Native order agrees
  with AzerothCore: packed caster GUID, cast-count byte, spell ID, result byte.
- Use this four-field contract, not the incomplete wow_messages declaration.
  The related `SMSG_SPELL_FAILURE` declaration is a separate opcode and is not
  evidence for narrowing `SMSG_SPELL_FAILED_OTHER`.

The native findings and exact code locators are in the
[SPEC-030 fixture dossier](../tests/fixtures/spec_030/README.md) and earlier
[SPEC-070 native dossier](../docs/evidence/spec-070-native-review.md). Independent
literal and named public-codec regression are implemented. No native
trailing-byte policy or capture is claimed.

## ORACLE-030-CANCEL-CAST: `CMSG_CANCEL_CAST` includes a counter byte

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md); local codec implemented. The pinned wow_messages declaration contains only `Spell id`,
but both the native build-12340 sender and AzerothCore reader establish a
leading counter byte.

- Native `Spell_C_CancelSpell` (`0x00806200..0x0080638A`) writes u8 at
  `0x008062E6`, u32 at `0x008062F2`, and sends `0x012F` at `0x008062FB`.
  `Spell_C_SpellFailed` (`0x00808200..0x00808B8E`) has a second path writing u8
  at `0x008082B1`, u32 at `0x008082C0`, and sending at `0x008082C9`.
- AzerothCore `WorldSession::HandleCancelCastOpcode`,
  `SpellHandler.cpp:552–560`, reads and discards a u8 counter, then reads u32
  spell ID.
- Use `u8 cancel_count + u32 spell_id`. The wow_messages tests shown in
  `cmsg_cancel_cast.wowm` are tagged 1.12 and do not establish Wrath bytes.

See the [SPEC-030 fixture dossier](../tests/fixtures/spec_030/README.md) and
[SPEC-070 native dossier](../docs/evidence/spec-070-native-review.md). The
independent exact-byte regression is implemented; native EOF policy/capture are
not claimed.

## ORACLE-030-CAST-FAILED: `SMSG_CAST_FAILED` has no multiple-casts byte

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md); local codec `world::messages::spell_cast::SmsgCastFailed` implemented. The pinned wow_messages
3.3.5 declaration inserts `Bool multiple_casts` after result; the build-12340
native receiver and pinned AzerothCore writer do not emit/read that extra byte.

- Native registration `0x0081010E` selects `CastFailedHandler`
  `0x00809AF0..0x00809C6B`. It reads u8 at `0x00809B0E`, u32 at
  `0x00809B19`, u8 at `0x00809B24`, then conditionally reads a first u32 at
  `0x00809B40` and second u32 at `0x00809B53` whenever bytes remain. These
  reads depend on body remainder, not result code. No second base u8 is read.
- AzerothCore `Spell::WriteCastResultInfo`, `Spell.cpp:4551–4668`, writes cast
  count, spell ID and result, followed by result-selected words. Totem words
  are individually omitted when zero; `Spell::SendCastResult` sizes the base
  as `1 + 4 + 1` at `Spell.cpp:4671–4679`.
- Codec uses six-byte base and raw tail of zero, one, or two u32
  words. It does not validate tail shape against result code, preserving native
  remainder-selected layout and source writer variability. Complete body
  lengths are 6/10/14; strict trailing rejection is our codec contract, not a
  claim about native EOF behavior.
- Independent bodies are `S030-0130-SC-CAST-FAILED-RAW-TAILS`; public regression
  is `cast_failed_preserves_raw_results_and_remainder_selected_tail_shapes` in
  `tests/spec_030.rs`.

See the [SPEC-030 fixture dossier](../tests/fixtures/spec_030/README.md) and
[SPEC-070 native dossier](../docs/evidence/spec-070-native-review.md).

## ORACLE-030-CAST-SPELL-EXTRA-MASK: bit test, not enum equality

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). Pinned wow_messages
`cmsg_cast_spell.wowm` and `cmsg_pet_cast_spell.wowm` include trajectory fields
only when `cast_flags == EXTRA`. Native `SendCast`
(`0x0080AC90..0x0080B5C5`) writes flags and tests bit `0x02` at `0x0080B3E7`
for the client and pet-cast opcode branches; AzerothCore
`HandleClientCastFlags`, `SpellHandler.cpp:35–55`, does the same bit test for
both `HandleCastSpellOpcode` and `HandlePetCastSpellOpcode`. Use
`cast_flags & 0x02 != 0`, preserving other raw bits. Independent literals and
regressions: `S030-012E-CS-CAST-REQUEST-MOVEMENT` and
`S030-01F0-CS-PET-CAST-MOVEMENT` in `tests/fixtures/spec_030/README.md`.

## ORACLE-030-CAST-MOVEMENT-SELECTOR: nonzero means present

Pinned wow_messages generated `cmsg_cast_spell.rs::read_inner` and
`cmsg_pet_cast_spell.rs::read_inner` model the nested movement selector as a
closed 0/1 enum. AzerothCore `WorldSession::HandleClientCastFlags`
(`SpellHandler.cpp:35–55`) uses `if (hasMovementData)`, so any nonzero u8 selects
the opcode + packed GUID + `MovementInfo` trailer in both message readers.
Native `SendCast` (`0x0080AC90..0x0080B5C5`) calls `0x0071F060` at
`0x0080B466` with literal selector argument 1; helper writes that u8 through
`0x0047AFE0` at `0x0071F085..0x0071F089`. This proves canonical sender output,
not receiver rejection of other nonzero values. Match the AC
nonzero predicate and preserve raw selector for lossless round trips. Named
selector-2 regressions: `S030-012E-CS-CAST-MOVEMENT-SELECTOR-2` and
`S030-01F0-CS-PET-CAST-MOVEMENT-SELECTOR-2`.

## ORACLE-030-PET-CAST-FAILED: no `multiple_casts` byte; tail follows body remainder

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). The pinned
wow_messages 3.3.5 declaration for `SMSG_PET_CAST_FAILED` (`0x0138`) reads a
`Bool multiple_casts` after result and selects a result-specific union. Native
`PetSpellFailedHandler` (`0x00806C30..0x00806DCB`) reads `u8 cast_count`, `u32
spell_id`, and `u8 result`, then up to two raw u32 words while body bytes
remain; it does not read a multiple-casts byte. AzerothCore
`Spell::SendPetCastResult`, `Spell.cpp:4700–4721`, calls `WriteCastResultInfo`
which writes the same three-byte-independent base and result-selected tail,
without `multiple_casts`. Use a six-byte base plus zero, one, or two remainder-
selected raw words. Fixture `S030-0138-SC-PET-CAST-FAILED-RAW-TAILS` records the
three complete shapes. Complete decoding rejects partial words and bytes beyond
two words; native EOF policy is not established.

## ORACLE-030-SPELL-DELAYED-PACKED-GUID: source declares full GUID

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). The pinned
wow_messages `smsg_spell_delayed.wowm` declares a full `Guid`. Native
`SpellDelayed` (`0x00801B80..0x00801C81`) reads caster with packed-GUID helper
`0x0076DC20`, then reads delay u32. AzerothCore `Spell::DelayedChannel`,
`Spell.cpp:7880–7890`, writes `GetPackGUID()` followed by u32 delay. Use packed
GUID plus four bytes; body length ranges from 5 to 13. Fixture
`S030-01E2-SC-SPELL-DELAYED-PACKED-GUID` is independent synthetic evidence.

## ORACLE-030-MISSILE-TRAJECTORY-MOVEMENT-TRAILER: sources omit conditional update

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). The pinned wow_messages
`cmsg_update_missile_trajectory.wowm` ends after two Vector3d values. Native
`CGUnit_C__SendFinalMissileTrajectoryUpdate` (`0x006FD6B0..0x006FDA1E`) writes
`moveStop = 1`, movement opcode `MSG_MOVE_STOP` (`0x00B7`), and movement data
after those fields. AzerothCore `HandleUpdateMissileTrajectory`,
`MiscHandler.cpp:1724–1750`, reads a raw u8 `moveStop`; any nonzero value adds
u32 opcode and movement payload. Model the selector as a retained raw byte,
branch on zero/nonzero, and preserve its exact value. Native sender evidence
establishes its emitted value `1`; the zero/nonzero selector behavior is
corroborated by the server reader. The empty and movement fixtures are
`S030-0462-CS-MISSILE-TRAJECTORY-BASE` and
`S030-0462-CS-MISSILE-TRAJECTORY-MOVEMENT`; noncanonical selector `2` is covered
by `S030-0462-CS-MISSILE-TRAJECTORY-RAW-SELECTOR`.

## ORACLE-030-SPELL-TARGET-STRING-WIDTH: native fixed 128-byte field

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). Native
`SpellPutCastTargets` (`0x009AB8B0..0x009AB9BF`) writes exactly 128 bytes from
the string-target buffer when target-mask bit `0x2000` is set; native
`SpellGetCastTargets` (`0x009AB9C0..0x009ABABE`) requests 128 bytes and does
not scan for NUL. The helper calls are at `0x009AB9A6..0x009AB9B4` and
`0x009ABA9B..0x009ABAB2`; generic helper `0x0047B1C0` writes the requested
bytes and `0x0047B560` copies up to the requested/available count. The native
`SMSG_SPELL_START` and `SMSG_SPELL_GO` handlers call the shared reader before
reading their later optional fields. Under binding evidence priority, the
native contract controls: STRING contributes 128 raw bytes, and later fields
follow that fixed-width field. Complete codecs reject a truncated 128-byte
field. No NUL, UTF-8, or zero-padding invariant is inferred.

Pinned wow_messages and AzerothCore model this field as variable
NUL-terminated text (`Spell.cpp:126–223`); that lower-priority candidate is
rejected for build 12340. No capture or runtime-value claim is made. This
resolves the implementation blocker for `CMSG_CAST_SPELL`, `SMSG_SPELL_START`,
and `SMSG_SPELL_GO`; it does not establish packet captures or full compatibility.
Evidence locators: `docs/evidence/spec-070-native-review.md` and retained
`.upstream/native-12340/spec-070/functions/009AB8B0_SpellPutCastTargets_shared-target-writer.asm`,
`009AB9C0_SpellGetCastTargets_shared-target-reader.asm`.

## ORACLE-030-SPELLCAST-TARGET-LAYOUT: transport GUIDs and destination trailer

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). Pinned wow_messages
3.3.5 `SpellCastTargets` declares source/destination positions as three floats
only. Native `SpellPutCastTargets`/`SpellGetCastTargets`
(`0x009AB8B0`/`0x009AB9C0`) and AzerothCore `SpellCastTargets::Write`/`Read`,
`Spell.cpp:126–185`, include a packed transport GUID before each flagged
location's three f32 coordinates. For `SMSG_SPELL_GO`, native `OnSpellGo`
checks target-mask bit `0x40` after optional cast fields and reads a trailing
u8; AzerothCore writes this byte when `m_targets` has `TARGET_FLAG_DEST_LOCATION`.
Pinned wow_messages instead selects the byte by cast `flags & 0x40`. Preserve
raw target flags and use target-mask condition.

## ORACLE-030-SPELL-START-RUNE-LIST: omitted conditional group

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). Native
`SMSG_SPELL_START` body handler `0x00806700..0x00806ACF` checks cast flag
`0x00200000` after target parsing; if set, reads two u8 rune masks and one u8
cooldown for each of six rune bits set before but clear after. Pinned
wow_messages `smsg_spell_start.wowm` omits this group. AzerothCore's current
start writer does not set this bit, but that does not narrow native receive
layout. Keep separate from `SMSG_SPELL_GO` rune encoding.

## ORACLE-030-SPELL-GO-RUNE-COOLDOWNS: variable entries, not six bytes

Owner: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). Pinned wow_messages
`SMSG_SPELL_GO` declares six cooldown bytes when rune-update bit `0x00200000`
is set. Native `OnSpellGo` (`0x0080E1B0..0x0080FED1`) reads two u8 masks, then
one u8 per rune bit set before and clear after. AzerothCore
`Spell::SendSpellGo`, `Spell.cpp:4885–4906`, writes same variable group. Fixed
six-byte decoding misaligns following optional fields.

## ORACLE-050: Reputation list namespace and width defect

Owner: [SPEC-050](implemented/SPEC-050-progression-and-reputation.md).
Reference status: **still defective in `c649e09477`**; corrected contracts and admitted codecs are implemented under canonical SPEC-050.

The five visible/standing/watched/inactive/at-war messages use `u32` reputation
list indices, not the two-byte closed base-faction enum. The generated watched
reader even requires a two-byte body and performs `read_u16_le().try_into()`;
valid four-byte bodies fail. Standing records are eight bytes, not six.
At-war is a raw zero/nonzero byte, not the initialization FactionFlag bitmask.
Inactive likewise accepts nonzero bytes. Watched `0xFFFFFFFF` means none.

Evidence:

- `wow_message_parser/wowm/world/faction/` and matching Wrath Rust codecs:
  faulty `Faction<u16>` fields and no attached fixtures for these five messages.
- `src/server/game/Reputation/ReputationMgr.cpp:178–262`: `uint32` list indices,
  standing words, initialization count 128 and visible writer.
- `src/server/game/Reputation/ReputationMgr.h:39–49`: `RepListID = uint32`.
- `ReputationMgr::SendInitialReputations` emits u32 count 128 followed by 128
  five-byte records; this is standard AzerothCore output, not a wire cap.
- Native `CGReputationInfo__OnInitializeFactions` at `0x005D2E30–0x005D2EA3`
  reads u32 count then count × (`u8`, `u32`); no fixed 128-record parser cap
  appears. Registered for `0x0122` by `CGReputationInfo__InitializeGame` at
  `0x005D2EB0–0x005D2F86` in the archived build-12340 client (SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`).
  Native evidence does not establish trailing-byte policy or permit unchecked
  count allocation.
- Native-only server update `SMSG_SET_FACTION_ATWAR` (`0x0313`):
  `CGReputationInfo__OnSetFactionAtWar` at `0x005D0850–0x005D08CE`, registered
  at `0x005D2ECD`, reads `u32 reputation_list_id` then raw `u8 state_bits`.
  Handler tests `state_bits & 0x02`; this is a bit-mask update, distinct from
  CMSG `0x0125`'s scalar zero/nonzero request. Pinned AzerothCore has only
  `STATUS_NEVER` registration and no writer; pinned wow_messages has no body
  declaration/codec. Native evidence establishes direction and minimum shape,
  not trailing-byte behavior. See the [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).
- `src/server/game/Handlers/CharacterHandler.cpp:1292–1301`, `1338–1353`:
  `uint32` indices and `uint8` scalar readers. ReputationMgr accepts scalar
  toggles as C++ bool, so every nonzero byte means true.

Use distinct protocol concepts for list indices and base faction IDs. Preserve
raw `u32` words and scalar toggle bytes; content existence, GUI slot eligibility,
faction relationships and account policy belong outside structural decoding.
The fixtures below deliberately include synthetic large IDs to expose narrowing;
they are not claims that those IDs identify native client content.

### ORACLE-050-STANDING-RANK-RAW-OCTET: do not decode rank indicator as Bool

Owner: [SPEC-050](implemented/SPEC-050-progression-and-reputation.md). Native-first correction
for canonical SPEC-050 row `SMSG_SET_FACTION_STANDING` (`0x0124`); originally delivered provisionally under SPEC-070.

- Pinned wow_messages declares `any_rank_increased` as strict `Bool<u8>` and its
  generated reader rejects noncanonical nonzero octets. AzerothCore
  `ReputationMgr::SendState` writes `uint8(_sendFactionIncreased)`, so its
  ordinary output is canonical 0/1 but does not establish native input validity.
- Native `CGReputationInfo__OnSetFactionStanding`
  (`0x005D20A0..0x005D2355`) reads the field with `Get(u8)` at `0x005D20D0`;
  later UI logic tests it against zero at `0x005D22C2`. Preserve the raw byte;
  do not convert it to bool or reject other octets at the codec boundary.

Independent nine-byte empty-list literals use bonus bits `0x3F800000`, raw
rank octet `0x02` / `0xFF`, and count zero:

| Fixture ID | File | Literal payload |
| --- | --- | --- |
| REP-STANDING-RANK-02 | `standing-rank-byte-02.hex` | `00 00 80 3f 02 00 00 00 00` |
| REP-STANDING-RANK-FF | `standing-rank-byte-ff.hex` | `00 00 80 3f ff 00 00 00 00` |

### ORACLE-050-XP-REFERRAL-RAW-OCTET: preserve noncanonical recruit-a-friend byte

Owner: [SPEC-050](implemented/SPEC-050-progression-and-reputation.md),
`SMSG_LOG_XPGAIN` (`0x01D0`).

- Pinned `smsg_log_xpgain.wowm:30` and generated codec model the final field as
  strict Bool<u8>; AzerothCore `Player::SendLogXPGain` emits canonical 0/1.
- Native `CGChat__OnLogXPGain` (`0x0050C720..0x0050C803`) reads the final
  octet through the u8 helper at `0x0050C787`; at `0x0050C7D0..0x0050C7E0` it
  tests zero/nonzero for application behavior. It does not validate 0/1.
  wowdecomp `Ui/ChatFrame.cpp` likewise uses `referAFriend != 0`.
- Preserve every raw octet as `RawToggle`; do not reject or normalize values
  such as `0x02` and `0xFF`. Canonical server output does not narrow client
  decoding. Regression fixtures are hand-authored 14-byte non-kill bodies:

| Fixture ID | File | Literal payload |
| --- | --- | --- |
| XP-LOG-REFER-A-FRIEND-RAW-02 | `xp-gain-recruit-raw-02.hex` | `11 22 33 44 55 66 77 88 dd cc bb aa fe 02` |
| XP-LOG-REFER-A-FRIEND-RAW-FF | `xp-gain-recruit-raw-ff.hex` | `11 22 33 44 55 66 77 88 dd cc bb aa fe ff` |

### ORACLE-050-XP-TOGGLE-EMPTY-BODY: native receiver reads one raw byte

Owner: [SPEC-050](implemented/SPEC-050-progression-and-reputation.md),
`SMSG_TOGGLE_XP_GAIN` (`0x04ED`).

- Pinned wow_messages `smsg_toggle_xp_gain.wowm` and generated Wrath codec
  declare an empty body.
- Native build-12340 registers the message to `OnPlayerEvent`; selected handler
  reads one u8 and tests zero/nonzero before showing enabled/disabled status.
  wowdecomp `Player_C.cpp` reproduces the read/action. Native handler proves a
  one-byte body layout, not packet-boundary or EOF behavior.
- Local `SmsgToggleXpGain` preserves the raw byte as `RawToggle`; values
  `0x00`, `0x01`, `0x02`, and `0xFF` have independent one-byte fixtures and
  exact read/write/length/prefix tests. See
  [native/four-source review](../docs/evidence/spec-050-review.md#admitted-message-contracts).

### Independent reputation body fixtures

Hand-constructed little-endian payloads for build 12340; no framing or oracle
encoder output. Standing -3000 has raw bits `0xFFFFF448`.

| Fixture ID | Opcode / direction | Fields | Size | Literal payload hex |
| --- | --- | --- | --- | --- |
| REP-VISIBLE-32 | `0x0123` S→C | list index 257 | 4 | `01 01 00 00` |
| REP-WATCH-NONE | `0x0318` C→S | no watched faction | 4 | `ff ff ff ff` |
| REP-ATWAR-RAW | `0x0125` C→S | list index 257, scalar true byte `0x02` | 5 | `01 01 00 00 02` |
| REP-ATWAR-SERVER-RAW | `0x0313` S→C | list index 257, native state mask `0x02` | 5 | `01 01 00 00 02` |
| REP-INACTIVE-RAW | `0x0317` C→S | list index 257, scalar true byte `0xFF` | 5 | `01 01 00 00 ff` |
| REP-STANDING-32 | `0x0124` S→C | bonus 0, rank-increased 1, count 1, list index 257, standing -3000 | 17 | `00 00 00 00 01 01 00 00 00 01 01 00 00 48 f4 ff ff` |
| REP-STANDING-RANK-02 | `0x0124` S→C | bonus bits `0x3F800000`, raw rank octet `0x02`, count 0 | 9 | `00 00 80 3f 02 00 00 00 00` |
| REP-STANDING-RANK-FF | `0x0124` S→C | bonus bits `0x3F800000`, raw rank octet `0xFF`, count 0 | 9 | `00 00 80 3f ff 00 00 00 00` |
| REP-INIT-ZERO | `0x0122` S→C | count 0 | 4 | `00 00 00 00` |
| REP-INIT-ONE | `0x0122` S→C | count 1, flag 40, standing bits 12345678 | 9 | `01 00 00 00 40 78 56 34 12` |
| REP-INIT-128-ZEROS | `0x0122` S→C | count 128, 128 zero records; synthetic standard-count size fixture | 644 | `80 00 00 00` followed by 640 zero bytes |

Required named regressions assert each public decoded value, literal encoding,
exact size, direction, all strict prefixes and trailing-byte rejection. Add
0/127/128/257/high-word indices, 0/1/2/255 scalar bytes, maximum words and
infeasible counts. Preserve raw bytes when observing booleans. A bool-only
representation must not silently canonicalize a decoded nonzero scalar.

## ORACLE-050-FORCED: Related base faction width defect

`ForcedReaction.faction` also uses the faulty two-byte closed enum, but this
message's identifier is a **base `Faction.dbc` ID**, not a reputation-list index.
Required record: `u32 faction_id`, `u32 reputation_rank`. Evidence:
`ReputationMgr::SendForceReactions`,
`src/server/game/Reputation/ReputationMgr.cpp:165–175`.

Independent fixture REP-FORCED-32: build 12340, opcode `0x02A5`, S→C,
count 1, synthetic base faction ID `0x00012345`, rank 4; 12 payload bytes:

```text
01 00 00 00 45 23 01 00 04 00 00 00
```

No global replacement of every Faction field is authorized; review each
identifier's namespace and on-wire width independently.

## ORACLE-056-ACCOUNT-DATA-MASK: Native timestamp count uses low eight mask bits

Owner: [SPEC-056](implemented/SPEC-056-account-cache-and-client-settings.md). Reference
status: **wow_messages still counts all 32 bits**; canonical SPEC-056 codec
uses native low-eight-bit semantics.

Pinned wow_messages `SMSG_ACCOUNT_DATA_TIMES` declares `u32 unix_time`, `u8
unknown1`, then `CacheMask`; Wrath `CacheMask::read` consumes a timestamp for
all 32 set bits. The exercised AzerothCore writer
`WorldSession::SendAccountDataTimes`, `src/server/game/Server/WorldSession.cpp:1024–1033`,
writes the raw u32 mask and emits timestamp words only while iterating the eight
`NUM_ACCOUNT_DATA_TYPES` slots. Native registered receiver
`ServerAccountDataTimes`, `0x006B94C0–0x006B9663`, counts mask bits `0x01` through
`0x80`, requires remaining bytes to equal that count × 4, and loops eight slots.

Build-12340 body contract: u32 Unix time, raw u8, raw u32 mask, then one u32
for each set bit among mask bits 0–7 in ascending order. Preserve upper 24 mask
bits but they do not select timestamp words. Maximum body is 41 bytes; do not
apply the lower-priority codec's all-32-bit 137-byte interpretation. Independent
fixture `ACCOUNT-TIMES-HIGH-MASK-ONE-TIMESTAMP` sets bit 31 and bit 0 but has one
selected timestamp. See the [native account/tutorial review](../docs/evidence/spec-070-native-review.md).

Related update-path confirmation: native `ServerAccountDataTimes` stores its
first u32 in global `0x00C7BFF0`; `UploadAccountData` at
`0x006B9100–0x006B92B8` increments and sends that value as the second CMSG update
u32. AzerothCore reads it as timestamp; wow_messages calls it `unix_time`.
Keep it raw and do not infer client time semantics. Native upload writes an
empty compressed remainder when decompressed size is zero. Native server
`UpdateAccountData` skips inflation for declared size zero; preserve such
remainder bytes as raw data rather than imposing an arbitrary zlib representation.

## ORACLE-056-TUTORIAL-FLAGS-NATIVE-REMAINDER: Preserve variable bitmap body

Owner: [SPEC-056](implemented/SPEC-056-account-cache-and-client-settings.md).
Pinned wow_messages declares eight little-endian u32 words and its generated
reader rejects every body size other than 32; AzerothCore emits the same
conventional form. This shape is not a native input validity bound. Original
build-12340 `WowClientInit` registration at
`0x0040418D..0x00404192` routes `0x00FD` to `0x00530920..0x005309B5`. The handler
reads `m_size - m_read` bytes with `CDataStore::GetDataInSitu` at `0x00530934`,
computes `bytes * 8` bits, derives `ceil(bits / 32)` backing words, and copies
the exact remainder into both tutorial bitfields. The path accepts zero,
unaligned, and non-32-byte body lengths without a fixed-width check. Matching
wowdecomp `Ui/Tutorial.cpp::CGTutorial::OnTutorialFlags` and
`Engine/Source/Storm/H/stpl.h::TSBitField::Load` corroborate the data semantics;
the pinned `smsg_tutorial_flags.wowm:6–10` and AzerothCore
`WorldSession::SendTutorialsData` establish only the conventional emitted form.

The codec models `tutorial_data` as the complete byte remainder and preserves
all lengths. Independent fixtures `TUT-32`, `S056-00FD-SC-TUTORIAL-EMPTY`,
`S056-00FD-SC-TUTORIAL-ONE-BYTE`, and
`S056-00FD-SC-TUTORIAL-33-BYTES` cover conventional, empty, unaligned and
beyond-standard output lengths. The full `0x00FD` exhaustive immediate-hit
disposition is recorded in the [SPEC-056 review dossier](../docs/evidence/spec-056-review.md).

## ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT: Preserve packed action words

Owner: [SPEC-056](implemented/SPEC-056-account-cache-and-client-settings.md).
Pinned wow_messages `world/character_screen/smsg_action_buttons.wowm` and its
Wrath generated helper split each four-byte action record into fields whose
byte order conflicts with the actual packed action word. The pinned AzerothCore
`Player::SendActionButtons`, `src/server/game/Entities/Player/Player.cpp:5717–5744`,
writes each `ActionButton::packedData` as a raw u32; native
`OnActionButtons` (`0x006D8750..0x006D886F`) reads raw u32 words for selectors 0
and 1, reads none for selector 2, and returns before record reads for unknown
selectors.

The body contract retains one raw selector u8, then 144 raw little-endian u32
words for selectors 0/1; selector 2 and unknown raw selectors carry no records
on the native client reader path. Complete-body suffix rejection is codec API
policy, not a native EOF claim. AzerothCore's generic `state != 2` writer branch
would append records for unknown values; no such sender behavior is promoted to
native contract. Independent fixtures `S056-0129-ACTION-BUTTONS-CLEAR`,
`S056-0129-ACTION-BUTTONS-INITIAL-144`,
`S056-0129-ACTION-BUTTONS-SET-144`, and
`S056-0129-ACTION-BUTTONS-UNKNOWN` protect both array behaviors and the
raw-selector branches.

## ORACLE-026-POSITION: Create-object POSITION body is eight float words

Owner: [SPEC-026](implemented/SPEC-026-object-update-and-destruction.md), selectors 2/3
with UpdateFlag `POSITION` (`0x0100`). Pinned wowm
`MovementBlock` declares packed transport GUID + `Vector3d` + `Vector4d`, only
28 bytes after GUID. The exercised AzerothCore writer
`Object::BuildMovementUpdate` emits eight f32 words after GUID: position XYZ,
transport-offset XYZ (or position XYZ when no transport), orientation, then
orientation for corpses or zero otherwise. The native create reader agrees with
the 32-byte size and overrides the shorter wowm candidate.

Native evidence: cached build-12340 reader `0x004D3890` branches on bit
`0x0100` at `0x004D38CB–0x004D38D0`, reads packed GUID at
`0x004D38D2–0x004D38DC`, then calls four-byte float reader `0x0047B440` eight
times across `0x004D38E5–0x004D393E`. Reader `0x0047B440` requests four bytes
at `0x0047B449–0x0047B44C` and advances four at `0x0047B461–0x0047B466`.
AzerothCore `Object::BuildMovementUpdate` is called from
`BuildCreateUpdateBlockForPlayer`; its field order agrees with the native eight
words. `BuildMovementUpdateBlock` remains an uncalled selector-1 candidate and
is not evidence for this create layout.

Required contract: packed transport GUID followed by eight raw f32-bit words
in the writer order above. The final word is losslessly retained; no corpse
policy is imposed. Independent fixture `S026-A9-CREATE-POSITION-TAILS` (96
bytes total) and public test verify exact body length, bytes, optional tails and
precedence over `HAS_POSITION`. Native cache SHA256 and reusable reader listing
are recorded in the [fixture dossier](../tests/fixtures/spec_026/native-cases.md);
no new disassembly acquisition was needed.

## ORACLE-026-EFFECT-TIME: Create-object spline time is not a float

Owner: [SPEC-026](implemented/SPEC-026-object-update-and-destruction.md).
The fork's `MovementBlock` declares `effect_start_time: f32`; AzerothCore
`PacketBuilder::WriteCreate` writes the integer effect-start word, as does its
monster-move parabolic tail. Width is four bytes in both cases, but numeric
float conversion changes the time value and bytes. AzerothCore's
`src/server/game/Movement/Spline/MoveSpline.h:68` stores this as `int32`;
use a 32-bit integer time representation or lossless raw `u32` bits, not an
unsigned-only semantic restriction. Require a named complete living+spline
object-update regression containing `0x11223344` as `44 33 22 11`, plus a high-bit
word, without numerically converting the integer to a float. The same signed
storage caveat applies to the fork's monster-move animation/parabolic time words.

The cached native spline reader at `0x004F4B50` reads this field through its u32
reader at `0x004F4C09`. Independent complete living+spline fixture
`S026-A9-CREATE-SPLINE-EFFECT-TIME` contains both `0x11223344` and a high-bit
effect-start word. The field correction is implemented and tested by the named public
`create_spline_effect_start_time_retains_integer_words` regression. See the
[SPEC-026 evidence dossier](../tests/fixtures/spec_026/native-cases.md).

## ORACLE-026-MOVEMENT-RECORD: Selector 1 is not MovementBlock

Owner: [SPEC-026](implemented/SPEC-026-object-update-and-destruction.md), selector 1 of
SMSG_UPDATE_OBJECT. The pinned wowm schema reuses `MovementBlock`, which starts
with a u16 UpdateFlag. AzerothCore's `Object::BuildMovementUpdateBlock` also
writes selector 1, packed GUID, and `BuildMovementUpdate`, whose first field is
that u16. In the pinned checkout this helper has no call site beyond its
declaration and definition, so it is not evidence of an exercised server
writer.

The native receiver takes a different path: `ObjectUpdateHandler` at
`0x004D73A0` calls the selector loop at `0x004D7050`; selector 1 jumps to
`0x004D7091`, reads a packed GUID with `0x0076DC20`, then calls
`0x004F5050`. That routine calls `0x004F4CA0`, which reads u32 MovementFlags,
u16 upper MovementFlags, the flag-sized MovementInfo remainder, then returns
to read nine speed/rate words. SPLINE_ENABLED dispatches to `0x004F4A50`.
There is no read of an outer UpdateFlag before those movement flags and no
create-record tail parser on this path.

Required selector-1 contract: packed GUID, MovementInfo, nine f32-bit
speed/rate words, and optional spline state. Do not reuse `MovementBlock`.
Independent body `S026-A9-MOVEMENT-STATUS` freezes the no-spline base case.
The create selectors retain their separate UpdateFlag-prefixed layout, parsed
by native `0x004D3890`.

For create UpdateFlag bits 0x0008 and 0x0010, wowm calls them LOW_GUID/HIGH_GUID
and names the gated words `unknown0`/`unknown1`; AzerothCore calls them UNKNOWN/
LOWGUID. Native create parsing checks these bits separately, in this order, and
reads one u32 for each. The contract therefore preserves the raw bit values and
uses bit-position names for the words, without assigning disputed semantics.
The selector-1, create POSITION-width and spline native paths are implemented
and tested. Source pins and independent fixtures are in the
[SPEC-026 evidence dossier](../tests/fixtures/spec_026/native-cases.md).

## ORACLE-024-PACKED-SEAT: Explicit vehicle switch GUID encoding

Owner: [SPEC-024](implemented/SPEC-024-vehicle-messages.md). Opcode 0479 C→S.
Reference `c649e09477` declares/reads/writes full GUID then u8 seat and requires
nine body bytes. Actual `WorldSession::HandleChangeSeatsOnControlledVehicle`,
`VehicleHandler.cpp:61–139`, explicit 0479 case, reads packed GUID then int8 seat.
Supplemental WowPacketParser revision
`bdb1f22f134a7b324b689aa0462677d7b5125dea` maps 12340 opcode 0479 and its
`HandleRequestVehicleSwitchSeat` corroborates packed GUID plus seat octet.

Required contract: `2 + popcount(guid_mask)` bytes; retain signed seat bits and
semantic GUID, canonically omit present-zero GUID bytes when writing.
[Five saved cases](../tests/fixtures/spec_024/README.md) are
`S024-0479-CS-HIGH` (4), `S024-0479-CS-ZERO` (2),
`S024-0479-CS-FULL` (10), `S024-0479-CS-NONCANONICAL` (3), and
`S024-0479-CS-CANONICAL` (2).
Do not demand identical re-encoded bytes for the noncanonical presence mask.
No occupancy/permission policy or other vehicle-body layout is inferred.

## ORACLE-024-DISMISS-MOVEMENT: Empty declaration omits native movement body

Owner: [SPEC-024](implemented/SPEC-024-vehicle-messages.md). Opcode 046D C→S.
Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` declares
`CMSG_DISMISS_CONTROLLED_VEHICLE` empty in
`wow_message_parser/wowm/world/vehicle/cmsg_dismiss_controlled_vehicle.wowm:1–3`
and generated Rust `cmsg_dismiss_controlled_vehicle.rs::{read_inner,write_into_vec,size_without_header}` likewise reads/writes/sizes zero.

AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`,
`WorldSession::HandleDismissControlledVehicle`,
`src/server/game/Handlers/VehicleHandler.cpp:26–59`, reads packed mover GUID
then shared `ReadMovementInfo` (`Server/WorldSession.cpp:1078`). Supplemental
TrinityCore `92127cd6252edb96fbfa36540db0eba17d0031fa`,
`WorldSession::HandleDismissControlledVehicle`,
`src/server/game/Handlers/VehicleHandler.cpp:28–49`, independently reads
`mi.guid.ReadAsPacked()` then `MovementInfo`. Native build-12340
`CMovement_C__UpdatePlayerMovement` (`0x6EF860`) pushes opcode `0x046D` at
`0x6F06C6` into the common local-event path (`0x6EFAA0` →
`CGUnit_C__ProcessLocalMoveEvent`, `0x7413F0`). Generic sender
`CGUnit_C__SendMovementUpdate` (`0x71F0C0`) calls common writer
`CGUnit_C__BuildMovementUpdate` (`0x71EF80`), which writes its supplied opcode
and packed mover GUID; helper `0x7164B0` uses the SPEC-018 MovementInfo writer
(`0x4F4ED0`) for this non-`0xC7` opcode. Its state gate (`0x71EF20`) calls
`IsMessageAllowedWhileOnSpline` (`0x9904E0`), whose `0x99051F` branch admits
`0x046D`; successful send follows at `0x71F1C8`. This does not claim that static
disassembly resolves every state-dependent local-event/callback edge.

Correct body is packed mover GUID followed by validated shared MovementInfo,
length `31 + popcount(mask)` (31–97). No native EOF rule is inferred. Independent
public fixtures `S024-046D-CS-MIN` (zero packed GUID + base movement, 31 bytes)
and `S024-046D-CS-FULL` (all movement branches, 97 bytes) are retained in
[the dossier](../tests/fixtures/spec_024/README.md); the full tests exercise all
strict prefixes and trailing-byte rejection. Preserve raw movement bits and do
not add gameplay eligibility checks. Empty candidate is a reference defect for
the target, not evidence for a zero-body codec.

## ORACLE-031-AURA-UPDATE: reversed caster selector and missing removal layout

Owner: [SPEC-031](implemented/SPEC-031-aura-cooldown-and-spell-state.md); archived
codec `world::messages::spell_state::SmsgAuraUpdateAll`. Pinned wow_messages
`world/spell/smsg_aura_update_all.wowm:17–36` reads packed caster GUID when flag
`0x08` is set and declares no zero-spell branch. Build-12340
`AuraData__Unpack` (`0x00716510`) reads packed caster GUID only when bit `0x08`
is clear and returns after spell ID zero. AzerothCore
`AuraApplication::BuildUpdatePacket`, `SpellAuras.cpp:187–222`, agrees: removal
writes visual slot + u32 zero; normal updates omit caster GUID when AFLAG_CASTER
(0x08) is set and include packed GUID otherwise. Correct layouts are therefore
5-byte removal records or nonzero spell records with conditional caster GUID
and duration fields. Preserve raw flags; do not treat selectors as mutually
exclusive. Independent literal `S031-0495-SC-MIXED-READ` and
public regression `aura_update_mixed_records_match_native_removal_and_flag_contract`
are in `tests/spec_031.rs`. Per-row comparisons and fixture inventory are in
[the SPEC-031 dossier](../tests/fixtures/spec_031/contracts.md). See
[SPEC-070 evidence](../docs/evidence/spec-070-native-review.md).

## ORACLE-032-SPELL-EXECUTE-EFFECT-DISPATCH: three effect payload mismatches

Owner: [SPEC-032](implemented/SPEC-032-combat-spell-and-threat-logs.md),
`SMSG_SPELLLOGEXECUTE` (`0x024C`). Pinned wow_messages
`world/spell/smsg_spelllogexecute.wowm:606–642` omits a payload for effect 62
(`POWER_BURN`) and declares effects 59 (`OPEN_LOCK_ITEM`) and 101 (`FEED_PET`)
as packed-GUID payloads. Build-12340 `SpellLogBody` indexes the dispatch table
at `0x006D368C` by `effect - 8`: effect 62 selects the same packed-GUID/u32/u32/
f32 route as effect 8; effects 59 and 157 select the u32 route used by effect
24; effect 101 selects a distinct u32 route. AzerothCore's active power-burn and
feed-pet paths agree on these widths (`SpellEffects.cpp:1431–1466,4539–4545`;
`Spell.cpp:5109–5117,5152–5157`). Its random-item effect has no active execute-log
writer, so no server layout claim is made for effect 59. Native dispatch
controls; do not reuse the wow_messages GUID layouts for 59/101 or treat 62 as
no-payload. Independent synthetic regression
`S032-024C-SC-SPELL-EXECUTE-NATIVE-PAYLOAD-ROUTES` and public test
`spell_execute_native_routes_cover_power_burn_open_lock_item_and_feed_pet`
cover exact bytes, lengths, truncation, constructors, and encode/decode behavior.
Details: [SPEC-032 evidence dossier](../docs/evidence/spec-032-review.md).

## ORACLE-032-NONMELEE-LOG-EXTENSION: omitted debug float tail

Owner: [SPEC-032](implemented/SPEC-032-combat-spell-and-threat-logs.md). Pinned wow_messages
`world/spell/smsg_spellnonmeleedamagelog.wowm:21–40` stops after u8 extension
flag. Native build-12340 shared handler `0x006D3840` reads optional f32 groups
when that flag is nonzero: two floats for HitInfo bit `0x01`, two for `0x04`,
and six for `0x20`. AzerothCore `Unit::SendSpellNonMeleeDamageLog`,
`Unit.cpp:6740–6785`, writes extension flag from those HitInfo bits but leaves
corresponding float writes commented out. Preserve raw HitInfo/flag; do not
assume the ordinary zero-flag body has a tail. Native/source review is in
[SPEC-070 evidence](../docs/evidence/spec-070-native-review.md). The
provisional codec is `src/world/messages/combat_log/non_melee_damage.rs`; ten
independent literals cover zero-extension, unknown HitInfo bits, and every
combination of the three known groups in `tests/fixtures/spec_032/README.md`, with public tests in
`tests/spec_032.rs`. These synthetic fixtures are not captures.

## ORACLE-033-SUPERCEDED-SPELL-ORDER

Owner: [SPEC-033](implemented/SPEC-033-spellbooks-talents-and-skills.md). For
`SMSG_SUPERCEDED_SPELL` (`0x012C`, S→C), build-12340 wire order is superseded
spell u32, then replacement spell u32. Pinned wow_messages reverses meanings:
`world/spell/smsg_superceded_spell.wowm:8–13` and generated
`world/wrath/smsg_superceded_spell.rs::{read_inner,write_into_vec}` use `new`
then `old`.

- Native `OnSupercededSpells` (`0x006E7E00–0x006E7F4C`) reads the first u32 at
  `0x006E7E0A–0x006E7E15` and the second at `0x006E7E15–0x006E7E20`. Its table
  scan at `0x006E7EC0–0x006E7ED4` compares the first value against an existing
  spell entry and writes the second value over a match; when no match exists,
  the append path stores the second value. Thus first is superseded ID and
  second replacement ID. This establishes read/use order, not native EOF policy.
- AzerothCore `Player::addSpell` (`Player.cpp:3161–3179`) enters this branch when
  an active existing rank `nextSpellInfo` is lower than newly added `spellInfo`;
  writer lines 3177–3178 emit `nextSpellInfo->Id`, then `spellInfo->Id`. Native
  and AzerothCore agree; wow_messages field names/order are defective.

Local `SmsgSupercededSpell` follows old-then-new wire order. Independent fixture
`S033-012C-SC-SUPERCEDED-SPELL` (8 bytes) and named
`superceded_spell_wire_order_is_superseded_then_replacement_regression` in
`tests/spec_033.rs` distinguish field meanings and assert exact bytes, read/write,
and strict boundaries. Values are synthetic, not a capture.

## ORACLE-033-SKILL-BUY-SENDER-BODIES

Owner: [SPEC-033](implemented/SPEC-033-spellbooks-talents-and-skills.md). The pinned
wow_messages checkout contains generated docs
`wowm_language/src/docs/cmsg_skill_buy_step.md` and
`cmsg_skill_buy_rank.md`; each renders an empty-body candidate and links to an
`_need_sorting/*.wowm` source path absent from the checkout. No corresponding
source `.wowm` file, generated Rust message codec, or source test exists in the
pinned checkout. Treat these docs as lower-priority candidates, not a reviewed
two-source declaration/codec contract. They conflict with original build-12340
client sender disassembly:

- `Script_BuySkillTier` (`client-12340.text.disassembly.txt`,
  `0x005CE6F0–0x005CE862`) appends opcode `0x021F`, then appends one dword
  skill identifier using helper `0x0047B0A0`, and submits packet at
  `0x005CE849`. Body is exactly one `u32`.
- `Script_AcceptSkillUps` (`0x005CE5D0–0x005CE6E5`) appends opcode `0x0220`,
  a four-byte count placeholder, then two dwords per emitted pair. Helper
  `0x0047AF90` patches the count; packet is submitted at `0x005CE686`. Body is
  `u32 count` then `{u32 skill, u32 rank}` records. UI-side filtering of which
  rank entries to emit is not a decoder validity rule.

AzerothCore `Opcodes.cpp:674–675` marks both receivers `STATUS_NEVER` with
`Handle_NULL` and has no corresponding packet reader/writer. That silence does
not override the native sender. Follow native evidence hierarchy: implement the
observed C→S bodies, not the generated-doc candidates; no two-source agreement is claimed. Local fixtures
`S033-021F-CS-SKILL-BUY-STEP` (4 bytes) and
`S033-0220-CS-SKILL-BUY-RANK` (20-byte two-record example) are independent
synthetic literals, not captures; public regressions live in `tests/spec_033.rs`.
The reusable disassembly is pinned by `.upstream/native-12340/manifest.json`.

## ORACLE-033-INSPECT-TALENT-LAYOUT

Owner: [SPEC-033](implemented/SPEC-033-spellbooks-talents-and-skills.md). Build-12340
`SMSG_INSPECT_TALENT` (`0x03F4`, S→C) layout is resolved by native client
instructions and matching AzerothCore serialization; the pinned wow_messages
candidate is defective.

- Native handler `0x006CE0C0` reads packed player GUID, invokes
  `0x005C9FF0`/`0x005C9740` for talent data, then invokes `0x006CDF30` for gear.
  Talent region is u32 unspent points, u8 group count and active group; each
  group has u8 talent count, `{u32 talent, u8 rank}` records, u8 glyph count,
  then u16 glyph IDs. Gear region begins with u32 mask and covers native slots
  0–18. Each selected slot has u32 item entry, u16 enchant mask, selected u16
  enchant IDs, u16 random-property bits, packed creator GUID and u32 suffix
  factor. Retained instruction windows are listed in
  [native cache dossier](../.upstream/native-12340/spec-033/README.md).
- AzerothCore `WorldSession::HandleInspectOpcode` (`MiscHandler.cpp:977–1022`)
  writes packed GUID, talent data and gear in the same order. Its
  `Player::BuildPlayerTalentsInfoData` (`Player.cpp:14726–14764`) emits glyphs
  inside each spec; `BuildEnchantmentsInfoData` (`Player.cpp:14843–14880`)
  emits the gear mask/selected enchant values.
- Pinned wowm instead declares glyphs in a separate message-level list. Its
  `InspectTalentGearMask` helper reads u32 and tests 32 bits, but writer and
  size computation emit/count u16. Do not adopt either defect. Preserve unknown
  high mask bits while interpreting only native slots 0–18; validate represented
  low bits against the provided gear slots.

Synthetic independent literals `S033-03F4-SC-INSPECT-TALENT-EMPTY`,
`...-MULTIPLE`, `...-ENCHANT-MASK`, and `S033-03F4-SC-INSPECT-GEAR-SLOT-BIT-00`
through `-18` are in [`tests/fixtures/spec_033/README.md`](../tests/fixtures/spec_033/README.md)
and exercised through the public codec in `tests/spec_033.rs`. Each native gear
slot bit has an independent one-bit body; the enchantment fixture asserts all 16
selected IDs independently. These synthetic bodies are not captures.
Native static code establishes observed read order and widths, not server
emission, framing, EOF policy, or a capture-based interoperability claim.

## ORACLE-033-RAW-CATALOG-VALUES

Owner: [SPEC-033](implemented/SPEC-033-spellbooks-talents-and-skills.md). In
pinned wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6`,
several structurally raw numeric fields map to closed catalog enums, and
installed codecs reject or narrow values:

- `SMSG_SET_PROFICIENCY`: native `ProficiencyHandler.asm`
  (`0x006CDEB0–0x006CDEF6`) reads a u8 class; AzerothCore
  `Player::SendProficiency` writes one byte. Generated
  `smsg_set_proficiency.rs::read_inner` converts it to `ItemClass` (0–16),
  rejecting other byte values.
- `CMSG_UNLEARN_SKILL`: wowm declares `(u32)Skill`; native
  `Script_AbandonSkill` (`0x005CE2C0–0x005CE39A`) and AzerothCore
  `HandleUnlearnSkillOpcode` (`SkillHandler.cpp:91–102`) use u32. Generated
  `cmsg_unlearn_skill.rs::read_inner` applies `as u16`, then converts to closed
  `Skill`, losing high bits and rejecting unknown entries.
- Talent IDs in `CMSG_LEARN_TALENT`, preview requests, `SMSG_TALENTS_INFO`, and
  `SMSG_INSPECT_TALENT` are u32 in reviewed native paths. AzerothCore
  `HandleLearnTalentOpcode`, `HandleLearnPreviewTalents`, and
  `HandleLearnPreviewTalentsPet` read u32. Generated `cmsg_learn_talent.rs`,
  `preview_talent.rs`, `smsg_talents_info.rs`, and `smsg_inspect_talent.rs`
  convert talent fields to closed `Talent` enums.
- `SMSG_TALENTS_INFO`: native `TalentInfoDispatch.asm` (`0x006CD770`) compares
  selector byte with zero: zero selects player layout, every nonzero value
  selects pet layout. Generated `smsg_talents_info.rs::read_inner` first
  converts to `TalentInfoType`, which admits only 0 and 1.

Local wire codecs preserve raw widths and selector semantics; callers may apply
catalog policy in adapters. Native evidence proves observed reads/writes and
branch behavior, not safe handling of arbitrary values by game logic or server
emission. Cached instruction windows and limits are listed in the
[native dossier](../.upstream/native-12340/spec-033/README.md). The synthetic
regression fixture `S033-0127-SC-SET-PROFICIENCY-UNKNOWN-CLASS` exercises byte
preservation only; it is not a capture or claim that the original client safely
accepts class `0xFF`. Other raw-width regressions use
`S033-0202-CS-UNLEARN-SKILL`, `S033-0251-CS-LEARN-TALENT`, `S033-04C0-SC-TALENTS-INFO-UNKNOWN-NONZERO-SELECTOR`,
and preview fixtures in the [SPEC-033 dossier](../tests/fixtures/spec_033/README.md).

## ORACLE-034-INVENTORY-CHANGE-FAILURE: omitted conditional fields

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md). Pinned wow_messages
`world/item/smsg_inventory_change_failure.wowm:17–31` declares common nonzero
item GUIDs and bag subclass, plus a u32 only for `CANT_EQUIP_LEVEL_I` (1).
Build-12340 `OnPlayerEvent` case `0x006E30AE` and AzerothCore
`Player::SendEquipError`, `PlayerStorage.cpp:4098–4129`, establish additional
conditional payloads: `PURCHASE_LEVEL_TOO_LOW` (87) also adds required-level u32;
`EVENT_AUTOEQUIP_BIND_CONFIRM` (81) adds full GUID, u32 slot, full GUID; and
`ITEM_MAX_LIMIT_CATEGORY_COUNT_EXCEEDED` (84), `_SOCKETED_EXCEEDED` (85), and
`_EQUIPPED_EXCEEDED` (89) each add u32 category. All other nonzero results in
reviewed native switch add no fields. Preserve this exact selector-dependent
layout; do not collapse result values into closed enum discriminants. Native
instruction review and both-source comparison are recorded in the
[SPEC-034 evidence dossier](../docs/evidence/spec-034-native-review.md). The
`SmsgInventoryChangeFailure` codec implements these branches in
`src/world/messages/inventory/inventory_failure.rs`; eight independent literals
and public tests are indexed in `tests/fixtures/spec_034/README.md` and
`tests/spec_034.rs`.

## ORACLE-034-READ-ITEM-FAILED: native selector read aliases pointer argument

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), opcode `0x00AF`.
The native registration routes to `OnReadItemResult`; after reading one full
GUID, its failure branch calls the u8 reader with output at `[ebp+0x0f]`, the
high byte of the datastore-pointer argument at `[ebp+0x0c]`. The helper writes
that output only when another input byte exists, but caller branches on it even
when read fails; selector 1 then attempts a u32 read. This is an unreliable
native absent-tail path, not evidence for a valid extra field or an EOF policy.
Pinned wow_messages body and shared Rust codec contain only the GUID, with a
comment noting a vmangos-specific extra-u8 variant; pinned AzerothCore
`ItemHandler.cpp::HandleReadItem` initializes and writes only the 8-byte GUID.
The canonical codec therefore accepts exactly the full GUID and does not claim
that native client rejects or accepts trailing bytes. Independent fixture
`S034-00AF-SC-READ-ITEM-FAILED-FULL-GUID` covers the chosen contract. Instruction
trace, helper behavior, source revisions and limitations are in the
[SPEC-034 native dossier](../docs/evidence/spec-034-native-review.md).

## ORACLE-035-VENDOR-LIST-EMPTY-TAIL: missing zero-count result octet

Owner: [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md). Pinned
wow_messages `world/item/smsg_list_inventory.wowm:39–46` declares the u8 item
count followed by counted records; its generated
`world/shared/smsg_list_inventory_tbc_wrath.rs` reader and size calculation do
not consume or include a result octet when count is zero. The same declaration's
comment notes a purported trailing u8. Native build-12340
`CGPlayer_C__OnVendorInventory`, `0x006D9960..0x006D9B35`, reads one result
byte after zero count. AzerothCore `WorldSession::SendListInventory`,
`ItemHandler.cpp:886–952`, emits that byte on both empty/error paths. Therefore
zero-count body is 10 bytes, while nonzero count is `9 + 32 * count` bytes;
each item record is eight u32 words. Native's separate count rejection at 150
is documented in `ORACLE-035-VENDOR-LIST-MAX-COUNT`.

The SPEC-035 codec in `src/world/messages/vendor/inventory_list.rs` models
the conditional result with public `VendorInventoryContents::{Empty, Items}`
variants and `SmsgListInventory::try_new`; it bounds the counted region before
reserve and rejects an empty `Items` branch.
Independent literals `S035-019F-SC-LIST-INVENTORY-EMPTY-ERROR-READ` and
`S035-019F-SC-LIST-INVENTORY-TWO-RAW-ITEMS-READ` plus count-boundary tests are indexed
in `tests/fixtures/spec_035/README.md` and `tests/spec_035.rs`. Synthetic fixtures,
not captures. The completed owner review and all row dispositions are recorded in
[`tests/fixtures/spec_035/source-review.md`](../tests/fixtures/spec_035/source-review.md).

## ORACLE-035-VENDOR-LIST-MAX-COUNT: generated codec accepts counts native rejects

Owner: [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md), opcode
`0x019F` `SMSG_LIST_INVENTORY` (S→C). The prior SPEC-070 provisional review
mistook the receiver's 150-entry array initialization for a storage-only limit.
The complete `CGPlayer_C__OnVendorInventory` body (`0x006D9960..0x006D9B35`)
reads the u8 count through `0x0047B340` at `0x006D9995`, compares it unsigned
against `0x96` at `0x006D999C..0x006D99A1`, and branches to the invalid-count
path for greater values. First record reads occur later at `0x006D9A60`.
Therefore 150 is maximum admitted count, not merely a storage size. Maximum
nonempty body is `9 + 32 * 150 = 4,809` bytes.

AzerothCore corroborates that limit: `Creature.h:40` defines
`MAX_VENDOR_ITEMS 150` with comment “Limitation in 3.x.x item count in
SMSG_LIST_INVENTORY”; `WorldSession::SendListInventory` stops after 150 records
at `ItemHandler.cpp:948–950`. Pinned wow_messages `smsg_list_inventory.wowm`
uses u8 count, while generated `smsg_list_inventory_tbc_wrath.rs::read_inner`
checks body size up to 8201 and loops over any u8 count without checking 150;
its writer narrows item length to u8 and its size calculation has no native
150 cap. Thus source candidate accepts counts native rejects; native controls.

`S035-019F-SC-LIST-INVENTORY-MAX-COUNT-150-*` independently checks the 4,809-byte
maximum body and every strict prefix. `S035-019F-SC-LIST-INVENTORY-MAX-COUNT-PLUS-ONE-151-READ`
uses a nine-byte body containing count 151 and no records, proving rejection
precedes record reads. The constructor also rejects 151 and values above u8
range. Synthetic fixtures, not captures; tracked comparison and locators are in
[`tests/fixtures/spec_035/source-review.md`](../tests/fixtures/spec_035/source-review.md).

## ORACLE-035-AUCTION-COUNTED-RECORDS: Wrath declaration describes one item only

Owner: [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md), opcode `0x0256`
`CMSG_AUCTION_SELL_ITEM` (C→S). At pinned wow_messages revision
`c649e09477528a36472f8c05baff60c0fc7db4d6`, Wrath declaration
`wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_sell_item.wowm:11–19`
models a fixed 36-byte body with `unknown1` and `unknown2`; it has no
repeated-record syntax. Generated
`wow_world_messages/src/world/wrath/cmsg_auction_sell_item.rs::read_inner`
rejects `body_size != 36` and reads that fixed shape;
`write_into_vec` emits it and `size_without_header` returns 36. Opcode dispatch
in `world/wrath/opcodes.rs:704` routes 0x0256 to this reader. The `.wowm`
declaration has no attached 3.3.5 test case, and the generated
`to_test_case_string` method only renders a case; no message-specific generated
literal test was found. Thus generated code enforces the fixed-size defect but
provides no independent count-grammar fixture. Native build-12340
`Script_StartAuction` (`0x0059F990–0x0059FD5A`) writes the same single-item
36-byte shape with count 1 and item quantity. Native
`CGAuctionHouse__SellNextItem` (`0x0059BA80–0x0059BC8B`) writes a u32 record
count, repeated `(u64 item GUID, u32 quantity)` records, then bid, buyout and
duration. AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`
`AuctionHouseHandler.cpp::HandleAuctionSellItem` reads that counted grammar.
Native and AzerothCore control over the fixed-only source description; the two
words labeled unknown in wow_messages are count and item quantity for its
single-item form.

Canonical body length is `24 + 12 * item_count`; no application count limit is
imposed. Independent zero-, one-, and two-item fixtures
`S035-0256-CS-AUCTION-SELL-ZERO-ITEMS-READ`,
`S035-0256-CS-AUCTION-SELL-ONE-ITEM-READ`, and
`S035-0256-CS-AUCTION-SELL-TWO-ITEMS-READ` assert the count boundary, fixed and repeated forms.
Synthetic bytes, not captures; exact comparisons, row-level rationale, and
boundary/property tests are in the
[SPEC-035 dossier](../tests/fixtures/spec_035/source-review.md).

## ORACLE-035-REPAIR-RAW-OCTET: generated bool rejects representable flag bytes

Owner: [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md), opcode
`0x02A8` `CMSG_REPAIR_ITEM` (C→S). Native build-12340 sender paths in
`Script_RepairAllItems` (`0x00585C90..0x00585F57`),
`Script_PickupContainerItem` (`0x005D7FF0..0x005D84E4`),
`Script_UseContainerItem` (`0x005D8650..0x005D8B06`),
`CGCharacterInfo__PickupItem` (`0x005E85D0..0x005E8A55`), and
`CGCharacterInfo__UseItem` (`0x005E8A60..0x005E8BBC`) emit canonical 0/1 bytes.
Those outbound paths do not establish which byte values a receiver must reject.
Pinned AzerothCore `WorldSession::HandleRepairItemOpcode`,
`NPCHandler.cpp:759–771`, reads the field directly as `uint8 guildBank` without
range validation. Pinned wow_messages `cmsg_repair_item.wowm:8–14` declares
`Bool<u8>`; generated `read_bool_u8` panics for values other than 0 or 1. Per
source priority, native evidence is silent on receiver rejection and AzerothCore
admits the full octet, so the protocol codec preserves raw u8 rather than
copying the generated bool narrowing/panic.

`CmsgRepairItem` keeps the flag as raw u8. Synthetic literal
`S035-02A8-CS-REPAIR-ITEM-RAW-FLAG-READ` carries `0xFE`; public tests also exercise all
256 values for lossless decode/encode. See the row-level source comparison in
[`tests/fixtures/spec_035/source-review.md`](../tests/fixtures/spec_035/source-review.md).
No native client receiver or packet-capture claim is made.

## ORACLE-034-USE-ITEM: Wrath prefix and trajectory order

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md). Opcode 00AB C→S.
Reference `c649e09477`, `world/item/cmsg_use_item.wowm:36–63` and matching Wrath
`cmsg_use_item.rs` read/write/size, retains a separate spell-index octet and
places trajectory before targets. Attached item-use source fixture is 1.12,
not proof of the Wrath declaration.

Native build-12340 `SendCast` (`0x0080AC90..0x0080B5C5`) directly constructs
outgoing opcode `0x00AB`; its body writes three u8s, spell u32, full GUID, glyph
u32, raw flags, `SpellPutCastTargets`, then bit-02-selected trajectory and
movement. `SpellPutCastTargets` precedes the flag branch. The item branch emits
nested opcode `0x00B7`. This native sender path controls over the conflicting
wow_messages declaration. AzerothCore `SpellHandler.cpp`,
`WorldSession::HandleUseItemOpcode:58–195`, agrees on three u8s, spell, GUID,
glyph, raw flags, targets and bit-02 predicate; it reads trajectory after
`targets.Read` and preserves a u32 nested opcode. Supplemental parser's
post-9183 `HandleUseItem2` also corroborates that field order, but is not needed
to settle it. Shared target/movement layouts use SPEC-030/SPEC-018 contracts.

[Saved literal cases](../tests/fixtures/spec_034/README.md):
ITEM-USE-BASE 24, ITEM-USE-TRAJECTORY 33, ITEM-USE-MOVEMENT 68,
ITEM-USE-UNKNOWN-SELECTORS 68, ITEM-USE-TARGET-TRAJECTORY 42 and
ITEM-USE-TRAILING 25 bytes. Tests cover zero/object targets, both trajectory
shapes, raw unknown cast bits and nonzero movement selector preservation, exact
writes/sizes, every strict prefix and trailing rejection. These synthetic
fixtures establish body expectations, not captured traffic or full SPEC-034.

## ORACLE-034-TOGGLE-VISIBILITY: empty declarations omit native octets

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md). Opcodes 02B9
`CMSG_TOGGLE_HELM` and 02BA `CMSG_TOGGLE_CLOAK`, C→S. Pinned wow_messages
Wrath declarations and generated codecs specify zero-byte bodies. Native
build-12340 `CGPlayer_C__HideHelm`/`ShowHelm` and `HideCloak`/`ShowCloak`
sender paths construct the respective opcode, write exactly one u8 (0 for hide,
1 for show), and submit it. AzerothCore packet readers also consume one-byte
bools. Native sender traces override the empty declarations; local codecs expose
raw u8 values so they do not collapse wire bytes to application booleans.

Synthetic literals `S034-02B9-CS-HELM-HIDE`, `S034-02B9-CS-HELM-SHOW`,
`S034-02BA-CS-CLOAK-HIDE`, and `S034-02BA-CS-CLOAK-SHOW` assert exact body
bytes, one-byte lengths, empty-prefix truncation and trailing rejection in
[`tests/fixtures/spec_034/README.md`](../tests/fixtures/spec_034/README.md).
They are body fixtures, not captures or proof of every value accepted by native.

## ORACLE-034-REFUND-RESULT-WIDTH: enum declaration narrows native u32

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), opcode `0x04B5`
`SMSG_ITEM_REFUND_RESULT` (S→C). Pinned wow_messages declares the result as
`ItemRefundResult : u8` with values 0 and 10, then conditionally follows success
with three u32 cost words and five item/amount pairs. Its generated reader uses
a u8 selector and body-size range 9..61. Native build-12340
`OnVendorEvent` dispatches `0x04B5` to `CGPlayer_C__OnItemPurchaseRefundResult`
(`0x006D9B40..0x006DA06A`), which reads full GUID then a u32 result. Result 0
consumes three cost words plus five item/amount pairs; every nonzero result
consumes no tail, with recognized 10/11 UI branches and a generic unknown-value
branch. Native body sizes are 64 for success and 12 for nonzero failure.

AzerothCore `Player::RefundItem` (`Player.cpp:16038–16086`) also writes u32
status (10 on errors, 0 on success) and the same fixed success tail. Its packet
reserve hint is smaller than actual writes, but `ByteBuffer::append` grows the
buffer; reserve size does not change the wire layout. Native evidence controls
over wow_messages' u8 field. Preserve any nonzero u32 failure value losslessly;
do not copy application handling restrictions into the wire codec.

Synthetic regressions `S034-04B5-SC-REFUND-RESULT-SUCCESS-U32-STATUS`,
`S034-04B5-SC-REFUND-RESULT-FAILURE-U32-10`, and
`S034-04B5-SC-REFUND-RESULT-UNKNOWN-NONZERO-U32` cover 64/12-byte branches,
unknown-value preservation, exact encoding, strict prefixes and trailing
rejection in [`tests/fixtures/spec_034/README.md`](../tests/fixtures/spec_034/README.md)
and `tests/spec_034.rs`. No capture claim.

## ORACLE-034-EQUIPMENT-SET-LIST: wow layout omits index and packing

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), opcode `0x04BC`
`SMSG_EQUIPMENT_SET_LIST` (S→C). Pinned wow_messages declares a full set GUID,
CString name/icon, and 19 full equipment GUIDs, but omits the u32 set index.
Native `CGEquipmentManager__OnEquipmentSet` (`0x005AF490..0x005AF6BA`) reads a
packed GUID, u32 index, strings through bounded 128/256-byte NUL readers, then
19 packed GUIDs. AzerothCore `Player::SendEquipmentSetList` writes the same
sequence and uses packed GUIDs for both the set and equipment slots. Native
string widths include NUL terminators, giving 127/255 maximum content bytes.

The codec follows native and AzerothCore, keeps names as raw bytes, rejects
missing terminators within native widths, and does not import wow_messages'
non-native body-size/allocation limits or native UI ten-record cap. Synthetic
fixtures `S034-04BC-SC-EQUIPMENT-SET-LIST-EMPTY`, `...PACKED-RECORD`, and
`...MAX-NATIVE-STRINGS` cover empty, packed values, both maximum strings,
truncation and trailing-byte rejection in [`tests/fixtures/spec_034/README.md`](../tests/fixtures/spec_034/README.md).
Fixtures are not captures; native code establishes body reads, not framing or
universal EOF policy.

## ORACLE-034-EQUIPMENT-SET-SAVE: packed equipment GUID array

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), opcode `0x04BD`
`CMSG_EQUIPMENT_SET_SAVE` (C→S). Pinned wow_messages declaration and generated
codec use 19 full-width `Guid` equipment entries. Native
`CGEquipmentManager__SaveSet` (`0x005ADE50..0x005AE03C`) packs each of its 19
slots with `0x0076DD00`; AzerothCore `WorldSession::HandleEquipmentSetSave`
reads the same 19 packed GUIDs. Both sources agree on packed set GUID, u32
index, and two NUL strings before the slot array. Native string writer emits
source C-string length plus NUL without a field cap. AzerothCore's UTF-8,
16-byte name, 100-byte icon and index checks are handler/application policy and
are not codec constraints.

Synthetic fixtures `S034-04BD-CS-EQUIPMENT-SET-SAVE-EMPTY-STRINGS` and
`...PACKED-FIELDS` cover the 26-byte minimum, 19 packed slot values, raw string
bytes and strings beyond AzerothCore's limits. Public tests assert exact bytes,
all strict prefixes and trailing rejection in [`tests/fixtures/spec_034/README.md`](../tests/fixtures/spec_034/README.md).

## ORACLE-034-EQUIPMENT-SET-USE: packed item GUIDs

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), opcode `0x04D5`
`CMSG_EQUIPMENT_SET_USE` (C→S). Pinned wow_messages declares 19 records with
full-width item GUID plus raw source-bag/source-slot octets. Native
`CGEquipmentManager__UseEquipmentSet` (`0x005ADA20..0x005ADE4A`) sends exactly 19
records, each packed GUID and two u8 fields. AzerothCore
`WorldSession::HandleEquipmentSetUse` reads the same packed records. Native and
AzerothCore override the generated 190-byte full-GUID layout; preserve zero and
raw-one sentinel GUIDs and all bag/slot octets without applying handler policy.

Synthetic fixtures `S034-04D5-CS-EQUIPMENT-SET-USE-MINIMUM`,
`...PACKED-RECORDS`, and `...MAX-PACKED-GUIDS` cover minimum and maximum
packed sizes, all 19 records, exact bytes, strict prefixes and trailing
rejection in [`tests/fixtures/spec_034/README.md`](../tests/fixtures/spec_034/README.md).

## ORACLE-034-SOCKET-GEMS-RESULT: missing fourth enchantment word

Owner: [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), opcode `0x050B`
`SMSG_SOCKET_GEMS_RESULT` (S→C). Pinned wow_messages
`wow_message_parser/wowm/world/item/smsg_socket_gems_result.wowm` and
`wow_world_messages/src/world/wrath/smsg_socket_gems_result.rs` declare a full
item GUID and `u32[3]`, yielding a 20-byte body. Native build-12340 `OnItemEvent`
(`0x006E6330..0x006E64B4`, opcode registration at `0x006E8EB0..0x006E8EC0`)
reads one full GUID with `0x0047B400`, then four u32s with `0x0047B3C0`, and
passes all four values to `0x007081B0`. AzerothCore
`Item::SendUpdateSockets` (`Item.cpp:1069–1077`) writes full GUID plus values
from enchantment slots 2 through 5 inclusive; `Item.h:169–175` identifies
these as three socket slots and bonus enchantment. Both native and exercised
AzerothCore establish a 24-byte body; wow_messages omits the fourth u32.

Codec retains four raw u32 values in order; it does not impose socket semantics
or application rules. Synthetic `S034-050B-SC-SOCKET-RESULT-FOUR-ENCHANTMENTS`
fixture uses distinct values and tests exact writes, all strict prefixes and
trailing rejection in [`tests/fixtures/spec_034/README.md`](../tests/fixtures/spec_034/README.md).
Not a capture or proof of client EOF policy.

## ORACLE-060-RESULT-NARROWING: Referral failure selector

Owner: [SPEC-060](SPEC-060-refer-a-friend.md). Opcode 0421 S→C.
Declaration correctly casts ReferAFriendError to u32 on wire. Generated
`smsg_refer_a_friend_failure.rs::read_inner` narrows `read_u32_le` with `as u8`
before enum validation, potentially aliasing 00000109 to result 9. Writer/size
use four bytes. AC `ReferAFriendHandler.cpp:23–64`,
`WorldSession::HandleGrantLevel`, writes uint32(error) and CString only for 9.

Validate the full u32 selector; unsupported-layout error retains it unchanged.
[Independent fixtures](../tests/fixtures/spec_060/README.md):
`S060-0421-SC-RESULT-08` (4 bytes),
`S060-0421-SC-RESULT-09-NAME-ADA` (8 bytes), and
`S060-0421-SC-UNSUPPORTED-0109-UNKNOWN` (8 bytes). The last must never become
known result 9. Public regression `referral_failure_0x109_full_width_unknown_code_regression`
in [`tests/spec_060.rs`](../tests/spec_060.rs) verifies rejection with raw value
`0x109`; the same test covers `0x0E` and `u32::MAX`. This is a decoder narrowing
defect, not a declaration width defect or proof of native use of the synthetic
high selector.

## ORACLE-027-AREA-TRIGGER-CSTRING-SUFFIX: Counted line view passed as C string

Owner: [SPEC-027](implemented/SPEC-027-gameobject-interactions.md), implemented;
local regression is `area_trigger_message_rejects_azerothcore_multiline_c_string_suffix`
in [`tests/spec_027.rs`](../tests/spec_027.rs).

At pinned AzerothCore revision
`015976f5298ad374c4e6f8a8d22665946cb4ec32`,
`src/server/game/Server/WorldSession.cpp::WorldSession::SendAreaTriggerMessage`
(lines 283–293) calls `Acore::Tokenize(str, '\n', true)`, computes
`length = line.size() + 1`, writes that count, then evaluates `data << line.data()`.
`src/common/Utilities/Tokenize.cpp::Acore::Tokenize` (20–37) returns
newline-bounded `std::string_view` substrings into original `str`.
`src/server/shared/Packets/ByteBuffer.h` (212–230) has an exact-span
`std::string_view` overload, but `line.data()` has type `char const*` and selects
its C-string overload at 228–230. That overload constructs a view through the
first NUL; the view writer then appends one NUL. Consequently, for a
NUL-terminated backing string `A\nB`, the first emitted body is
`02 00 00 00 41 0A 42 00`: declared count 2 covers `A 0A` (not final-NUL
terminated), while `42 00` remain outside the counted span. Later token packets
are emitted separately. The exact-size `WorldPacket` argument is reserve capacity,
not a body-length constraint. A non-NUL-terminated backing `string_view` also
does not satisfy the selected C-string overload's precondition; no wire rule is
inferred from that misuse.

Native build-12340 registration `0x0052B5F1` selects shared handler
`0x00526530`; pinned dispatch bytes resolve `0x02B8` to case `0x005268E7`.
Case instructions `0x005268E7–0x00526936` read count with `0x0047B3C0`, then
call `0x0047B6B0` to obtain the pointer and advance by exactly count. Its bounds
check is `0x0047B290`. The case tests only null/first-byte-empty conditions,
passes the pointer downstream, and returns success; it has no explicit final-NUL
check or cursor-to-body-end comparison. This does not prove the outer dispatcher
accepts or rejects unread bytes, nor that the malformed AC body is a valid native
message.

Decision: this is an AzerothCore sender bug, not an alternate native wire
contract. Keep the declared count-delimited `SizedCString` shape, required final
NUL, and complete-body exact-boundary validation. Do not broaden the decoder to
emulate malformed server output or claim native rejection. Fixture
`S027-02B8-SC-AC-MULTILINE-MISMATCH-READ`
(`tests/fixtures/spec_027/area-trigger-message-ac-multiline-mismatch.hex`) is a
source-derived malformed-output witness, not an accepted native fixture; the
named regression asserts only that local decoder reports the non-NUL counted
terminator. Tracked source/native analysis and remaining uncertainty are in the
[SPEC-027 dossier](../tests/fixtures/spec_027/README.md).

## ORACLE-027-DESTRUCTIBLE-SIGNED-CHANGE: Native signed discriminator

Owner: [SPEC-027](implemented/SPEC-027-gameobject-interactions.md). The initial
public model exposed destructible-building `change` as `u32`, hiding the native
sign semantics. AzerothCore `GameObject::ModifyHealth` takes `int32 change` and
writes `uint32(-change)` followed by `uint32(spellId)`; therefore its method
argument is not emitted verbatim. Native `BuildingDamageHandler`
(`0x00753730`) compares the first wire word with a signed `jle`
(`0x00753771–0x00753776`) and negates it on one branch
(`0x007537E4–0x007537E5`). Model the on-wire field as signed `i32 change`,
without converting to/from AzerothCore's method argument; retain all bit
patterns through explicit little-endian signed I/O, and leave `spell_id` as
`u32`.

Named regression `destructible_damage_reads_mixed_packed_guids_and_signed_change`
checks negative `0x89ABCDEF` as `-1985229329`. The positive literal
`S027-0032-SC-DAMAGE-POSITIVE-CHANGE-{READ,WRITE,LENGTH,PREFIX,TRAIL}` is
`00 00 00 ff ff ff 7f d4 c3 b2 a1`; maximum-packed fixture checks
`i32::MIN` and raw `u32::MAX` spell ID.
Tests use independent decode values and constructed writes. No gameplay meaning
beyond preserving signed wire interpretation is imposed. The fixture's `change`
value is the on-wire scalar; tests do not infer AzerothCore API-to-wire sign
conversion.

## ORACLE-028-ATTACKER-STATE: Native conditional shape

Owner: [SPEC-028](implemented/SPEC-028-combat-control-and-duels.md). Independent
read/write literals and exact branch values are recorded in
[`native-cases.md`](../tests/fixtures/spec_028/native-cases.md):
`S028-014A-SC-ATTACKER-STATE-{BASE,ABSORB-RESIST,BLOCK-RAGE,UNKNOWN-TAIL}-*`
and
`S028-014A-SC-ATTACKER-STATE-{ABSORB-BIT-20-ONLY,ABSORB-BIT-40-ONLY,RESIST-BIT-80-ONLY,RESIST-BIT-100-ONLY,BLOCK-ONLY,RAGE-ONLY}-*`.

At pinned wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6`,
`wow_message_parser/wowm/world/combat/smsg_attackerstateupdate_3_3_5.wowm`
declares one absorb and resist word, an `UNK19` word, and ten float words in the
`UNK1` branch. The generated Rust codec
`wow_world_messages/src/world/wrath/smsg_attackerstateupdate.rs` applies a
`24..=3176` body-size cap and follows those scalar/tail declarations.

At pinned AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`,
exercised `Entities/Unit/Unit.cpp::Unit::SendAttackStateUpdate` emits a `u8`
record count, 12-byte damage records, one absorb and resist `u32` per record
when selected, block/rage conditionals, and ten float words in `UNK1`. It has no
`UNK19` output. Native build-12340 `OnUnitCombatEvent` (`0x00756800`, registered
for `0x014A` at `0x00756BFE`) reads count-sized absorb/resist arrays and block
and rage conditionals, and has no `UNK19` payload branch. Under `UNK1`,
`ATTACKROUNDINFO__Unpack` (`0x00755630`) attempts ten float reads followed by a
trailer word, matching the source-declared `u32 + 10*f32 + u32` tail. The
scalar/float `CDataStore` readers bounds-check each read but return the store
object regardless of the check; the handler ignores the return and its
destination struct was zero-initialized. The native read sequence corroborates
the tail shape, but ignored read failures do not establish strict EOF validity.
The `u8` count sizes native array loops; generated body-size cap is not a native
validity rule.

Decision: use the two-source ten-float `UNK1` wire tail, per-record arrays and
order exercised by AzerothCore, and omit the unobserved `UNK19` payload. Native
read failures are not elevated into a strict validity rule. Preserve all flag bits. Each selected array length
equals record count, including present zero entries. Minimum body is 24 bytes.
Maximum is 5196 bytes:
`(4 + 9 + 9 + 8 + 1) + 255*(12 + 4 + 4) + (1 + 4 + 4 + 4 + 4 + 48)` for maximum
packed GUIDs, records, both arrays, victim/unknown suffix, block, rage, and the
48-byte source-defined `UNK1` tail. The local maximum-count constructor regression and ten independent branch
literals are named in the fixture dossier. This is static reader/writer evidence, not a packet capture.

## ORACLE-028-ENVIRONMENTAL-DAMAGE: Packed GUID and field order

Owner: [SPEC-028](implemented/SPEC-028-combat-control-and-duels.md). Independent
literal `S028-01FC-SC-ENVIRONMENTAL-DAMAGE-PACKED-GUID-*` and expected values
are recorded in [`native-cases.md`](../tests/fixtures/spec_028/native-cases.md).

The pinned wow_messages declaration and generated shared Rust codec use a full
GUID and scalar order `damage, absorb, resist`.
AzerothCore `Server/Packets/CombatLogPackets.cpp::EnvironmentalDamageLog::Write`
writes full `Victim`, raw type, `Amount`, `Resisted`, `Absorbed`. Native
`OnUnitCombatEvent` (`0x00756800`, opcode registration `0x00756C56`) reads a
packed GUID, type byte, then amount/resisted/absorbed `u32`s. Native packed-GUID
handling overrides the source full-GUID declaration; operational AzerothCore
and native agree on scalar order, while wow_messages swaps absorb/resist.

Decision: packed victim GUID + raw type + amount/resisted/absorbed, with body
length 14–22. Codec preserves unknown damage-type values and does not apply
school/type catalog policy. No packet capture is claimed.

## ORACLE-028-CANT-ATTACK: Native dispatch branch reads no body

Owner: [SPEC-028](implemented/SPEC-028-combat-control-and-duels.md). Accepted
empty literal `S028-0149-SC-CANT-ATTACK-EMPTY-{READ,WRITE,LENGTH,TRAIL}` is
listed in [`native-cases.md`](../tests/fixtures/spec_028/native-cases.md).

Pinned wow_messages `combat/smsg_attackswing_cant_attack.wowm` and its shared
Rust codec declare an empty body. AzerothCore
`Entities/Player/PlayerMisc.cpp::Player::SendAttackSwingCantAttack` constructs a
zero-payload packet, although its pinned checkout has no callsite. Pinned
TrinityCore 3.3.5 revision `92127cd6252edb96fbfa36540db0eba17d0031fa` supplies
an exercised counterpart: `Entities/Player/Player.cpp:1037` calls
`Player::SendAttackSwingCantAttack` (`20068–20071`), and
`Server/Packets/CombatPackets.h::AttackSwingCantAttack` has no fields and packet
size zero.

Native registration `0x00756C45` routes opcode `0x0149` to shared
`OnUnitCombatEvent` (`0x00756800`). The jump-table entry at `0x00756BBC`
(index `0x0149 - 0x0143`) targets `0x00756A41`, shared with `0x0148`. That
branch makes no `CDataStore` reads. Earlier notes incorrectly attributed
`0x00756A5D` to `0x0149`; dispatch first checks `opcode == 0x01FC` at
`0x00756819`, and only that environmental-damage path reaches `0x00756A5D` and
its packed-GUID/type/three-word reads (`CGUnit_C__HandleEnvironmentDamage`,
`0x00755270`). The earlier speculative 16-byte interpretation came from
misidentifying that separate branch and is withdrawn.

Decision: encode/decode only the empty message. This is supported by both
pinned source writers and the native shared no-read branch. No alternate body
or native read-failure oddity is claimed; reopen only on concrete contrary
wire evidence.

## Verification performed for this reference review

One-time audits outside the repository checked unchanged catalog ownership,
login declarations and update fields, exact source ranges, all feature revision
pins, and the literal body fixture lengths/values above. They are evidence
checks, not production decoder tests or automated architecture enforcement.

Focused tests against the pinned reference were run with:

```sh
CARGO_TARGET_DIR=/tmp/wrath-protocol-oracle-target cargo test \
  --manifest-path .upstream/wow_messages/wow_world_messages/Cargo.toml \
  --locked --offline --no-default-features --features wrath \
  --lib util::functions::wrath::tests
CARGO_TARGET_DIR=/tmp/wrath-protocol-oracle-target cargo test \
  --manifest-path .upstream/wow_messages/wow_world_messages/Cargo.toml \
  --locked --offline --no-default-features --features wrath,sync \
  --lib world::wrath::smsg_monster_move
```

Results: nine helper/tail tests and nine message fixture tests passed. The
reference emitted pre-existing unused/dead-code warnings. These runs establish
reference regression behavior only, not native capture validation or local
codec coverage. Reference checkout remains clean.

Local fixed-target and structural tests are not native codec coverage or these
oracle-defect regressions. Current completion checks run through `make check`.
See the [bootstrap document](../docs/bootstrap.md) for gate coverage and
structural/manual scope. No fuzz or native codec assurance is claimed.

## ORACLE-036-LOOT-ERROR: Error response has no success tail

Owner: [SPEC-036](implemented/SPEC-036-loot-and-rolls.md). At pinned wow_messages
`world/loot/smsg_loot_response.wowm:131–142`, `loot_error` is conditional on
`loot_method == ERROR`, but `gold`, `amount_of_items`, and `items` follow the
conditional unconditionally. Its named success fixture does not cover error.

Pinned AzerothCore `Entities/Player/Player.cpp::Player::SendLootError`,
`Player.cpp:8379–8385`, emits GUID, `LOOT_NONE` method byte, and error byte only
(10-byte body). Normal `Player::SendLoot` writes GUID, method, and `LootView`
(`Player.cpp:8362–8367`). Native `CGPlayer_C__OnLootResponse`
(`0x006D53B0..0x006D5827`) reads GUID and method; ERROR reads one error byte
then returns through error handling without reading gold/count/items. For
non-error methods, native reads u32 gold, u8 item count and item records. Its
18-item display clamp is application behavior, not a wire count limit.

Decision: layout is `guid, ERROR, loot_error` for error; successful method
uses `guid, method, gold, u8 count, count-sized items`. AC output and native
branch agree against wow_messages' unconditional tail. Native handler does not
prove EOF/trailing-byte rejection; no packet capture is claimed. Independent
regression `LOOT-ERROR-DIDNT-KILL-10B` (`<guid:u64-le> 00 00`) is implemented
in `src/world/messages/loot/loot_response.rs` and tested with empty-success and
multi-item literals in `tests/fixtures/spec_036/README.md` and
`tests/spec_036.rs`. Canonical SPEC-036 completion is archived in
[`SPEC-036`](implemented/SPEC-036-loot-and-rolls.md); this correction remains
covered by the same independent fixtures.

## ORACLE-036-LOOT-START-ROLL-COUNT: Native body includes item_count

Owner: [SPEC-036](implemented/SPEC-036-loot-and-rolls.md). Pinned wow_messages
`world/loot/smsg_loot_start_roll.wowm` declares GUID, map, slot, item, suffix,
property, countdown and flags: six u32 words and a 33-byte candidate. AzerothCore
`Groups/Group.cpp::Group::SendLootStartRoll` and
`SendLootStartRollToPlayer` write an additional `uint32(r.itemCount)` between
random-property and countdown, yielding seven u32 words and a 37-byte body.

Native `LootRoll__Start` (`0x006FB2C0..0x006FB468`), reached from registered
`SMSG_LOOT_START_ROLL` opcode `0x02A1` through `OnLootEvent`, reads seven u32
words after the full GUID and then one flags byte. The first word is compared
to the current map identifier; subsequent reads consume remaining fields in
AzerothCore order. Native and AC therefore reject wow_messages' 33-byte
candidate.

Decision: preserve `item_count:u32`. Independent literal
`S036-02A1-SC-LOOT-START-ROLL-37B` is 37 bytes, uses distinct values for each
word, and is tested through the public codec in `tests/spec_036.rs`. Native
static code does not prove server captures or strict EOF/trailing-byte policy.

## ORACLE-040-QUESTGIVER-STATUS: Status width is u8

Owner: [SPEC-040](implemented/SPEC-040-quests.md). Pinned wow_messages
`world/quest/smsg_questgiver_status.wowm:3–6` declares a full GUID and u32
`QuestGiverStatus`.

Pinned AzerothCore `Entities/Creature/GossipDef.cpp::PlayerMenu::SendQuestGiverStatus`,
`GossipDef.cpp:378–385`, writes GUID then `uint8(questStatus)`.
Native `OnQuestGiverEvent` (`0x006D7F10`, opcode `0x0183` branch) dispatches to
`CGPlayer_C__OnQuestGiverStatus` (`0x006D11C0`), which reads full u64 GUID and
u8 status. Both operational paths establish a 9-byte body; source's u32 is wrong.

Decision: use `guid:u64 + status:u8`; retain numeric status as an unvalidated
wire value rather than importing server/application status policy. Independent
regression `S040-0183-SC-QUESTGIVER-STATUS-U8` uses GUID
`0x1122334455667788`, raw status `0xFE`, and body
`88 77 66 55 44 33 22 11 fe`; see
[`tests/fixtures/spec_040/README.md`](../tests/fixtures/spec_040/README.md).
No packet capture claimed.

## ORACLE-040-QUEST-QUERY-ITEM-WIDTH: quest objective items are pairs

Owner: [SPEC-040](implemented/SPEC-040-quests.md). The cached native build-12340
`QuestCache__Unpack` (`0x007F70E0..0x007F73FF`) performs two u32 reads for
each of six required-item records at `0x007F73A7..0x007F73CE`, then reads four
objective strings at `0x007F73D0..0x007F73F6`. This establishes 6 × 8-byte
records followed immediately by four NUL-terminated strings.

Pinned AzerothCore `PlayerMenu::SendQuestQueryResponse`,
`Entities/Creature/GossipDef.cpp:634–641`, writes only `RequiredItemId` and
`RequiredItemCount` for each of six records, then four objective-text strings.
The sources agree. Pinned wow_messages `smsg_quest_query_response.wowm:147`
reuses `QuestItemRequirement`; its shared definition in
`world/quest/smsg_questgiver_request_item.wowm:1–5` has item ID, count, and
display ID. The generated response reader decodes six 12-byte records and its
size method accounts for `6 * 12`, shifting objective-text parsing by 24 bytes.
The Rustshire-pinned protocol revision
`c9c89aad75291fdfe04bfdc2a8f12699b83c8f63` likewise uses this shared 12-byte
type in `template_response.rs` and declares a 396-byte fixed body; the corrected
model uses a separate 8-byte type and 372-byte fixed body.
No independent message-specific wow_messages byte fixture was found; its
`to_test_case_string` formatter is not such a fixture. That shared three-word
layout is valid in questgiver request-items/offer-reward messages, not in
quest-query objective requirements.

Decision: model `SMSG_QUEST_QUERY_RESPONSE` required items separately as
`QuestRequiredItem { item_id, item_count }` (8 bytes). Preserve 12-byte
`QuestItemRequirement` and `QuestGiverReward` records in their other contexts.
Independent synthetic fixture and public regression
`S040-005D-SC-QUEST-QUERY-FULL-TEMPLATE` /
`quest_747_required_item_pairs_preserve_following_objective_text_alignment`
verify quest 747 pairs 4739 × 7 and 4740 × 7 plus following text alignment. No
packet capture or native EOF behavior is claimed.

## ORACLE-029-CORPSE-DELAY-MILLISECONDS: delay word is milliseconds

Owner: [SPEC-029](implemented/SPEC-029-death-and-resurrection.md); implemented
codec preserves raw milliseconds. Mandatory pins: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

- `world/resurrect/smsg_corpse_reclaim_delay.wowm` declares `Seconds`; generated
  `world/shared/smsg_corpse_reclaim_delay_vanilla_tbc_wrath.rs` converts to/from
  `Duration::from_secs`.
- Native opcode dispatch at `0x00526530` maps `0x0269` through `0x0052B57E`;
  handler branch `0x005267D8` reads u32 and calls `0x00513A80`. That function
  adds the raw value to `OsGetAsyncTimeMs` (`0x0086AE20`, symbol-index name),
  establishing milliseconds.
- AC `Player::CalculateCorpseReclaimDelay` (`Player.cpp:13238`) multiplies the
  seconds-based delay by `IN_MILLISECONDS`; `SendCorpseReclaimDelay`
  (`Player.cpp:13275–13278`) writes that raw u32. Native and AC agree on a
  four-byte word, not wow_messages' seconds conversion.

Contract correction: preserve raw u32 milliseconds. Independent
`S029-0269-SC-CORPSE-RECLAIM-DELAY-MILLISECONDS` (`78 56 34 12`) and zero/u32::MAX
boundary fixtures are recorded in
[`SPEC-029 fixtures`](../tests/fixtures/spec_029/README.md) and pass public read/write tests.

## ORACLE-029-DEATH-LOCATION-MAP-WORD: map is raw u32

Owner and pins: SPEC-029 and revisions above.

- `smsg_death_release_loc.wowm` and generated Wrath codec use closed `Map`; the
  reader converts u32 with `try_into`, rejecting values outside the catalog.
- Native `OnPlayerEvent` reads one u32 map word and three f32 values without
  enum conversion. AzerothCore
  `src/server/game/Entities/Player/Player.cpp::Player::ResurrectPlayer` and
  `Player::RepopAtGraveyard` write the four raw words. `ResurrectPlayer` sends
  `uint32(-1)` with zero coordinates to clear the spirit-healer marker;
  `RepopAtGraveyard` sends closest-grave map/coordinates.

Contract correction: preserve raw map u32 and all three float words. The AC
`0xFFFFFFFF` marker is not representable by the closed Map enum. Independent
`S029-0378-SC-DEATH-RELEASE-CLEAR-MAP` and raw-float-word fixtures are recorded in
the [SPEC-029 fixture dossier](../tests/fixtures/spec_029/README.md) and pass public read/write tests.

## ORACLE-029-RESURRECT-REQUEST-RAW-FLAGS: suffix is two raw octets

Owner and pins: SPEC-029 and revisions above.

- Pinned wowm/generated codec declares one strict Bool after the sized CString.
  Native `OnResurrectRequest` (`0x006DBD00`) reads two u8 values and stores them
  separately. Its nonempty-name path passes EDI to `CGGameUI__OpenResurrectRequest`
  (`0x00512500`); the fields are not explicit arguments there.
  `Script_ResurrectHasSickness` (`0x005159C0`) and `Script_ResurrectHasTimer`
  (`0x00515A00`) observe first and second globals, treating nonzero as true.
- AC's ordinary writer emits a two-octet post-name suffix because CString adds
  NUL, then explicit zero, then its caster-dependent octet. Native interprets
  those two positions through sickness/timer accessors; AC comments do not
  override native field behavior. Its conditional `NO_RES_TIMER` u32 is an
  AzerothCore extension, not a native field: native reader does not consume it,
  so the canonical codec excludes it and rejects it as trailing data. This does
  not claim native EOF behavior.

Contract correction: represent both fields as raw u8, preserving nonzero values;
do not use strict Bool decoding. Independent
`S029-015B-SC-RESURRECT-REQUEST-RAW-FLAGS` fixture and named
`S029-015B-SC-AC-NO-RES-TIMER-REJECT` regression are recorded in the
[SPEC-029 fixture dossier](../tests/fixtures/spec_029/README.md).

## ORACLE-029-RESURRECT-FAILED: native empty-body action vs ArcEmu-only field

Owner and pins: SPEC-029 and revisions above.

- Native registration at `0x006E8BA7` routes `0x0252` to `0x006CE470`, which
  calls `0x00520F70` (`CGGameUI__UpdateActivePlayer`) and returns. The active
  player-refresh action reads no packet fields. Under the active-handler rule,
  this establishes a valid empty body, but not native EOF or suffix behavior.
- Pinned AzerothCore has opcode metadata only (`Opcodes.h:624`, `Opcodes.cpp:725`)
  and no matching packet writer/body reader. Supplemental TrinityCore 3.3.5
  revision `92127cd6252edb96fbfa36540db0eba17d0031fa` likewise supplies only
  opcode metadata. Pinned wow_messages declares a four-byte u32 but its source
  comment says ArcEmu is the only emulator with that field; no Wrath test exists.
- Native evidence controls: implement the empty body and do not adopt the
  ArcEmu-only u32. Complete-body decoding rejects suffixes as local API policy;
  no native EOF claim is made. Independent fixture
  `S029-0252-SC-RESURRECT-FAILED-EMPTY` records the valid zero-byte body.

`tests/spec_010.rs::catalog_boundary_and_fixture_evidence_are_explicit`
checks `LayoutCandidate` evidence and `Implemented` codec status. Native EOF
and suffix behavior remain unknown.

## Remaining discrepancies and closure

[CONTRACT.md](CONTRACT.md) retains remaining calendar and Warden obligations;
closed movement, transfer and compound-envelope reviews remain in archived specs. Corrected reference revision
alone does not resolve these. Original login instructions now close realm raw
footer, survey04, proof tails and nonzero reconnect keys; see new entries above.
Remaining concrete source conflicts have saved byte comparisons:
- [SPEC-018](../tests/fixtures/spec_018/README.md): unequal sine/cosine samples
  distinguish semantics; supplemental Wrath reader supports AC order, not a
  supplied original native capture.
- [SPEC-022](../tests/fixtures/spec_022/README.md): 0008 world-teleport request
  is 24 bytes in AC versus 32 in gtker with explicit client-command evidence;
  do not assume the shorter reader is correct.
- [SPEC-029](../tests/fixtures/spec_029/README.md): empty-name resurrection
  is 14 bytes in wow_messages versus 15/19 in AC; native sickness/timer accessors
  establish the two-octet suffix. AC's `NO_RES_TIMER` extension is excluded
  from the canonical codec because native reader does not consume it; native
  EOF is not claimed. `SMSG_RESURRECT_FAILED` has a valid empty body under the
  active-handler rule; its ArcEmu-only wow_messages u32 is not Wrath layout, and
  native EOF remains untraced. `CMSG_GHOST` is reviewed catalog-only/nonblocking
  after all six native literal hits were disambiguated.

SPEC-018's physical slot layout is resolved and implemented with raw A/B names;
only trigonometric labels remain unknown. Other listed discrepancies retain
their owning specs' evidence status. None of these synthetic bytes is a capture.
Independent [SPEC-012 header vectors](../tests/fixtures/spec_012/README.md)
matched published public wow_srp APIs using random ProofSeeds and known key;
private fixed-seed constructor is not needed for header ciphertext replay.

SPEC-001 also documents permissive login length/constant readers, closed metadata
tags and unchecked account-length writes; its independent fixtures remain required.

These are evidence/fixture requirements for future implementation in numeric
spec order. No world or reputation codecs may bypass the active spec. Mark a
regression implemented only when its production codec and public-byte tests
exist and pass without ignored references; retain its fixture ID and provenance.

## ORACLE-041-NPC-TEXT-LANGUAGE-WIDTH: native field is u32, generated field is u8

Owner: [SPEC-041](implemented/SPEC-041-gossip-and-npc-dialog.md). Pins: AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, and native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

- Native `ReceiveNPCText` (`0x00635210..0x0063522A`) passes the input buffer to
  `DBCache__NPCText__AddItems` (`0x0067D270..0x0067D464`) in single-record mode.
  `AddItems` reads the text ID as u32, then calls `NPCText__Unpack`
  (`0x0098E2C0..0x0098E3E9`) on the same reader. Unpack loops exactly eight
  alternatives. Per alternative it reads f32 probability, two NUL strings, a
  four-byte word, then three pairs of four-byte words. Native helper
  `0x0047B3C0` checks four bytes, loads u32, and advances its cursor by four.
  `NPCText__Pack` (`0x0098E1F0..0x0098E2BF`) independently writes a four-byte
  value after the two strings and before the three pairs.
- AzerothCore `WorldSession::HandleNpcTextQueryOpcode`,
  `Handlers/QueryHandler.cpp:286–357`, names that field `Language` and writes
  it as u32. Pinned wow_messages
  `world/gossip/smsg_npc_text_update.wowm` declares `Language`, but generated
  Wrath `world/wrath/npc_text_update.rs::NpcTextUpdate::read` reads only u8.
  Native receive-path widths and exercised AzerothCore writer agree; generated
  field width is wrong.

Contract correction: preserve `language:u32` without enum filtering. Independent
fixture `S041-0180-SC-SMSG_NPC_TEXT_UPDATE-EIGHT-RECORDS` and full call-path
notes are in [the final SPEC-041 review](../docs/evidence/spec-041-gossip-review.md)
and [fixture dossier](../tests/fixtures/spec_041/README.md). Static code does
not establish packet captures or trailing-byte/EOF policy.

## ORACLE-041-GOSSIP-RECORD-RAW-VALUES: generated quest level narrows and flags reject native octets

Owner: [SPEC-041](implemented/SPEC-041-gossip-and-npc-dialog.md). Pins: native
build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

- Native `CGGossipInfo__OnGossipMessage` (`0x0058B1B0..0x0058B395`) reads
  quest level as u32 and stores it in the client's 32-bit level field. It reads
  `coded` and `repeatable` as raw u8 values without 0/1 validation; the option
  selection path tests only coded bit 0, while repeatable is used as a nonzero
  truth value. wowdecomp `GossipInfo.cpp:209–266` and `GossipInfo.h:10–25`
  reconstruct these raw field types and assignments.
- AzerothCore `PlayerMenu::SendGossipMenu` (`Entities/Creature/GossipDef.cpp:197`)
  writes level as signed int32 and emits boolean octets from bool fields, hence
  canonical 0/1 output. Pinned wowm declares `Level32`, `Bool coded`, and
  `Bool repeatable`; generated `GossipItem::read` and `QuestItem::read` reject
  bool octets other than 0/1, and `QuestItem::read` narrows level to the u8-backed
  `Level` type. Those generated semantics do not match native raw receive
  behavior for noncanonical flag octets or high level bits.

Contract correction: store and encode quest level as raw u32, and preserve both
flag octets as raw u8. Independent fixture
`S041-017D-SC-SMSG_GOSSIP_MESSAGE-MIXED-OPTIONS-QUESTS` exercises coded bytes
`0x81`/`0x02`, repeatable `0x80`, and level `0xA1B2C3D4`. The full source/native
comparison is in the [SPEC-041 dossier](../docs/evidence/spec-041-gossip-review.md)
and [fixture index](../tests/fixtures/spec_041/README.md). These are synthetic
wire tests, not captured traffic.

## ORACLE-042-GROUP-ACCEPT-ROLES: wowm omits raw u32 body

Owner: archived [SPEC-042](implemented/SPEC-042-groups-and-raids.md). Pins: native build 12340
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

- Native `CGPlayer_C::AcceptGroup` (`.text 0x006D4450..0x006D44C1`) sends
  opcode `0x72`, then its raw roles argument from `[ebp+8]` through helper
  `0x0047B0A0`. That helper (`0x0047B0A0..0x0047B0F0`) reserves/writes four
  bytes (`movl` at `0x0047B0E4`) and advances its cursor by four (`0x0047B0E7`);
  x86 byte order establishes a little-endian u32. The exact sender trace is in
  the [SPEC-042 dossier](../docs/evidence/spec-042-review.md).
- Pinned wowdecomp `Object/ObjectClient/Player_C.cpp::AcceptGroup` at
  `0x006D4450` reconstructs opcode then `msg.Put(roles)`. AzerothCore
  `Handlers/GroupHandler.cpp::HandleGroupAcceptOpcode`, lines 240–243, skips a
  `uint32`. In contrast, wowm
  `world/social/cmsg_group_accept.wowm:5–7` declares no fields, and its generated
  Wrath codec rejects any nonempty body. Native sender/reconstruction and
  exercised server reader corroborate one raw roles word; wow_messages' empty
  body is a source discrepancy, not native truth.

Contract correction: body is exactly one raw little-endian `u32 roles`; preserve
all bits without assigning application role semantics. Independent synthetic
fixture `S042-0072-CS-ROLES-U32` and public exact-byte/truncation/trailing/
arbitrary-input tests are tracked in [SPEC-042 fixtures](../tests/fixtures/spec_042/README.md)
and `tests/spec_042.rs`. No captured traffic or native EOF policy is claimed.

## ORACLE-049-PET-RENAME-DECLINED-TAIL: wowm omits five client strings

Owner: [SPEC-049](implemented/SPEC-049-pets-and-stables.md). Pins: AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, and native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

- Native `CGPetInfo__PetRename` (`0x005D4A00..0x005D4AC8`) writes full GUID,
  NUL-terminated name, and one-byte selector. For nonnull declined-name input,
  it writes selector 1 followed by exactly five strings; null input writes zero.
- AzerothCore `WorldSession::HandlePetRename`,
  `Handlers/PetHandler.cpp:819–909`, reads the same conditional five strings.
- Pinned wowm `world/pet/cmsg_pet_rename.wowm:8–14` declares GUID, CString,
  and Bool, but omits the five strings. Its generated Wrath codec is therefore
  incomplete for native client request branch.
- Wire contract follows directly observed native and matching exercised server
  parsing: full u64 GUID, CString, raw selector u8, five CStrings iff selector
  is nonzero. Preserve raw nonzero selector and name bytes; do not impose name
  policy in codec.

Independent fixtures `S049-0177-CS-PET-RENAME-SINGLE-READ`,
`S049-0177-CS-PET-RENAME-MAX-GUID-READ`, and
`S049-0177-CS-PET-RENAME-INCLUDED-READ`, plus public regression
`pet_rename_matches_native_conditional_declined_name_layout`, are tracked in [SPEC-049 fixtures](../tests/fixtures/spec_049/README.md).
Synthetic bodies do not establish captures or native EOF behavior.

## ORACLE-049-PET-ACTION-FEEDBACK-TAIL: native conditional spell ID

Owner: [SPEC-049](implemented/SPEC-049-pets-and-stables.md). Pins: AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, pinned wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`, and native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

- Native registration at `0x005D6E0E` maps `0x02C6` to
  `CGPetInfo__OnPetActionFeedback` (`0x005D4DA0..0x005D4EAB`). It reads a u8
  feedback value. Values 2 and 3 each read one u32 spell ID before handled
  return; values 1 and 4, plus default values including zero, return without a
  second datastore read. The original instructions are corroborated by
  wowdecomp `Ui/PetInfo.cpp:406–446`, which identifies the conditional u32 as
  `spellId` in both branches. Native EOF/trailing-byte policy is not established.
- AzerothCore `Unit::SendPetActionFeedback`, `Entities/Unit/Unit.cpp:12993–
  13001`, writes one u8. Its only located caller is
  `Handlers/SpellHandler.cpp:633`, which sends `FEEDBACK_PET_DEAD = 1`; this
  exercises a native one-byte branch but does not establish layouts for values
  2 or 3.
- Pinned wowm `world/pet/smsg_pet_action_feedback.wowm:10–16` declares one
  `PetFeedback:u8` with values 1–4 and no conditional tail. This omits native
  branches 2 and 3; ACore's located caller exercises only feedback value 1.

Native-selected body contract: feedback u8, followed by raw u32 spell ID iff
feedback is 2 or 3; other values consume no additional fields on the traced
handler path. The corrected runtime codec preserves unknown feedback octets and
protects selector/tail presence at construction. User approved this canonical
SPEC-049 correction under SPEC-071. Fixtures
`S049-02C6-SC-PET-ACTION-FEEDBACK-ZERO-READ`,
`S049-02C6-SC-PET-ACTION-FEEDBACK-KNOWN-READ`,
`S049-02C6-SC-PET-ACTION-FEEDBACK-RAW-READ`,
`S049-02C6-SC-PET-ACTION-FEEDBACK-SPELL-ZERO-READ`, and
`S049-02C6-SC-PET-ACTION-FEEDBACK-SPELL-MAX-READ` cover all no-tail/conditional
branches, exact sizes, every strict prefix, and trailing
bytes. Static evidence establishes no capture or EOF/unread-suffix claim.

## ORACLE-049-STABLED-PET-LOYALTY: wowm inserts non-native u32

Owner: [SPEC-049](implemented/SPEC-049-pets-and-stables.md). Pins: AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, and native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

- Native `CGStableInfo__OnStableList` (`0x005A11A0..0x005A132D`) reads each
  record as three u32 words, NUL-terminated name, then one u8 flags/slot word.
  Loop count comes from the prior u8 pet count. No fourth u32 is read.
- AzerothCore `WorldSession::SendStablePet`, `Handlers/NPCHandler.cpp:355–415`,
  writes the same pet-number, creature-entry, level, name, and u8 flags sequence.
- Pinned wowm `world/pet/msg_list_stabled_pets_server.wowm:3–13` inserts
  `loyalty: u32` between name and slot. This field is absent from both native
  client parsing and matching exercised AzerothCore writer.

Selected native body contract omits loyalty. Independent fixtures
`stable-list-server-empty.hex` and `stable-list-server-multiple.hex` retain
three u32 words, CString, u8 per record. Public regression
`stable_list_server_validates_count_and_preserves_nested_records` verifies exact
bytes, every truncation prefix, and trailing-byte rejection.

## ORACLE-049-STABLED-PET-NAME-CAPACITY: full native name buffer does not validate skipped byte

Owner: [SPEC-049](implemented/SPEC-049-pets-and-stables.md). Pins: native
build-12340 PE SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

- Native `CGStableInfo__OnStableList` (`0x005A11A0..0x005A132D`) passes
  destination `0x00C0F4EC` and capacity `0x50` to `CDataStore::GetString`
  (`0x0047B480`) at `0x005A127B..0x005A1284`, after three u32 record fields
  and before the slot u8. The native receiver structure declares
  `char m_name[80]` (`StableInfo.h`, `StablePetInfo`, offsets `0x000C..0x005B`);
  the helper implementation is at `0x0047B480..0x0047B55D`. It copies up to the
  supplied capacity and stops early on NUL. If all 80 bytes are copied without
  NUL, instructions `0x0047B53E..0x0047B554` advance the datastore cursor by one
  more byte without checking its value; the handler then reads state at
  `0x005A1289..0x005A1290` and continues. An 80-byte content string followed by
  NUL therefore reaches state parsing even though NUL is not copied into
  `char[80]`. No native rejection limit for longer content was established.
- wowdecomp `WoW/Source/Ui/StableInfo.cpp::Packet_MSG_LIST_STABLED_PETS`
  uses `sizeof(pet.m_name)` and `StableInfo.h` confirms the 80-byte array.
  AzerothCore `WorldSession::SendStablePet`,
  `Handlers/NPCHandler.cpp:355–415`, writes pet names with
  `ByteBuffer::operator<<(std::string_view)` (`src/server/shared/Packets/ByteBuffer.h:212–220`),
  which appends all bytes plus NUL without a length cap. wow_messages
  `msg_list_stabled_pets_server.wowm` declares CString; generated
  `world/shared/stabled_pet_vanilla_tbc_wrath.rs::read` calls shared
  `util/functions/base.rs::read_c_string_to_vec`, which has a generic 256-byte
  limit, then reads the non-native loyalty word. That generator cap is not a
  native limit. Searches of both pinned trees found no feature-specific
  stable-list test case; operational handler/writer and generated reader code
  are the available source comparison. None establishes a native rejection
  limit.

`GetString` does not establish a rejection limit at 80 content bytes. A
standard 80-byte CString body contains 80 name bytes followed by NUL; native
copies the 80 bytes, advances over NUL without validating it, then reads the
state octet. The codec therefore imposes no local name-length cap and accepts
this body. It models the field as a complete CString bounded by the supplied
body and required following fields; native behavior for names exceeding its
80-byte destination is not claimed as CString-equivalent. Independent synthetic
fixtures `S049-026F-SC-NAME-79-CONTENT-READ` (79 content bytes + NUL) and
`S049-026F-SC-NAME-80-CONTENT-READ` (80 content bytes + NUL) verify decoding,
separately constructed encoding, and all strict prefixes. The latter reaches
native's full-buffer path and is not an invalid-input fixture. Public regression
`stable_list_accepts_name_filling_native_buffer_before_state_byte` covers the
80-byte case. Fixtures are not captures; no native EOF policy is claimed. Full
trace and source comparison: [SPEC-049 dossier](../docs/evidence/spec-049-review.md#contract-corrections-and-fixture-evidence).

## ORACLE-049-STABLED-PET-NATIVE-ARRAY-CAPACITY: state-dependent record bound

Owner: [SPEC-049](implemented/SPEC-049-pets-and-stables.md). Pins: native
build-12340 PE SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
`.text` SHA-256 `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`,
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

- Native `CGStableInfo__InitializeGame` pushes null, callback `0x005A11A0`, and
  opcode `0x026F` at `0x005A1ED0..0x005A1EDC`, then calls registration helper
  `0x006B0B80`; this establishes runtime routing to
  `Packet_MSG_LIST_STABLED_PETS` (`0x005A11A0..0x005A132D`). Disassembly then loads the
  two u8 header counts into `m_numPets`/`m_numSlots`
  (`0x005A1210..0x005A1226`), initializes the per-record destination at
  `m_pets[1]` and loop index zero (`0x005A123E..0x005A125C`), then writes three
  u32 values, a bounded CString and state (`0x005A1260..0x005A1295`). State bit
  `0x02` is tested at `0x005A1298..0x005A129C`. If clear, native copies the row
  to `m_pets[0]`, decrements `m_numPets` and loop index (`0x005A12D8..0x005A12DE`);
  common logic increments the index and record pointers (`0x005A12FA..0x005A130C`),
  canceling the index decrement and reusing the same temporary row slot. If bit
  `0x02` is set, the index advances normally. `StableInfo.h::CGStableInfo::m_pets`
  is six `StablePetInfo` records; native pointers advance by `0x60` from
  `0x00C0F4E0` (`m_pets[1]`) and the next global `m_stableMaster` begins at
  `0x00C0F6C0`.
- Every row is written before state is examined. Five preceding state-bit-set
  rows fill `m_pets[1..=5]`; any subsequent row, even with the bit clear, first
  writes `m_pets[6]` beyond the array. Six ordinary stabled rows therefore
  corrupt adjacent storage. The exact memory-safe condition is at most five rows
  with bit `0x02` set and no later row after the fifth. This is not a total
  record cap: state-clear rows leave the native index unchanged, so the full u8
  count can be processed without this array overrun when all rows have the bit
  clear. All other state bits remain uninterpreted and preserved.
- Pinned wowm `msg_list_stabled_pets_server.wowm` declares a u8 count with a
  `StabledPet` array. Its generated shared reader reserves that count and loops
  every row without the native state-dependent capacity check; its row codec
  also includes the separately documented non-native loyalty u32. The Wireshark
  generated parser likewise trusts count and loyalty layout. These source
  implementations do not override native indexing behavior.
- AzerothCore `WorldSession::SendStablePet`, `NPCHandler.cpp:355–415`, writes
  current-pet state 1 before state-2 stabled rows and patches the count. Its
  `MAX_PET_STABLES = 4` is server/gameplay configuration, not a native decoder
  validity cap; the codec does not copy it.

After `j` rows, native loop index equals the number of state-bit-set rows and
`m_numPets` equals the original count minus state-clear rows. Therefore its loop
condition `i < m_numPets` is equivalent to `j < original_count`: native processes
every count-delimited row, including any row after a fifth state-bit-set row.
The codec rejects the first row that would address beyond the six-entry native
array during `decode_body` and `try_new`; accepted messages preserve this
invariant for later encoding. Independent synthetic fixtures
`S049-026F-SC-STABLE-LIST-SERVER-STABLED-MAX-READ` (five state-2 rows),
`S049-026F-SC-STABLE-LIST-SERVER-STABLED-OVERFLOW-BOUNDARY` (six state-2 rows),
`S049-026F-SC-STABLE-LIST-SERVER-STABLED-MAX-THEN-ACTIVE-OVERFLOW-BOUNDARY`
(state-clear row after fifth),
`S049-026F-SC-STABLE-LIST-SERVER-ACTIVE-REUSE-READ` (four state-2 then two
state-clear rows), and
`S049-026F-SC-STABLE-LIST-SERVER-COUNT-U8-MAX-ACTIVE-REUSE-READ` (255 raw
`0xFD` rows) pin the boundary
and conditional loop behavior. The last case is a structural/safety boundary,
not a claim of normal server emission. Named public regressions are
`stable_list_rejects_native_array_overflow_conditionally` and
`stable_list_active_rows_reuse_native_storage_without_advancing_stable_index`.
No capture or native EOF policy is claimed; full source comparison and
instruction review are in the [SPEC-049 dossier](../docs/evidence/spec-049-review.md).

## ORACLE-040-QUEST-FAILED-RAW-REASON: generated enum narrows raw u32

Owner: [SPEC-040](implemented/SPEC-040-quests.md). Pins: AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, and native build 12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

- Native `NetClient::ProcessMessage` (`0x00631FE0`) reads the u16 message ID
  and passes that same value to the callback. `OnQuestGiverEvent`
  (`0x006D7F10..0x006D7FED`) subtracts `0x0183` and indexes byte table
  `0x006D8018..0x006D802A`. For registered opcode `0x0191`, native table
  selects `0x006CDA70`, which reads two u32 words and returns handled. For
  registered `0x018B`, `0x018D`, `0x018F`, and `0x0192`, native table selects
  default return `0x006D7FE9` without datastore reads. These unhandled returns
  do not establish empty bodies or packet boundaries.
- Other table slots select request-items reader `0x006D08F0` at `0x018A`, offer-
  reward reader `0x006D0AB0` at `0x018C`, one-u32 invalid leaf `0x006CD7C0` at
  `0x018E`, and six-u32 complete leaf `0x006D1110` at `0x0190`. Those values
  are not registered to this callback. Pinned wowdecomp's body code at these
  addresses has the corresponding reads, but its reconstructed `Packet_Group_12`
  switch associates several leaves with neighboring opcode values. This is an
  opcode-to-leaf discrepancy; native instructions control registration and
  routing, while matching reads at the same function address are corroborated.
- wowdecomp and matching AzerothCore 3.3.5 writers agree on body layouts for
  `0x018B` (request-items), `0x018D` (offer-reward), `0x018F` (one-u32 invalid),
  and `0x0192` (quest ID plus reason). Native registered routes do not select
  those readers and instead return without datastore reads; the native table
  selects corresponding readers from adjacent slots. User approved a bounded
  SPEC-071 exception accepting these four source-consensus layouts while
  retaining the native opcode/body discrepancy. This does not establish native
  binding or absence. Native `0x0191` does select a two-u32 reader, conflicting
  with ACore/wowm's six-u32 reward body. Keep the native-selected `0x0191` codec.
- Pinned wowm generated readers convert `QuestFailedReason` through `TryFrom`
  and reject unnamed values in their source-shaped candidate. That narrowing
  remains a source-quality issue; it cannot establish native opcode binding or
  override native routing.

The corrected `0x0191` runtime codec follows the native registered two-u32
route: quest ID plus raw failure-reason word, as identified by wowdecomp's body
at the same address. ACore/wowm six-u32 reward shape is retained only as a
source-disagreement witness and rejected by the exact-body decoder. Under the
bounded SPEC-071 exception, `0x018F` one-u32 and `0x0192` two-u32 source-consensus
layouts are accepted, without claiming native opcode association. The same
exception covers `0x018B` and `0x018D`. Fixtures
`S040-018F-SC-QUEST-INVALID-ZERO/RAW/MAX`,
`S040-0192-SC-QUEST-FAILED-ZERO/MAX/RAW-REASON`,
`S040-0191-SC-QUEST-COMPLETE-NATIVE-ZERO/RAW-WORDS/MAX`, and
`S040-0191-SC-QUEST-COMPLETE-ACORE-SIX-U32-SOURCE-WITNESS` exercise accepted
source-consensus bodies and the explicit `0x0191` mismatch. Static evidence
establishes no captures or native EOF/trailing-byte policy.

## ORACLE-038: Auction notification width and command-result tails

Owner: [SPEC-038](implemented/SPEC-038-auctions.md). Pins: native build-12340
image SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

- Native `CGAuctionHouse__OnBidderNotification` (`0x005A0480`) reads two u32s,
one full u64 GUID, then four u32s: exactly 32 bytes. Matching ACore
`WorldSession::SendAuctionBidderNotification` writes four u32s after GUID.
Pinned wowm 3.3.5 `smsg_auction_bidder_notification.wowm` instead declares
five u32s after GUID, implying 36 bytes. Native read sequence controls; the
library preserves all four words and does not impose source enum policy.
- Native `CGAuctionHouse__OnAuctionCommandResult` (`0x0059FFB0`) reads the fixed
three-u32 prefix. Result 0/action 2 adds u32; result 1 adds u32; result 5 reads
full GUID plus two u32s. Initialized jump table at `0x005A0444` maps selector 5
to parser `0x005A023B` (8-byte helper plus two 4-byte helpers) and selector 6
to no-read fallback `0x005A0428`; selectors above 13 also use no-tail fallback.
Pinned wowm 3.3.5 models only result-1 inventory tail and omits native result-0
and result-5 branches. ACore `SendAuctionCommandResult` writes only fixed words
plus a successful-action u32, and has no result-5 GUID/word writer; it is not
proof that native branch is absent. Native control flow controls local layout.
- Native `CGAuctionHouse__OnOwnerPendingSalesList` (`0x0059E880`) passes
  `0x100` destination capacity for each of two strings and uses two 256-byte
  buffers. `CDataStore::GetString` (`0x0047B480`) bounds the read by that
  capacity, so complete strings fit at most 255 content bytes plus NUL.
  wowdecomp reconstructs `char subject[256]` and `char body[256]`; wowm's
  `CString` declaration has no destination-size annotation. AzerothCore's
  pending-sales response is count-zero and commented record writer cannot
  corroborate this bound. The codec enforces native receiver capacity.
- Native `MSG_AUCTION_HELLO` reads GUID/u32/u8; search sender, owner/bidder/pending
request senders, list result readers, owner/removed notifications, and pending
sales reader are reviewed in [`native-cases.md`](../tests/fixtures/spec_038/native-cases.md).
Opcode-scoped fixtures `S038-025B-SC-SUCCESS-BID-READ`,
`S038-025B-SC-SUCCESS-OTHER-ACTION-READ`,
`S038-025B-SC-INVENTORY-ERROR-READ`, `S038-025B-SC-HIGHER-BID-READ`,
`S038-025B-SC-SELECTOR-6-NO-TAIL-READ`,
`S038-025B-SC-UNKNOWN-RESULT-READ`,
`S038-025E-SC-BIDDER-NOTIFICATION-READ`, and
`S038-0490-SC-MAX-STRINGS-READ` retain independent exact body expectations in the
[SPEC-038 dossier](../tests/fixtures/spec_038/README.md).
Native callbacks establish reads, not packet framing, captures, or EOF/trailing
policy. Public complete-body codecs reject trailing bytes by repository contract.

## ORACLE-039: Mail field order, selector tails, and record widths

Owner: [SPEC-039](implemented/SPEC-039-mail.md). Pins: native build-12340 image
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

- Native `Script_SendMail` (`0x00570910`) writes each attachment as slot u8
  then full item GUID, and suffix as money u32, COD u32, u64, u8. Pinned
  wow_messages declares/writes item GUID before slot and two u32 suffix words.
  AzerothCore `HandleSendMail` corroborates native slot/GUID order and u64/u8
  suffix. Regression fixtures `S039-0238-CS-SEND-ZERO/ONE` pin independent
  exact bytes and both attachment-count branches.
- Native `CGMailInfo__OnMailCommandResult` (`0x005717B0`) reads equipment error
  whenever result is 1; otherwise action 2 has item words only for result 0 or
  21. wow_messages gives item words to every non-equipment action-2 result;
  AzerothCore `Player::SendMailResult` writes them for all action-2 results
  except equipment error. Native branch wins. The `S039-0239-SC-*` fixtures
  cover item success/expired, equipment error under two actions, no-tail errors,
  success, and unknown raw selectors.
- Native `CGMailInfo__OnMailListResult` (`0x00571C50`) treats sender type 0 as
  GUID, types 1–5 as u32 identity, and values above 5 as no identity. wowm's
  enum omits type 1 and unknowns and models type 5 as `Item`; AzerothCore's
  calendar type 1 sender is u32. Native branch is preserved as raw selector.
- Each native mail-list attachment is 118 bytes: seven
  `(enchant ID,duration,charges)` u32 triples, u32 item count, then remaining
  fixed words and final byte. wowm/generated reverse enchantment order and use
  u8 item count (generated size 115); AzerothCore writer matches native. The
  native parser reads but ignores per-record u16 size; wow_messages computes
  size minus two while AzerothCore's formula overcounts by four. No declared
  size is treated as boundary. `S039-023B-SC-*` fixtures retain BEEF size,
  type 1/5/6 branches, raw fields, and two attachments.
- Native return-to-sender writer appends original sender GUID omitted from
  wowm; AzerothCore reads/skips it. Native delete paths send varying raw final
  u32 values, while AzerothCore skips it despite the wowm field name
  `mail_template_id`. The codec preserves these raw words.
- Native `MSG_QUERY_NEXT_MAIL_TIME` reads raw u32 sender/type/stationery words
  inside 24-byte records and f32 time words; enum-shaped wow_messages helpers
  narrow values. AzerothCore's no-unread sentinel is `-DAY` (`0xC7A8C000`),
  and its writer emits at most two records; native stores at most three. Tests
  preserve the sentinel and unknown type without imposing the application cap.

The complete per-opcode trace and source comparison are in the
[SPEC-039 native dossier](../tests/fixtures/spec_039/native-cases.md); independent
literal IDs and lengths are in its [fixture index](../tests/fixtures/spec_039/README.md).
Static handlers establish reads/writes, not captures, EOF policy or packet
framing. Local codecs reject trailing bytes by complete-body contract; unread
native suffix tolerance is not claimed.

## ORACLE-042-GROUP-INVITE-DUNGEON-COUNT

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md). Original-client registration
at `0x006E8549` maps `SMSG_GROUP_INVITE` to `0x006DF1A0`. The native handler reads
raw status `u8`, one CString into a 48-byte local buffer, a `u32` dungeon-type
word, a `u8` count, exactly `count` `u32` dungeon IDs, then a trailing `u32`.
The positive-count loop is explicit in build-12340 disassembly
`0x006DF230..0x006DF246`; native local-buffer width is not a wire cap.

Pinned wow_messages `smsg_group_invite.wowm:14–27` models an enum status and
optional `{ u32, u8, u32 }` tail; generated
`wow_world_messages/src/world/wrath/smsg_group_invite.rs` reads no count-sized
list. AzerothCore `GroupHandler.cpp:169–177,229–237` writes status, CString,
`u32`, zero count, and trailing `u32`. Its current zero-count output agrees
with native fixed fields but does not cover the positive-count branch. Thus
wow_messages' tail matches only count zero; it omits native `count × u32`
records and incorrectly makes the fields optional. Preserve raw status and all
list entries, derive count from list length, and accept all status octets
because native branches on zero/nonzero rather than validating enum membership.

Independent synthetic fixtures `S042-006F-SC-ZERO-DUNGEONS` and
`S042-006F-SC-MULTIPLE-DUNGEONS` cover count zero and two, raw status/name bytes,
exact lengths and little-endian words. Public regressions live in
`tests/spec_042.rs`. Native static instructions do not establish EOF policy,
server captures, or application eligibility.

## ORACLE-042-GROUP-UNINVITE-GUID-NAME-LIMIT

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md). Native
`CGPlayer_C::Uninvite` at `.text 0x006D43C0..0x006D443E` writes opcode `0x0076`,
a full GUID via `CDataStore::PutGuid`, then invokes `CDataStore::PutString`
with the target name. Native helper `.text 0x0047B300..0x0047B334` computes
`strlen + 1` and copies that many bytes; no fixed wire cap is evidenced.
Pinned wowdecomp `Player_C.cpp::CGPlayer_C::Uninvite` agrees. AzerothCore
`HandleGroupUninviteGuidOpcode` reads full `ObjectGuid` then a NUL-terminated
string. The pinned wow_messages Wrath codec applies a `9..=264` body-size check,
which limits string data to 255 bytes; native helper has no such wire limit.
Keep raw CString bytes and do not copy this generated cap. Client-side name
eligibility is application policy, not a codec length rule. Independent fixture
`S042-0076-CS-FULL-GUID-NAME` and public tests live in
`tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`.

## ORACLE-042-SAVED-INSTANCE-EXTEND-DIFFICULTY-WIDTH

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md). Native
`Script_SetSavedInstanceExtend` at `.text 0x0050DC10..0x0050DDBF` writes map
u32, difficulty u32, and toggle u8. The two word fields call native
`CDataStore::Put` `.text 0x0047B0A0`; toggle calls one-byte writer
`0x0047AFE0`. AzerothCore `CalendarHandler.cpp::HandleSetSavedInstanceExtend`
reads `uint32 mapId, uint32 difficulty, uint8 toggleExtendOn`. Pinned
wow_messages `cmsg_set_saved_instance_extend.wowm` and generated Wrath codec
instead use `RaidDifficulty<u8>`, declaring six-byte body. Use native/evidenced
nine-byte layout, preserve raw difficulty u32, and do not copy generated enum
narrowing. Independent body fixtures are indexed in
`tests/fixtures/spec_042/README.md`.

## ORACLE-042-RAID-TARGET-UPDATE-LAYOUT

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x0321`. Native client
receiver `Packet_MSG_RAID_TARGET_UPDATE` at `.text 0x005743B0..0x005744E3`
reads raw marker u8; nonzero clears local list, zero reads setter full GUID,
then loops to input end reading repeated `(index u8, full GUID)` entries. Native
`Script_SetRaidTarget` writes client body `(index u8, full GUID)`; native roster
request sender writes `0xFF` only. Pinned wow_messages `raid_target.wowm` defines
enums and fixed eight-entry FULL / one-entry PARTIAL variants. AzerothCore
`Group::SendTargetIconList` writes marker 1 then only nonempty target entries
(variable zero-to-eight); `Group::SetTargetIcon` writes zero, setter GUID and
one entry. Native receiver supports repeated entries through remainder and
branches on any nonzero marker; do not impose generated enum restrictions or a
fixed count. Preserve raw indices/marker and require complete nine-byte entries.
Independent fixtures and tests cover request, set, full/partial, zero/multiple/
eight entries, unknown values, truncation and suffix behavior in
`tests/fixtures/spec_042/README.md`.

## ORACLE-042-GROUP-NOTIFICATION-EMPTY-SOURCE-CANDIDATES

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcodes `0x0077`
`SMSG_GROUP_UNINVITE` and `0x007C` `SMSG_GROUP_DESTROYED`. Native registrations
`0x006E8576` and `0x006E8592` route to `OnGroupUninvite`
(`0x006CBE10..0x006CBE38`) and `OnGroupDestroy` (`0x006CBE40..0x006CBE74`);
these handlers read no payload fields. Native evidence establishes receive
directions only, not body layouts or packet boundaries. Pinned wow_messages
`world/social/smsg_group_uninvite.wowm` and `smsg_group_destroyed.wowm`, plus
their generated shared codecs, declare and encode zero-byte bodies. AzerothCore
`Group.cpp:673–675,862–866` constructs the corresponding `WorldPacket`s without
writes; `WorldPacket`/`ByteBuffer` helpers initialize zero written length. These
are source candidates, not build-12340 body proof. No matching packet-specific
wow_messages or AzerothCore test fixtures exist. Keep both catalog-only /
nonblocking: no codec, fixture, body, or EOF claim. Reopen only with concrete
native body-layout evidence.

## ORACLE-042-RAID-READY-CHECK-FINISHED-SERVER-DIRECTION

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x03C6`.
Wow_messages `msg_raid_ready_check_finished.wowm` declares only a C→S 3.3.5
message and explicitly says no SMSG version. Native
`CGRaidInfo::InitializeGame` registers opcode `0x03C6` to
`Packet_MSG_RAID_READY_CHECK_FINISHED` at `.text 0x005756FF`; handler
`.text 0x00572560..0x00572598` performs no body reads. wowdecomp reconstructs the
handler clearing ready-check state and signaling completion. Native
`CGRaidInfo::CheckReadyCheckTime` writes opcode `0x03C6` at `0x00573612`,
finalizes and sends with no payload, proving the C→S empty body. AzerothCore
`HandleRaidReadyCheckFinishedOpcode` at pinned revision
`015976f5298ad374c4e6f8a8d22665946cb4ec32` constructs
`WorldPacket(MSG_RAID_READY_CHECK_FINISHED)` without writes and broadcasts to
sessions; `WorldPacket`/`ByteBuffer` helpers establish AzerothCore's zero-byte
output. These active handler/sender paths establish a valid empty S→C body under
the shared empty-body rule, not a per-message evidence exception. Native EOF or
trailing-byte behavior, captures, and full compatibility remain unproven.
wow_messages has no S→C declaration/codec. Independent fixture
`S042-03C6-SC-EMPTY` and public read/write/suffix tests are indexed in
`tests/fixtures/spec_042/README.md`; native C→S fixture remains separate.

## ORACLE-042-RAID-READY-CHECK-OPTIONAL-BLOCK

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x0322`. Pinned
wow_messages `wow_message_parser/wowm/world/raid/msg_raid_ready_check.wowm:9–14`
declares S→C `optional state_check { Guid guid; u8 state; }`, yielding candidate
sizes zero or nine bytes. Native `Packet_MSG_RAID_READY_CHECK`
(`.text 0x00574D50..0x00574F06`) unconditionally reads a full GUID at
`0x00574D5D`; matching AzerothCore start-check writer emits exactly that
8-byte GUID. Implement the 8-byte GUID body only: the source's zero-byte branch
conflicts with native required-GUID read, while no native state read or matching
server writer establishes the 9-byte branch. The 9-byte fixture remains a
rejected source candidate; codec rejects it as trailing data. Native handler
does not establish suffix/EOF behavior. Fixture and decoder regression are
indexed in `tests/fixtures/spec_042/README.md`.

## ORACLE-042-INSTANCE-RESET-FAILED-RAW-WORDS

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x031F`. Native
`CGChat::OnInstanceResetFailed` reads raw reason u32 then raw map ID u32;
AzerothCore `InstanceResetFailed::Write` writes both words. Pinned wow_messages
models reason and map as enums, and its generated reader narrows/rejects values
outside those catalogs. Preserve raw wire words; native application reason
range checks/map lookup do not establish codec rejection. Independent
all-zero and all-maximum fixtures are indexed in
`tests/fixtures/spec_042/README.md`.

## ORACLE-042-INSTANCE-RESET-RAW-MAP-ID

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x031E`. Native
`CGChat::OnInstanceReset` reads one raw u32 map identifier; AzerothCore
`InstanceReset::Write` emits `MapId` as u32. Pinned wow_messages declares
`Map` enum and generated reader converts through `TryFrom`, restricting values
to its catalog. Preserve raw u32 on wire; map existence is application
interpretation. Independent zero and `u32::MAX` fixtures are in
`tests/fixtures/spec_042/README.md`.

## ORACLE-042-INSTANCE-DIFFICULTY-RAW-WORDS

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x033B`. Native
client receiver reads difficulty and dynamic-difficulty as raw u32 words;
AzerothCore `Player.cpp:11778–11784` writes both as u32, with the second
boolean-derived. Pinned wow_messages declares the second word `Bool32`; its
generated `read_bool_u32` panics outside 0/1. Preserve both words as raw u32
and avoid importing bool conversion/panic for untrusted input. Independent
AC-shaped and max-boundary fixtures are indexed in
`tests/fixtures/spec_042/README.md`.

## ORACLE-042-INSTANCE-OWNERSHIP-RAW-U32

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x032B`. Native
`CGChat::OnUpdateInstanceOwnership` reads one u32 and passes raw value onward;
AzerothCore `PlayerStorage.cpp:6722–6724` emits a bool-derived u32. Pinned
wow_messages declares `Bool32`; generated `read_bool_u32` panics for values
other than 0 and 1. Preserve the full raw u32 at the protocol boundary; do not
import bool conversion or its panic for untrusted input. Independent false,
true, arbitrary-value, and `u32::MAX` fixtures are indexed in
`tests/fixtures/spec_042/README.md`.

## ORACLE-042-SET-RAID-DIFFICULTY-RAW-WORDS

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x04EB`. Native
`Script_SetRaidDifficulty` writes one raw client u32 difficulty; native
`CGGameUI::MessageHandler` case `0x04EB` reads three server u32 words in order:
difficulty, unknown, in-group. AzerothCore `SetRaidDifficultyClient::Read` reads
one u32 and `SetRaidDifficulty::Write` writes three u32s. Pinned wow_messages
uses `RaidDifficulty` enum and `Bool32`; preserve all raw u32 values and do not
make enum membership or boolean canonicalization wire validity rules. AC's
range check is application handling. Independent client/server literals and
public tests are in `tests/fixtures/spec_042/README.md` and
`tests/spec_042.rs`.

## ORACLE-042-PARTY-COMMAND-RESULT-FOURTH-WORD

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x007F`. The native
client registers `OnGroupCommandResult` at `0x006E85A0` and its handler at
`0x006CBEC0..0x006CC285`. Instructions at `0x006CBED3`, `0x006CBEE0`,
`0x006CBEEB`, and `0x006CBEF6` read operation `u32`, NUL-terminated member,
result `u32`, and a final `u32` value. Pinned wowdecomp
`Player_C.cpp::Packet_SMSG_PARTY_COMMAND_RESULT` reconstructs all four reads.
AzerothCore `WorldSession::SendPartyResult` writes the same fields and sizes
its packet for the final word. Pinned wow_messages
`smsg_party_command_result.wowm:49–57` and generated Wrath codec omit that word;
its enum and UTF-8 restrictions are not adopted. Preserve operation/result/value
as raw words and member as raw CString bytes. Independent fixture
`S042-007F-SC-FOUR-WORDS` and public regression are in
`tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`.

## ORACLE-042-RAID-GROUP-ONLY-REASON-CATALOG

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md). Native `Packet_Group_9`
starting `.text 0x006E2E90` dispatches `SMSG_RAID_GROUP_ONLY` to `.text
0x006E3BBA`, where it performs two consecutive
`CDataStore::Get(u32)` calls at `0x006E3BC0` and `0x006E3BCE`; branch then
handles reason values 1, 2, 3, and 4. AzerothCore
`PlayerUpdates.cpp:1409–1412,1432–1435` writes two u32s, including reason 0 and
1. Pinned wow_messages `smsg_raid_group_only.wowm` exposes enum values only 1
and 2, narrowing/rejecting native-supported 0, 3 and 4. Preserve both fields as
raw u32. Independent fixtures include native-exercised 0/1 cases and synthetic
reason 4 regression in `tests/fixtures/spec_042/README.md`.

## ORACLE-042-ENCOUNTER-FRAME-NATIVE-DISPATCH

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x0214`. Original-client
handler `0x005EDDD0` reads selector u32 and dispatches through jump table
`0x005EDEB0`: selector 0 reads packed GUID + u8; 1 reads one u8; 2 reads two
u8s; 3/4/6 read one u8; 5 reads two u8s; 7 reads no fields. Values above 7
return without field reads, which does not establish their body contract.
The native packed-GUID helper `0x0076DC20` reads a bitmask then selected
little-endian octets.

Pinned wow_messages, wowdecomp and AzerothCore all define selectors 0/1/2 as
packed GUID + u8. Original-client instructions contradict selectors 1 and 2;
native behavior controls. The protocol codec uses native widths and retains
selector-2 bytes as raw values. Independent branch fixtures and review limits
are in `tests/fixtures/spec_042/README.md` and
`docs/evidence/spec-042-review.md`.

## ORACLE-042-GROUP-LIST-LFG-PAIR

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcode `0x007D`. Native
`Packet_SMSG_GROUP_LIST` at `.text 0x006D8870` reads four leading octets, gates
`lfgFlags:u8` and `lfgSlot:u32` on `groupType & 0x08`, then reads group GUID,
sequence, counted members, leader GUID, and member-count-dependent loot tail.
Pinned wowdecomp reconstructs this conditional pair. Pinned wow_messages
`smsg_group_list.wowm:88–111` omits it for 3.3.5; AzerothCore `Group.cpp:1888–1900`
writes it when `isLFGGroup()`. Preserve the native LFG branch; do not use the
reference declaration as complete layout. Independent zero-roster, one-member,
and two-member literals are documented in `tests/fixtures/spec_042/README.md`.

## ORACLE-042-PARTY-STATS-NATIVE-WIDTHS-AND-FULL-PREFIX

Owner: [SPEC-042](implemented/SPEC-042-groups-and-raids.md), opcodes `0x007E` and `0x02F2`.
Native `HandlePartyMemberStats` at `.text 0x006CF9B0..0x006CFE61` tests mask bits
independently; status and zone are u16, aura masks are u64 with one `(u32,u8)`
entry per set bit, and `0x02F2` consumes a leading raw u8 before packed GUID and
mask. Pinned wowdecomp agrees. Pinned wow_messages generated codecs use a u8
status and omit the full-response leading byte; its `Area` representation also
does not preserve native u16 zone width. AzerothCore
`GroupHandler.cpp::BuildPartyMemberStatsChangedPacket` and full-response writer
emit native status/zone widths and the leading byte. Native instructions control;
keep raw mask bits and status/zone words. Independent per-mask, all-fields, and
full-prefix literals plus source limitations are documented in
`tests/fixtures/spec_042/README.md` and `docs/evidence/spec-042-review.md`.

## ORACLE-045: Channel/voice source candidates contradicted by native build 12340

Owner: [SPEC-045](implemented/SPEC-045-channels-and-voice-control.md).
Native image SHA-256 is `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
source pins and reviewed native paths are in the
[native/source dossier](../docs/evidence/spec-045-review.md). Treat the
following as build-12340 corrections, not universal statements about custom
servers or other client builds:

- `SMSG_CHANNEL_LIST` starts with a display u8 omitted by
  `chat/smsg_channel_list.wowm`; AzerothCore `Channel::List` writes it as 1.
  Native `OnChannelList` routes zero to regular handling and nonzero to display
  handling. Both the zero and nonzero branches compare count as signed i32 in
  their record loops (`OnChannelList` `0x00505E5D`/`0x00505F28`; display handler
  `0x00503A8F`/`0x00503C0A`). High-bit counts skip records in both modes;
  preserve raw u32 count and branch behavior. This corrects the earlier dossier
  and implementation claim that display-list counts looped unsigned.
- Native `SMSG_CHANNEL_NOTIFY` has active selector `0x24` absent from the pinned
  wowm/AzerothCore 0–35 tables. Native selector `0x02` reads its extra CString
  only when bytes remain after fixed fields; do not adopt the wowm optional-u32
  candidate. See all selector fixtures in the SPEC-045 fixture dossier.
- Native `CMSG_CHANNEL_VOICE_ON` and `CMSG_CHANNEL_VOICE_OFF` send channel
  CStrings. The pinned Wrath wowm voice-on body is empty; AzerothCore's voice-on
  handler ignores input and voice-off is null. Native senders control.
- Native `CMSG_CLEAR_CHANNEL_WATCH` sends no body bytes, contradicting the
  wowm CString declaration and AzerothCore's CString read. This empty body is
  codec-supported, distinct from the four active empty-body server notifications.
- Pinned wowm/AzerothCore provide a CString candidate for
  `CMSG_GET_CHANNEL_MEMBER_COUNT`, but native member-count UI sends
  `CMSG_CHANNEL_DISPLAY_LIST` (`0x03D2`) instead. Keep `0x03D4` reviewed
  catalog-only/nonblocking; the reverse server response does not prove a request.
- Native `CMSG_DEL_VOICE_IGNORE` writes a full GUID, unlike the add request's
  CString. Native source spellings include
  `VOICE_`, while public catalog names remain unchanged.

Other voice/COMSAT response layouts absent from wowm/AzerothCore are admitted
only where active message-specific native handlers read the documented fields
or perform a named action without reads. Missing source code is not empty-body
proof. Five rows remain reviewed catalog-only/nonblocking, with exact literal
hits and scope limits in the dossier; no speculative body is added. Independent
regression fixtures include `channel-list-high-bit-count.hex`,
`channel-display-list-high-bit-count.hex`, `notify-24-native-case.hex`, `channel-notify-you-joined-no-extra.hex`,
`channel-notify-you-joined-extra.hex`, `voice-session-roster-maximum.hex`,
`empty.hex`, and `guid-a.hex`. These are synthetic exact-byte expectations, not captures.

## ORACLE-048: Petition record fields, bounds, and turn-in tails

Owner: [SPEC-048](implemented/SPEC-048-petitions-and-tabards.md). Native review and regression IDs are in the [SPEC-048 dossier](../tests/fixtures/spec_048/native-review.md) and [fixture index](../tests/fixtures/spec_048/README.md). Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`; wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

- Native `CGPetition::Pack`/`Unpack` serialize ten independent NUL-terminated choice strings, each read through a 64-byte destination. Pinned wowm and generated Wrath Rust model ten opaque bytes. AzerothCore currently writes ten zero bytes, which happen to be ten empty C strings; this does not establish fixed ten-byte native layout. Preserve ten separate raw C strings, with 64-byte NUL-inclusive capacity.
- Native petition title/body buffers are 256/4096 bytes including NUL. The record can reach 5,054 bytes, and `CMSG_PETITION_BUY` can reach 5,062 bytes including vendor GUID. Pinned generated buy/query readers impose smaller body maxima (3,142/584), and convert strings to UTF-8. Those generated bounds/conversions do not match the native storage/read paths; use `PetitionTitle`, `PetitionBodyText`, and `PetitionChoiceText` bounded public field types, retain encoder/length checks, and preserve raw bytes instead.
- Generated `SMSG_PETITION_QUERY_RESPONSE` narrows the final native `u32` charter type through `u8` and a closed enum. Native `CGPetition::Unpack` reads the full word into `m_staticType`. Keep all bits. Petition sign/turn-in result words are likewise raw `u32` values; do not reject unknown results based on the common enum catalog.
- Generated `CMSG_TURN_IN_PETITION` contains only GUID. Native build-12340 sends both an 8-byte GUID-only form and a 28-byte GUID-plus-five-`u32` form, including all-ones sentinel words. Accept exactly these lengths and preserve every tail word.
- wowm calls the leading `CMSG_PETITION_QUERY` word `guild_id`; native cache code writes a petition record/cache key followed by callback GUID. Preserve the word raw and do not infer guild authorization or other application semantics.
- Native `MSG_PETITION_RENAME` receiver calls `CDataStore::GetString` with a 96-byte local buffer. If content exceeds 95 bytes, native helper consumes to body end and clears the destination, so handler returns without action; it does not report malformed wire input. Preserve variable-length raw CStrings in the codec rather than treating this action buffer as a wire cap. Named public boundary regressions cover 95/96-byte content.

- `SMSG_PETITION_SHOWLIST` has a native receiver storage bound that neither the `u8` width nor pinned generated reader enforces. `CGPlayer_C::OnPetitionShowList` (`0x006D69F0`, instructions `0x006D6A26..0x006D6A83`) loops over the received count and writes 24-byte records into a zeroed ten-record static array. `CGPetitionVendorInfo::ShowPetitionList` only clamps count to ten later (`0x005A22EB..0x005A22F5`), after those writes. Therefore this codec accepts at most ten records, with maximum body length 249 bytes; reject count 11 before feasibility checks, allocation, or reads. The generated wow_messages codec allows up to 255 and AzerothCore emits only one/three records, so neither lower-priority fact overrides native safety evidence. Independent regressions are `S048-01BC-SC-SHOWLIST-MAX-10` and `S048-01BC-SC-SHOWLIST-COUNT-11`.

Independent regressions include minimum empty records (`S048-01BD-CS-BUY-EMPTY-STRINGS`, `S048-01C7-SC-QUERY-MINIMUM`), distinct nonempty choice C strings, maximum 255-signature bytes (`S048-01BF-SC-SIGNATURES-MAX-255`), max/max-plus-one title/body/choice capacities, unknown charter/result words, both turn-in body forms, and showlist count boundary 10/11. Synthetic bytes are not captures. Native code does not establish generic EOF or transport framing behavior.

## ORACLE-046: Guild event-log selector branches

Owner: [SPEC-046](implemented/SPEC-046-guilds.md), S→C opcode `0x03FF`.
Native image SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

- wow_messages `msg_guild_event_log_query.wowm:9–24` and generated
  `world/shared/guild_log_event_tbc_wrath.rs::GuildLogEvent::{read,write_into_vec}`
  use selectors 0/1 for a rank octet and 3/4 for a second GUID. Its closed
  shared `GuildEvent` enum also rejects values above 19.
- Native registered handler `Packet_MSG_GUILD_EVENT_LOG_QUERY`
  (`0x005CA6A0–0x005CA86C`) reads count, then raw type and primary full GUID.
  Its comparisons at `0x005CA79F–0x005CA7A7` omit the second GUID only for 2/6;
  comparisons at `0x005CA7F5–0x005CA800` read rank only for 3/4, followed by
  age `u32` at `0x005CA81D–0x005CA823`. Other raw types retain the default
  second-GUID/no-rank shape. No enum validation rejects unknown raw selectors.
- wowdecomp `Ui/GuildInfo.cpp::Packet_MSG_GUILD_EVENT_LOG_QUERY` reconstructs
  those native branches. AzerothCore `GuildPackets.cpp::GuildEventLogQueryResults::Write`
  writes the second GUID except for JOIN_GUILD=2 / LEAVE_GUILD=6 and rank only
  for PROMOTE_PLAYER=3 / DEMOTE_PLAYER=4 (`Guild.h:208–216`); `Guild::SendEventLog`
  uses that writer. Native instructions control over the wow_messages candidate.
- Follow native raw selectors and branch predicates. Independent
  `S046-SC-03FF-EVENT-LOG-BRANCHES` includes types 2, 3, 4, 6, and unknown
  `0xFE`, and `tests/spec_046.rs` checks exact reads and separately constructed
  writes. Bytes are synthetic, not captures. Full source findings and trace
  limits are in [the SPEC-046 dossier](../docs/evidence/spec-046-review.md#four-source-comparison-and-adjudication).

## ORACLE-051: Inspect-honor widths and report-AFK admission

Owner: [SPEC-051](implemented/SPEC-051-battlegrounds-and-pvp.md). Pins:
client build 12340 SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

- Native `CGCharacterInfo::Packet_MSG_INSPECT_HONOR_STATS` at `0x005E7A50`
  reads GUID through 8-byte helper `0x0047B400`, then calls 1-byte
  `0x0047B340`, 2-byte `0x0047B380` twice, and 4-byte `0x0047B3C0` three
  times. Mapping globals via `PaperDollInfoFrame.h` gives rank `u8`, today's
  honorable kills `u16`, yesterday's honorable kills `u16`, then today's
  honor, yesterday's honor, lifetime honorable kills as `u32`. Correct body is
  25 bytes, not 32. wowdecomp `Ui/PaperDollInfoFrame.cpp` reconstructs this
  order; `PaperDollInfoFrame.h` confirms destination widths.
- Pinned `msg_inspect_honor_stats_server.wowm` and generated
  `world/shared/msg_inspect_honor_stats_server_vanilla_tbc_wrath.rs` define
  a 25-byte body but different word boundaries/meanings (`u8` then four
  `u32`s). AzerothCore `WorldSession::HandleInspectHonorStatsOpcode`,
  `Handlers/MiscHandler.cpp:1019–1044`, reads request GUID and writes a 25-byte
  response (`u8` then four `u32`s). Native total length corroborates; native
  destination widths and semantics override both lower-priority layouts.
- Independent fixture `msg-inspect-honor-server-native-mixed-width.hex` and
  public regression `inspect_honor_server_uses_native_mixed_width_reads_not_reference_words`
  establish exact 25-byte read/write and reject the former 32-byte candidate
  as trailing input. The displaced 32-byte bytes remain under
  `tests/fixtures/spec_051/unresolved/`; they are not accepted wire evidence.
- `CMSG_REPORT_PVP_AFK` is sent by native `CGPlayer_C::ReportPVPAFK`
  (`0x006D74B0`). Instructions `0x006D74BE–0x006D74FC` write opcode `0x03E4`,
  pass the complete target GUID to 8-byte helper `0x0047B100`, then send through
  `0x006B0B50`. wowdecomp `Object/ObjectClient/Player_C.cpp` and pinned
  `cmsg_report_pvp_afk.wowm` corroborate the full-GUID body;
  AzerothCore `WorldSession::HandleReportPvPAFK`,
  `BattleGroundHandler.cpp:928–943`, reads a complete `ObjectGuid`. The
  name-focused literal report misses the sender because native enum spelling is
  `CMSG_REPORT_PVP_PLAYER_AFK`; numeric all-literal report identifies the
  function and Send2 call. Admit the 8-byte C→S codec from native trace, not
  lower-priority consensus alone.

The disassembly and source review are static evidence, not client execution or
captures. SPEC-051 fixture index records derivation and limits.

## ORACLE-051-PVP-QUEST-BODY: two-word native consumer versus three-u32 body

Owner: [SPEC-051](implemented/SPEC-051-battlegrounds-and-pvp.md). Native build
12340 SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

- Native handler registration maps `0x046F` to `OnQuestUpdate` (`0x006D8030`).
  The common path reads quest ID with a four-byte helper; the `0x046F` branch
  reads one more `u32` at `0x006D82F7–0x006D8303`, then uses local quest data.
  Reviewed instructions do not read a third word or check packet end.
- Pinned wowm `smsg_questupdate_add_pvp_kill.wowm:1–7` and AzerothCore
  `QuestUpdateAddPvPKill::Write` (`QuestPackets.cpp:89–95`, declaration
  `QuestPackets.h:142`, caller `PlayerQuest.cpp:2559`) emit 12 bytes as three
  `u32`s. The third field is `players_slain` in wowm and `RequiredCount` in
  AzerothCore. Generated wow_messages models all three fields and enforces a
  12-byte body (`smsg_questupdate_add_pvp_kill.rs`).
- Implementation models the full emitted body:
  `quest_id:u32, kill_count:u32, required_count:u32`. Native reads only the
  first two fields and does not check packet end; this codec's strict 12-byte
  length follows source schemas/writer, not native suffix policy. The accepted
  12-byte literal is synthetic; a comparative source literal remains under
  `tests/fixtures/spec_051/unresolved/`. All four native numeric literal hits
  are adjudicated in the [SPEC-051 dossier](../docs/evidence/spec-051-review.md).
  No universal absence or no-traffic claim is made.

## ORACLE-052: Arena query type width and selector-dependent layouts

Owner: [SPEC-052](implemented/SPEC-052-arena-teams-and-commentator.md). Native
build 12340 SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

- `smsg_arena_team_query_response.wowm` declares arena type as `u8`, while
  native `ArenaTeamCache::Unpack` (`0x0098D220`) reads the field with the
  four-byte helper and AzerothCore writes a `uint32`. The admitted response
  codec retains full `u32`; `team-query-response` exercises high bits.
- Native arena event receiver `OnArenaTeamEvent` (`0x006CC980`) reads the
  optional GUID only for event selectors 3 and 4. AzerothCore's generic event
  writer appends a nonempty GUID; selector branch in native is controlling
  receive contract. Receiver's `char strings[3][256]` bounds the event count to
  three before parsing/allocation.
- Native `MSG_INSPECT_ARENA_TEAMS` response reads six `u32` words after slot,
  not the candidate eight-word response shape; native read order is team ID,
  rating, weekly games/wins, season games, personal rating.
- Native commentator player-info count is signed `i32`; nonpositive counts
  have no records. Map/player nested counts and each branch's widths follow
  native reads, not candidate abstractions.
- Numeric opcode `0x04C7` has source-name aliases: Binana/wowdecomp call it
  `SMSG_ARENA_OPPONENT_UPDATE`; AzerothCore calls it
  `SMSG_ARENA_UNIT_DESTROYED`. Native registration routes `0x04C7` to a
  handler that reads a full GUID before gating the destruction action by
  instance type, agreeing with AzerothCore's GUID sender. See [SPEC-052 native/source review](../docs/evidence/spec-052-review.md)
  and exact synthetic body fixture index at
  [tests/fixtures/spec_052/README.md](../tests/fixtures/spec_052/README.md).

## ORACLE-057: Raw client-presentation values and counted world-state bounds

Owner: [SPEC-057](implemented/SPEC-057-world-state-and-client-presentation.md). Pinned
wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and native build-12340
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
The [SPEC-057 dossier](../docs/evidence/spec-057-review.md) records native
instruction paths and fixture provenance.

- Generated `SMSG_INIT_WORLD_STATES` treats `Map` and `Area` as closed enums,
  reserves from the untrusted count before checking count/remaining-byte
  feasibility, bounds body size at 524302 instead of the native u16-count
  maximum 524294, and serializes `states.len()` with a narrowing `as u16`.
  Native reads map/zone/area as raw u32s and then a u16 count of eight-byte
  records. Local codecs preserve raw IDs, check feasibility before allocation,
  enforce the u16 constructor limit, and use checked length math.
- Generated `WeatherType` and `WeatherChangeType` reject unlisted numeric
  values. Native reads a raw u32 weather ID, f32 bits, and u8 abrupt value; it
  performs a weather-database lookup and tests only `abrupt == 0`. Unknown IDs
  and noncanonical abrupt octets remain valid wire values. Local `weather.hex`
  exercises an unlisted ID and abrupt `FE`.
- Generated `CinematicSequenceId` and `DungeonDifficulty` conversions reject
  values outside named catalogs. Native `SMSG_TRIGGER_CINEMATIC` reads a raw
  u32; native `MSG_SET_DUNGEON_DIFFICULTY` sends/reads a raw u32 selector, and
  AzerothCore's request field is u32. Local codecs preserve these values
  without application-catalog checks.
- Generated `MSG_SET_DUNGEON_DIFFICULTY` server codec maps `Bool32 is_in_group`
  to Rust `bool`; its `read_bool_u32` panics on values other than 0 or 1.
  Native reads the third word as u32 and AzerothCore stores/writes `uint32`.
  Local server fixture uses value 2 and codec retains all bits.

These are source defects/contract mismatches, not claims that any specific
unknown value was captured. Exact synthetic regressions are indexed in
[`tests/fixtures/spec_057/README.md`](../tests/fixtures/spec_057/README.md) and
exercised through public codecs in `tests/spec_057.rs`.
