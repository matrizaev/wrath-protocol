# SPEC-030: Spell casting, channeling and targets

Status: implemented; archived under `implemented/` after completion review.

**Delivery:** 20 admitted body codecs across 20 opcode directions, plus two
reviewed catalog-only/nonblocking dispositions with no codecs. All 22 catalog
slots have a final disposition. This is protocol-body coverage for the reviewed
build-12340 contracts, not a claim of complete client/server interoperability,
packet captures, native trailing-byte policy, or application eligibility.

Prerequisites: [SPEC-029](SPEC-029-death-and-resurrection.md).
Next numeric work: [SPEC-031](../SPEC-031-aura-cooldown-and-spell-state.md).

## Scope and dispositions

Standalone typed message bodies only. Sockets, framing, sessions, scheduling,
persistence, gameplay rules and application-model conversions remain caller
owned. Body codecs use the shared codec readers/writers, exact-byte conventions,
checked lengths/counts, and typed errors. Complete body readers reject trailing
bytes; this is the library's contract and is not attributed to native EOF
behavior.

| Opcode | Message / direction | Disposition | Evidenced body shape and length |
| --- | --- | --- | --- |
| `0x012E` | `CMSG_CAST_SPELL`, C→S | codec | counter u8 + spell u32 + flags u8 + target record; flag bit `0x02` adds elevation/speed and nested selector-controlled movement. Variable target/movement fields. |
| `0x012F` | `CMSG_CANCEL_CAST`, C→S | codec | counter u8 + spell u32; 5 bytes. |
| `0x0130` | `SMSG_CAST_FAILED`, S→C | codec | count u8 + spell u32 + result u8 + 0/1/2 raw u32 tail words; 6/10/14 bytes. Tail shape follows remaining body bytes, not result. |
| `0x0131` | `SMSG_SPELL_START`, S→C | codec | two packed GUIDs + count u8 + spell/flags/timer u32 + targets; conditional power, rune-transition list, ammo and two-word groups. Target STRING contributes exactly 128 raw bytes. Variable, branches documented below. |
| `0x0132` | `SMSG_SPELL_GO`, S→C | codec | two packed GUIDs + count/spell/flags/time + u8 hit count and full-GUID hits + u8 miss count and miss records + targets; conditional power, variable rune-transition bytes, missile, ammo, two-word and target-mask destination fields. |
| `0x0133` | `SMSG_SPELL_FAILURE`, S→C | codec | packed GUID + count u8 + spell u32 + result u8; 7–15 bytes. |
| `0x0138` | `SMSG_PET_CAST_FAILED`, S→C | codec | count u8 + spell u32 + result u8 + 0/1/2 remainder-selected raw u32 words; 6/10/14 bytes. |
| `0x0139` | `MSG_CHANNEL_START`, native S→C only | codec for evidenced direction | packed GUID + spell u32 + duration u32; 9–17 bytes. No C→S body admitted. |
| `0x013A` | `MSG_CHANNEL_UPDATE`, native S→C only | codec for evidenced direction | packed GUID + remaining-time u32; 5–13 bytes. No C→S body admitted. |
| `0x013B` | `CMSG_CANCEL_CHANNELLING`, C→S | codec | spell ID u32; 4 bytes. |
| `0x014D` | `SMSG_RESUME_CAST_BAR`, S→C | native-only codec | two packed GUIDs + three raw u32 words; 14–30 bytes. Field meanings are unassigned. |
| `0x01E2` | `SMSG_SPELL_DELAYED`, S→C | codec | packed GUID + delay u32; 5–13 bytes. |
| `0x01F0` | `CMSG_PET_CAST_SPELL`, C→S | codec | full pet GUID + count u8 + spell u32 + flags u8 + targets; cast bit `0x02` adds trajectory/movement. |
| `0x02A6` | `SMSG_SPELL_FAILED_OTHER`, S→C | codec | packed GUID + count u8 + spell u32 + result u8; 7–15 bytes. |
| `0x0330` | `SMSG_SPELL_UPDATE_CHAIN_TARGETS`, S→C | codec | full caster GUID + spell u32 + count u32 + that many full GUIDs; 16 + 8×count bytes; count feasibility checked before allocation/iteration. |
| `0x03D0` | catalog `CMSG_TARGET_CAST` claim | reviewed catalog-only/nonblocking | No admitted build-12340 sender, receiver, or body contract; no codec. |
| `0x03D1` | catalog `CMSG_TARGET_SCRIPT_CAST` claim | reviewed catalog-only/nonblocking | Three native literals resolve to local state setters, not transport sends; no admitted body contract; no codec. |
| `0x03F8` | `CMSG_SPELLCLICK`, C→S | codec | full GUID u64; 8 bytes. |
| `0x0462` | `CMSG_UPDATE_MISSILE_TRAJECTORY`, C→S | codec | full GUID + spell + 8 f32 words + raw selector u8; selector zero adds no trailer, nonzero adds movement opcode u32, packed GUID and MovementInfo. Base 45 bytes. |
| `0x048E` | `SMSG_NOTIFY_DEST_LOC_SPELL_CAST`, S→C | native-only codec | Native handler requests 64 bytes; bytes 0–7 full GUID, byte 56 observed, other bytes raw. Codec models fixed 64-byte record; native trailing policy unknown. |
| `0x04BE` | `CMSG_UPDATE_PROJECTILE_POSITION`, C→S | codec | full GUID + spell u32 + count u8 + xyz f32 words; 25 bytes. |
| `0x04BF` | `SMSG_SET_PROJECTILE_POSITION`, S→C | codec | full GUID + count u8 + xyz f32 words; 21 bytes. |

Detailed message-by-message native/source comparisons and synthetic literal IDs
are in the [fixture/evidence dossier](../../tests/fixtures/spec_030/README.md).
The two catalog dispositions are bounded to this pinned client and must be
reopened if concrete endpoint evidence appears; they do not claim absence on
other builds or custom servers.

## Shared targets and conditional layouts

`SpellCastTargets` retains the complete raw u32 mask. Independent bits select
full GUID unit/item targets, source/destination locations, and target string;
flagged locations contain packed transport GUID plus three raw f32 words. The
STRING bit `0x2000` selects exactly 128 uninterpreted bytes, without NUL,
UTF-8, or zero-padding rules. It precedes later start/go optionals.

For client cast and pet-cast requests, `cast_flags & 0x02 != 0` selects
trajectory elevation/speed. The nested movement selector uses zero for no
movement and nonzero for movement; native `SendCast` passes canonical selector 1
to helper `0x0071F060` at `0x0080B466`, while the AzerothCore reader treats any
nonzero value as selected. Both cast request codecs
retain the raw selector, including noncanonical value 2. The trajectory-update
message preserves its raw movement selector and branches on zero/nonzero in the
same manner. Movement payload is opcode u32 + packed mover GUID + shared
`MovementInfo`; nested reader validity is delegated to the shared production
codec. Unknown raw flag bits are preserved; closed nested discriminants with
unresolvable extent return typed errors.

Spell-go hit and miss counts are u8. Each hit is a full u64 GUID; each miss is
a full u64 GUID, raw miss-info u8, and one additional u8 only for reflect miss
selector. Count-derived minimum bytes are validated before allocation or loops.
Rune updates carry two raw mask bytes followed by one cooldown u8 per set-before,
clear-after rune bit; do not assume six bytes. Spell-start's native rune-list
branch is separate and likewise carries two masks followed by transitioned
rune cooldown bytes. Spell-go destination's extra byte is selected by target
mask bit `0x40`, not cast flags. No gameplay interpretation or spell-content
validation is performed.

## Source corrections and evidence priority

Pinned snapshots: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native image SHA-256:
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Native instruction evidence controls; where it is silent, exercised AC code is
preferred to wow_messages declarations. Exact native/source path findings and
limits are listed in dossier. Key corrections:

- Native cast-target STRING is fixed 128-byte raw buffer, not variable CString.
- Native cast target locations include packed transport GUIDs; spell-go
  destination trailer follows target-mask bit.
- Cast request trajectory uses cast flag bit `0x02`, not enum equality. The
  nested movement selector is zero/nonzero and raw-preserved, not a closed 0/1
  enum; selector-2 reads and writes have named cast and pet-cast regressions.
- Cancel-cast includes counter byte. Cast-failed and pet-cast-failed contain no
  `multiple_casts` Bool; their up-to-two-word tails are remainder-selected.
- Spell-start has native rune-list conditional; spell-go rune cooldown count is
  transition-selected, not fixed six. Destination byte selector is target mask.
- Spell-failed-other has four fields, not the two fields in pinned wowm.
- Spell-delayed uses packed, not full, GUID. Missile trajectory update uses the
  semantic `SpellId` newtype, preserves its raw zero/nonzero movement selector,
  and has a conditional nested movement trailer.
- Resume-cast-bar and destination-location notification have native receiver
  layouts but no matching pinned wowm declaration or AC body writer. Resume
  fields stay neutral; notification bytes remain raw unless native directly
  observed them.
- `0x03D1` has an older pinned wowm name collision: `CMSG_CHANNEL_DISPLAY_LIST`
  uses that value only for `2.4.3`; the `3.3.5` declaration uses `0x03D2` and
  AzerothCore likewise registers its separate channel-display handler at `0x03D2`.
  It does not define the build-12340 `CMSG_TARGET_SCRIPT_CAST` body.
- `MSG_CHANNEL_START` and `MSG_CHANNEL_UPDATE` are admitted only S→C from native
  receiver evidence; no reciprocal client body is inferred from `MSG` label.

The corresponding ORACLE-030 entries live in
[KNOWN-ORACLE-BUGS.md](../KNOWN-ORACLE-BUGS.md). The source correction ledger does
not claim native execution, packet captures, or EOF policy.

## Tests, limits and gates

`tests/spec_030.rs` exercises public production codec paths with independent
literal reads/writes, exact lengths, conditional layouts, selector-2 cast and
pet-cast regressions, all strict prefixes
of representative bodies, trailing-byte errors, legal remainder-tail prefixes,
raw bit/float preservation, unknown result values, count feasibility and
maximum u8 counts, constructor mismatch errors, and arbitrary-input properties for every decoder. Synthetic literals are
listed individually in the dossier; no oracle encoder generates expectations.
Fuzz infrastructure and smoke command are not available; property tests are not
fuzz assurance.

Local validation after this completion pass is recorded in
[docs/bootstrap.md](../../docs/bootstrap.md). Shared `make check` remains the
repository gate. Hosted CI and native execution/capture were unavailable; no
claim is made that they ran.
