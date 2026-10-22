# SPEC-029: Death and resurrection messages

Status: implemented and archived.

Target: unmodified WoW 3.3.5a client build 12340. This spec owns 13 world
opcode slots and admits 12 message/direction bodies. `0x01E5` remains in the
catalog as a reviewed catalog-only/nonblocking row, not codec coverage.

Prerequisite: [SPEC-028](SPEC-028-combat-control-and-duels.md).

## Final row dispositions

| Opcode | Message / direction | Final wire contract | Codec / disposition |
| --- | --- | --- | --- |
| `0x015B` | `SMSG_RESURRECT_REQUEST` S→C | Full u64 GUID; u32-sized NUL-terminated raw name (count includes NUL); raw sickness and timer u8. | `SmsgResurrectRequest` |
| `0x015C` | `CMSG_RESURRECT_RESPONSE` C→S | Full u64 GUID + raw u8 status. | `CmsgResurrectResponse` |
| `0x01D2` | `CMSG_RECLAIM_CORPSE` C→S | Full u64 GUID. | `CmsgReclaimCorpse` |
| `0x01E5` | `CMSG_GHOST` C→S catalog entry | No build-12340 wire body contract admitted after bounded native/source review. | Reviewed catalog-only / nonblocking; no codec or packet fixture. |
| `0x021C` | `CMSG_SPIRIT_HEALER_ACTIVATE` C→S | Full u64 GUID. | `CmsgSpiritHealerActivate` |
| `0x0222` | `SMSG_SPIRIT_HEALER_CONFIRM` S→C | Full u64 GUID. | `SmsgSpiritHealerConfirm`; AC writer gap explicit. |
| `0x0252` | `SMSG_RESURRECT_FAILED` S→C | Valid empty body; native/wowdecomp handler refreshes active-player state without body reads; EOF untraced. wow_messages' u32 is ArcEmu-only. | `SmsgResurrectFailed` |
| `0x0269` | `SMSG_CORPSE_RECLAIM_DELAY` S→C | Raw u32 milliseconds. | `SmsgCorpseReclaimDelay` |
| `0x02B3` | `CMSG_SELF_RES` C→S | Empty body. | `CmsgSelfRes` |
| `0x0378` | `SMSG_DEATH_RELEASE_LOC` S→C | Raw u32 map word + three raw f32 words. | `SmsgDeathReleaseLoc` |
| `0x037A` | `SMSG_FORCED_DEATH_UPDATE` S→C | Valid empty body; native/wowdecomp handler updates repop timer and UI without body reads; EOF untraced. | `SmsgForcedDeathUpdate`; AC writer gap explicit. |
| `0x0494` | `SMSG_PRE_RESURRECT` S→C | Packed GUID. | `SmsgPreResurrect` |
| `0x049C` | `CMSG_HEARTH_AND_RESURRECT` C→S | Empty body. | `CmsgHearthAndResurrect` |

Per-message endpoint paths, exact source revisions/functions, native literal
review, conflicting declarations and evidence gaps are recorded in the
[native/source dossier](../../tests/fixtures/spec_029/native-review.md). No
native captures or client execution are claimed.

## Wire and codec contract

- All body integers use little-endian wire order. GUID forms are field-specific:
  full u64 for all rows except packed `0x0494`.
- `0x015B` minimum body is 15 bytes for empty name. Let `count` be the sized
  name-region count including final NUL: encoded body length is `14 + count`.
  Count must be nonzero, fit u32/host `usize`, and fit the input together with
  both required flag octets before name allocation. No UTF-8 conversion or
  arbitrary cap.
- Both native `0x015B` suffix octets and `0x015C` status remain raw u8 values.
  Native accessors test nonzero; codecs do not collapse them to booleans.
- AC `Spell::SendResurrectRequest` conditionally writes u32 zero for
  `SPELL_ATTR3_NO_RES_TIMER`. Native reader consumes only the two post-name u8
  fields and does not consume this AC extension. It is excluded from the
  canonical build-12340 body; the complete-body decoder rejects it as trailing
  data. This does not claim native EOF behavior.
- Complete-body decoders reject trailing bytes. Active `0x037A` and `0x0252`
  handlers perform their message actions without body reads, establishing valid
  empty layouts; strict suffix rejection is local complete-body policy, not
  native EOF behavior.
- `0x0269` stays raw milliseconds, correcting wow_messages `Seconds` /
  `Duration::from_secs`.
- `0x0378` map is raw u32, preserving `0xFFFFFFFF`; `Vector3` stores exact float
  words, including NaN payloads and signed zero.
- `0x0494` accepts noncanonical packed GUIDs with selected zero octets; shared
  encoder emits canonical packed bytes.
- `0x0252` has a valid empty body under the active-handler rule: native and
  wowdecomp handlers call `CGGameUI::UpdateActivePlayer` without reading fields.
  AzerothCore and supplemental TrinityCore have no matching writer; wow_messages
  declares only an explicitly ArcEmu-specific u32, which does not apply to
  Wrath. Native EOF and trailing-byte behavior remain untraced.
- `0x01E5` is not represented by a guessed empty codec or opaque payload.
  Its six native opcode-literal hits were traced; no wire sender/receiver/body
  contract was admitted. Keep opcode metadata visible.

Decoding proves reviewed wire structure, not identity, authorization, game
content validity or gameplay eligibility. No dead/alive state machine, reclaim
radius/cooldown, health restoration, corpse persistence or application policy is
part of these codecs.

## Implementation and errors

Public types live under `src/world/messages/death/`, use shared checked
`Reader`/`Writer`, `Guid`, `WireSizedNul`, `Vector3`, and `DeathError`. All
non-unit message fields are private; infallible constructors accept validated
wire values and accessors expose observations without allowing invariant-breaking
field mutation. Empty messages provide `new()`. No new dependencies or
feature-local byte engines were added.

Readers operate on borrowed input and return typed errors for truncation,
invalid sized-NUL lengths/terminators, and trailing bytes. The resurrection
name count is checked against available bytes plus its two mandatory suffix
octets before owned copying; no declared length is trusted for allocation
beyond available input. Writers validate exact size arithmetic and
reserve capacity before appending; their local output buffer is dropped on
failure, so no partial buffer escapes. No stateful crypto or caller-owned buffer
is changed.

## Independent fixtures and tests

The [fixture dossier](../../tests/fixtures/spec_029/README.md) records 22
accepted byte fixtures: 21 canonical body fixtures plus a native-accepted
noncanonical packed-GUID input. It covers every admitted
direction, the native resurrection base/name layouts, non-boolean raw fields,
full and packed GUID boundaries, zero/maximum u32 words, map sentinel and raw
float bits. The AC `NO_RES_TIMER` extension remains a source candidate under
`unresolved/`; the named regression constructs it independently and rejects it
as noncanonical trailing data. No packet fixture is assigned to `CMSG_GHOST`;
`SMSG_RESURRECT_FAILED` has an independent empty-body fixture.

`tests/spec_029.rs` checks independent reads and separately constructed writes,
encoded sizes, selected-zero packed-GUID acceptance/canonicalization, every
truncation point for representative layouts (including the maximum packed-GUID
fixture), malformed count/terminator/truncation, strict
suffix rejection, the AC-extension rejection regression, client opcode widths,
arbitrary input and generated nested resurrection values. The admitted
no-read `0x037A` empty-body codec retains its explicit unread-suffix limitation.
`0x0252` has an independent empty-body fixture and named codec coverage under
the active-handler rule; native EOF remains untraced.

Fuzz infrastructure is not available; arbitrary-input property tests are not
fuzz assurance. Tests use no source checkouts, sockets, client executable or
external service.

## Validation and closure

Required local checks, results, coverage updates, and fixture IDs are summarized
in [PLAN.md](../PLAN.md), [COVERAGE.md](../COVERAGE.md), and the [fixture README](../../tests/fixtures/spec_029/README.md).
`CMSG_GHOST` remains reviewed catalog-only/nonblocking under
[CONTRACT.md](../CONTRACT.md); all other rows have admitted contracts and typed
body codecs. `SMSG_RESURRECT_FAILED` has a valid empty body because its active
native/wowdecomp player-refresh handler reads no fields. This does not establish
native EOF behavior; the complete-body decoder rejects suffixes under local API
policy. The owning spec is archived without claiming hosted CI, client
execution, packet captures, or fuzz assurance.
