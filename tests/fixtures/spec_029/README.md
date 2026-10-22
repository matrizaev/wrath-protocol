# SPEC-029: Death and resurrection fixture evidence

Build-12340 world message bodies only. The 22 accepted byte fixtures below
include 21 canonical body expectations and one native-accepted noncanonical
packed-GUID input; all are handwritten/synthetic, not packet captures. They
are exercised through public production codecs by `tests/spec_029.rs`.
`CMSG_GHOST` remains reviewed catalog-only. `SMSG_RESURRECT_FAILED` has a valid
empty body because its active native/wowdecomp handler refreshes player state
without body reads.

## Accepted independent literals

| Fixture ID | File | Bytes | Provenance / contract exercised |
| --- | --- | ---: | --- |
| `S029-015B-SC-RESURRECT-REQUEST-EMPTY-NAME` | [request-native-normal-15.hex](request-native-normal-15.hex) | 15 | Native full-GUID + sized-name + two-u8 read shape; empty raw name has count 1 including NUL. |
| `S029-015B-SC-RESURRECT-REQUEST-RAW-FLAGS` | [request-native-raw-flags.hex](request-native-raw-flags.hex) | 15 | Native sickness/timer suffix octets `FE 80`; nonzero values retained, not decoded as bool. |
| `S029-015B-SC-RESURRECT-REQUEST-NAME-RAW-FLAGS` | [resurrect-request-name-and-raw-flags.hex](resurrect-request-name-and-raw-flags.hex) | 16 | Nonempty raw name, u32 count including final NUL, independent full GUID and raw flag order. |
| `S029-015C-CS-RESURRECT-RESPONSE-RAW-STATUS` | [resurrect-response-full-guid-raw-status.hex](resurrect-response-full-guid-raw-status.hex) | 9 | Native sender + AC reader: full GUID then raw status `FE`. |
| `S029-015C-CS-RESURRECT-RESPONSE-STATUS-MAX` | [resurrect-response-status-max.hex](resurrect-response-status-max.hex) | 9 | Zero GUID and maximum raw status octet. |
| `S029-01D2-CS-RECLAIM-CORPSE-FULL-GUID` | [reclaim-corpse-full-guid.hex](reclaim-corpse-full-guid.hex) | 8 | Native sender and AC reader full GUID. |
| `S029-01D2-CS-RECLAIM-CORPSE-GUID-MAX` | [reclaim-corpse-guid-max.hex](reclaim-corpse-guid-max.hex) | 8 | Full-GUID `u64::MAX` boundary. |
| `S029-021C-CS-SPIRIT-HEALER-ACTIVATE-FULL-GUID` | [spirit-healer-activate-full-guid.hex](spirit-healer-activate-full-guid.hex) | 8 | Native sender and AC reader full GUID. |
| `S029-0222-SC-SPIRIT-HEALER-CONFIRM-FULL-GUID` | [spirit-healer-confirm-full-guid.hex](spirit-healer-confirm-full-guid.hex) | 8 | Native reader + wowm declaration full GUID; AC writer gap remains explicit. |
| `S029-0269-SC-CORPSE-RECLAIM-DELAY-MILLISECONDS` | [corpse-reclaim-delay-raw-milliseconds.hex](corpse-reclaim-delay-raw-milliseconds.hex) | 4 | Native millisecond clock addition + AC raw u32 writer; `0x12345678`. |
| `S029-0269-SC-CORPSE-RECLAIM-DELAY-ZERO` | [corpse-reclaim-delay-zero.hex](corpse-reclaim-delay-zero.hex) | 4 | Zero millisecond boundary. |
| `S029-0269-SC-CORPSE-RECLAIM-DELAY-U32-MAX` | [corpse-reclaim-delay-u32-max.hex](corpse-reclaim-delay-u32-max.hex) | 4 | Maximum raw millisecond word. |
| `S029-02B3-CS-SELF-RES-EMPTY` | [self-res-empty.hex](self-res-empty.hex) | 0 | Native opcode-only sender, AC no-read handler and empty declaration. |
| `S029-0378-SC-DEATH-RELEASE-CLEAR-MAP` | [death-release-location-clear-sentinel.hex](death-release-location-clear-sentinel.hex) | 16 | AC-observed raw map `0xFFFFFFFF` clear marker plus three zero f32 words; native raw-word reader. |
| `S029-0378-SC-DEATH-RELEASE-RAW-F32-WORDS` | [death-release-location-raw-f32-words.hex](death-release-location-raw-f32-words.hex) | 16 | Raw map and exact f32 words including NaN payload and signed zero. |
| `S029-037A-SC-FORCED-DEATH-UPDATE-EMPTY` | [forced-death-update-empty.hex](forced-death-update-empty.hex) | 0 | Native/wowdecomp forced-death UI update without body reads; valid empty body; AC writer gap. |
| `S029-0252-SC-RESURRECT-FAILED-EMPTY` | [resurrect-failed-empty.hex](resurrect-failed-empty.hex) | 0 | Native/wowdecomp active handler refreshes player state without body reads; valid empty body; ArcEmu-only u32 source candidate rejected for Wrath. |
| `S029-0494-SC-PRE-RESURRECT-PACKED-GUID` | [pre-resurrect-packed-guid.hex](pre-resurrect-packed-guid.hex) | 3 | Native `GetPackedGuid` reader + AC `GetPackGUID`; sparse low GUID octets. |
| `S029-0494-SC-PRE-RESURRECT-ZERO-PACKED-GUID` | [pre-resurrect-zero-packed-guid.hex](pre-resurrect-zero-packed-guid.hex) | 1 | Zero packed-GUID boundary (mask only). |
| `S029-0494-SC-PRE-RESURRECT-SELECTED-ZERO-OCTET` | [pre-resurrect-selected-zero-octet.hex](pre-resurrect-selected-zero-octet.hex) | 2 | Native accepts selected zero octet; writer canonicalizes to the mask-only zero GUID. |
| `S029-0494-SC-PRE-RESURRECT-GUID-U64-MAX` | [pre-resurrect-guid-u64-max.hex](pre-resurrect-guid-u64-max.hex) | 9 | Maximum full GUID encoded as packed mask plus eight octets. |
| `S029-049C-CS-HEARTH-AND-RESURRECT-EMPTY` | [hearth-and-resurrect-empty.hex](hearth-and-resurrect-empty.hex) | 0 | Native opcode-only sender, AC no-read handler and empty declaration. |

The `0x015B` field count includes the final NUL; empty-name body size is
`8 + 4 + 1 + 2 = 15` bytes. AC's conditional four-byte `NO_RES_TIMER` output is
not accepted as native wire data because native reader consumes only the two
suffix octets. Its bytes remain a source candidate under `unresolved/`, not an
accepted fixture. Complete-body codecs reject trailing bytes without claiming
native EOF enforcement. The valid empty `0x0252` body follows the active-handler
rule; native EOF and trailing-byte behavior remain untraced.

## Research-only source candidates

Files under [`unresolved/`](unresolved/) preserve historical source candidates;
tests do not read them. `request-reference.hex` is the 14-byte one-Bool
gtker/wow_messages shape and is rejected by native's second u8 read.
`request-ac.hex` and `request-ac-no-timer.hex` record AzerothCore source output,
including the custom conditional u32. These source candidates are not accepted
native expectations. `request-ac-no-timer.hex` documents the known extension
that the canonical codec rejects as trailing data. ByteBuffer reservation hints
are not actual wire sizes; string append already writes its NUL. The AC explicit
zero is the first native suffix octet; its following octet is the second.

## Source and native provenance

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d`: per-row `.wowm`
  declarations and matching generated/manual codec candidates are recorded in
  the [native/source review](native-review.md). No independent message-specific
  wire-byte tests exist; generated Wireshark parser output mirrors declarations.
  Its `SMSG_RESURRECT_FAILED` u32 is explicitly ArcEmu-only
  and does not establish a Wrath body layout.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`: exact readers,
  writers, registrations, and source gaps are recorded in the review. Notable
  byte helpers: `ByteBuffer` raw `ObjectGuid` operators write/read full u64;
  `PackedGuid` is separate; string append includes NUL.
- Native client SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`:
  retained instruction paths and literal disambiguation are detailed in the
  [native endpoint review](native-review.md). Review is static; no captures or
  client execution are claimed.

## Tests and limits

`tests/spec_029.rs` independently decodes and constructs every admitted shape,
checks exact lengths, the named selected-zero packed-GUID acceptance/canonicalization,
every representative truncation point (including every strict prefix of the
maximum packed-GUID fixture), trailing bytes, zero/maximum
scalar/GUID boundaries, invalid sized-NUL counts/terminators, rejection of the
AC-only extension (`S029-015B-SC-AC-NO-RES-TIMER-REJECT`), arbitrary byte
inputs, and generated nested resurrection requests. Fuzz infrastructure remains
unavailable; property tests do not claim fuzz assurance.

No test consults reference checkouts or external executables. ORACLE-029's
millisecond, raw-map, and raw-resurrection-octet corrections have public named
regression coverage. Native unread-suffix/EOF behavior, client execution,
packet captures, untraced native EOF behavior for `0x0252`, and AC writer gaps
for `0x0222` / `0x037A` remain limitations, not hidden compatibility claims.
