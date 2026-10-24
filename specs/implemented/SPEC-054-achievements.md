# SPEC-054: Achievement messages

Status: implemented and archived.

**Delivery:** 8 native-evidenced message directions/codecs across 8 slots; one
reviewed catalog-only/nonblocking row (`0x04A2`); 13 valid independent body
fixtures, seven malformed fixtures, eleven focused public tests. Source decisions and
native hit review: [evidence dossier](../../docs/evidence/spec-054-review.md).
Independent bytes and exact case lengths: [fixture index](../../tests/fixtures/spec_054/README.md).

## Scope and disposition

| Opcode | Native message | Direction | Disposition |
| --- | --- | --- | --- |
| `0x0468` | `SMSG_ACHIEVEMENT_EARNED` | S→C | Implemented |
| `0x046A` | `SMSG_CRITERIA_UPDATE` | S→C | Implemented |
| `0x046B` | `CMSG_QUERY_INSPECT_ACHIEVEMENTS` | C→S | Implemented |
| `0x046C` | `SMSG_RESPOND_INSPECT_ACHIEVEMENTS` | S→C | Implemented |
| `0x047D` | `SMSG_ALL_ACHIEVEMENT_DATA` | S→C | Implemented |
| `0x0498` | `SMSG_SERVER_FIRST_ACHIEVEMENT` | S→C | Implemented |
| `0x049E` | `SMSG_CRITERIA_DELETED` | S→C | Implemented |
| `0x049F` | `SMSG_ACHIEVEMENT_DELETED` | S→C | Implemented |
| `0x04A2` | `CMSG_CHECK_LOGIN_CRITERIA` | C→S catalog claim | Reviewed catalog-only/nonblocking; no codec or empty-body claim |

Body codecs exclude opcode/frame bytes. Client-originated `OPCODE` is `u32`;
server-originated `OPCODE` is `u16`. The 9 owned slots remain in runtime
metadata; `0x04A2` remains codec-unimplemented.

## Wire contracts

All integers are little-endian. Packed GUID behavior delegates to shared
`types::Guid`; calendar words use lossless `PackedCalendarTime`. No DBC lookup,
eligibility rule, gameplay condition, or timestamp normalization is applied.

| Message | Body layout and preservation |
| --- | --- |
| `SMSG_ACHIEVEMENT_EARNED` | Packed player GUID; raw achievement-ID `u32`; raw packed-calendar `u32`; raw trailing `u32` (`silent` in native handler, zero/nonzero behavior). |
| `SMSG_CRITERIA_UPDATE` | Raw criterion-ID `u32`; packed counter GUID; packed player GUID; raw flags `u32`; raw packed-calendar `u32`; raw elapsed `u32`; raw second timer `u32`. |
| `CMSG_QUERY_INSPECT_ACHIEVEMENTS` | One packed player GUID. |
| `SMSG_RESPOND_INSPECT_ACHIEVEMENTS` | Packed inspected-player GUID, then completed stream, then in-progress stream. |
| `SMSG_ALL_ACHIEVEMENT_DATA` | Completed stream, then in-progress stream. |
| `SMSG_SERVER_FIRST_ACHIEVEMENT` | Raw NUL-terminated name, full 8-byte player GUID, raw achievement-ID `u32`, raw link-type `u32`. Link type zero/nonzero branch is preserved without narrowing. Native receiver uses 96-byte name destination, so decoder/constructor accept up to 95 name bytes plus NUL. |
| `SMSG_CRITERIA_DELETED` | One raw criterion-ID `u32`. |
| `SMSG_ACHIEVEMENT_DELETED` | One raw achievement-ID `u32`. |

Achievement arrays are not count-prefixed. Completed records are signed-wire
`i32 achievement_id, u32 packed_time`; progress records are signed-wire
`i32 criteria_id, packed counter GUID, packed player GUID, u32 flags, u32
time, u32 timer1, u32 timer2`. Each stream ends when its next signed ID is
negative. Native reads one completed terminator then a distinct in-progress
stream and terminator. Exact negative marker words are retained separately;
constructors emit `0xFFFFFFFF` by default. IDs zero through `0x7FFFFFFF` are
record values; values with the high bit set are terminators in these streams.
Other message IDs remain raw `u32` because their handlers do not use this
sentinel rule.

The list has no count or native fixed maximum. Decoder requires at least four
bytes for each next ID, four more for a completed record date, and 18 bytes
after a nonnegative progress ID for both minimum packed-GUID masks plus four
fixed u32 words. Each successful loop iteration consumes an ID and each record
consumes its full body. Allocation uses fallible one-record reservation after
minimum feasibility checks. No caller-selected or arbitrary cap is imposed.

The complete-body API rejects trailing bytes. This strict suffix rule is local
codec policy; native handlers do not establish frame EOF behavior.

## Four-source adjudications

Exact source revisions, handler/sender ranges, field operations, false-positive
literal hits, `0x04A2` disposition, and trace limits are recorded in the
[evidence dossier](../../docs/evidence/spec-054-review.md). Pinned revisions:

- Native build 12340 image SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

The native client registers the seven server messages in achievement/chat
handler initialization and sends `0x046B` from
`Script_SetAchievementComparisonUnit`. Handler control flow confirms field
order. wowdecomp reconstruction corroborates those paths; matching AzerothCore
writers/readers corroborate all admitted forms. The dossier reviews all
material native literal hits; stack sizes and allocator source-line arguments
are not opcode use.

Pinned-source discrepancies and implementation defects are adjudicated by
native instructions:

1. wowm/generated achievement-array helpers stop only on `0xFFFFFFFF`; native
   handlers loop while signed ID is nonnegative, so every negative i32 ends a
   list. Local decoder accepts and preserves any such exact terminator.
2. wowm/generated `AchievementInProgress` constrains its flags word to
   `Bool32`; native reads/stores raw u32, while AC emits 0 or 1. Local type keeps
   raw bits.
3. wowm/generated server-first layout declares one-byte `AchievementNameLinkType`
   and uses a generic UTF-8 CString reader; native `CGChat__OnServerFirstAchievement`
   reads a u32 link and a NUL string into a 96-byte destination, while AC sends
   u32 values 0/1. Local type uses raw u32 and bounded raw `WireCString`; an
   independent fixture includes a value above 255.
4. wow_messages `DateTime::try_from` validates civil calendar fields, but native
   `0x76CB60` reads one u32 and `0x76C970` extracts packed fields with all-ones
   component sentinels and no invalid-date rejection. Local
   `PackedCalendarTime` preserves raw bits without calendar normalization.
5. Generated `smsg_all_achievement_data.rs::size` and
   `smsg_respond_inspect_achievements.rs::size` use `done.len() * 4` although
   completed records are eight bytes, and omit both four-byte stream sentinels.
   Their writers emit the full bytes; local checked lengths agree with writers.
   Named public regression `achievement_data_length_counts_full_records_and_both_terminators`
   checks independent empty, one-record, and inspect fixtures.

The `0x04A2` literal at `0x00910718` is an allocator source-line argument in
`fmod_codec_fsb.cpp`, not packet traffic. Native handler/send census has no
registration/send; pinned wowdecomp has no body path; wow_messages has no
matching message (its `0x4A2` update-field index is unrelated); AzerothCore
retains only `STATUS_NEVER`/`Handle_NULL` catalog metadata. This bounded
cross-source review admits no build-12340 body contract. It does not claim
universal absence, no traffic, or an empty body.

## Fixtures and tests

The [fixture index](../../tests/fixtures/spec_054/README.md) contains 13 valid
literal bodies covering all eight admitted directions, empty/one/multiple
achievement streams, zero record/counter values, high counter bits, noncanonical
negative sentinel, completed/progress ordering, both server-first link branches,
raw u32 link values, and independently decoded/encoded maximum-name fixture
`S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME` with its complete fixed suffix. Seven malformed literals cover missing and misplaced
sentinels, progress-record minima, trailing data, and the server-first 96-byte
name maximum-plus-one wire case with a complete fixed suffix. All valid bodies test
exact decode, independent construction/write, encoded length, every strict
prefix, and forbidden suffix. Additional tests check native ID/terminator
invariants, name maximum/maximum-plus-one construction and decoding, directional opcode widths and
resolver status, and arbitrary-input safety/canonical re-encoding.

Round trips supplement independent fixture expectations. Packed GUID decoding
accepts selected zero octets as the shared primitive specifies; re-encoding
canonicalizes those selected-zero encodings. Property tests therefore require
semantic re-decode equality and measured output-size agreement, not byte identity
for noncanonical packed GUID inputs.

No packet captures, native execution, or fuzz assurance are claimed. The
repository has no approved decoder fuzz infrastructure; arbitrary-input tests
remain the available local assurance.

## Implementation and local status

Public codecs are in `src/world/messages/achievement/`; they reuse the shared
checked reader/writer and public `Guid`, `PackedCalendarTime`, and `WireCString`.
No dependency or application/runtime layer was added. The public error type
preserves shared reader, writer, primitive, and allocation sources. Decode
failure mutates no caller-owned state; encode failures expose no partial buffer.

Focused `cargo test --test spec_054` and focused Clippy passed during
implementation. Full repository formatting, Clippy, test/doctest, rustdoc, and
`make check` results are recorded in the completion handoff and `docs/bootstrap.md`.
Hosted CI has not been run. No broader full-protocol compatibility claim is
made.
