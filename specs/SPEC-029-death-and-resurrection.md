# SPEC-029: Death and resurrection messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-028](implemented/SPEC-028-combat-control-and-duels.md). Numeric implementation order still applies.

## Goal

Cover corpse reclaim, spirit-healer, resurrection offer/response and death-location packets.

## Scope

Own the following 13 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x015B` | `SMSG_RESURRECT_REQUEST` | S→C | native two-u8 suffix; sickness/timer meaning traced; EOF and AC `NO_RES_TIMER` tail unresolved |
| `0x015C` | `CMSG_RESURRECT_RESPONSE` | C→S | native + AC full GUID and raw u8 status |
| `0x01D2` | `CMSG_RECLAIM_CORPSE` | C→S | native + AC full GUID |
| `0x01E5` | `CMSG_GHOST` | C→S candidate | unresolved catalog/static-opcode references; no proved native endpoint |
| `0x021C` | `CMSG_SPIRIT_HEALER_ACTIVATE` | C→S | native + AC full GUID |
| `0x0222` | `SMSG_SPIRIT_HEALER_CONFIRM` | S→C | native full GUID; AC writer gap |
| `0x0252` | `SMSG_RESURRECT_FAILED` | S→C | native no-read route; ArcEmu-only u32 declaration; applicability/body unresolved |
| `0x0269` | `SMSG_CORPSE_RECLAIM_DELAY` | S→C | native + AC raw u32 milliseconds; wowm `Seconds` conflict |
| `0x02B3` | `CMSG_SELF_RES` | C→S | native + AC empty body |
| `0x0378` | `SMSG_DEATH_RELEASE_LOC` | S→C | native + AC raw u32 map and three floats; wowm closed Map conflict |
| `0x037A` | `SMSG_FORCED_DEATH_UPDATE` | S→C | native no-read route and empty declaration; AC writer gap |
| `0x0494` | `SMSG_PRE_RESURRECT` | S→C | native + AC packed GUID |
| `0x049C` | `CMSG_HEARTH_AND_RESURRECT` | C→S | native + AC empty body |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Distinguish corpse/player/healer GUID forms, resurrection status fields, names and location/delay payloads. Success/failure notifications may be empty but require their own evidenced lengths.
- Native review establishes `SMSG_CORPSE_RECLAIM_DELAY` as raw u32 milliseconds and `SMSG_DEATH_RELEASE_LOC` as raw u32 map word plus three raw f32 words. These override the pinned `Seconds` and closed `Map` candidates; see ORACLE-029 entries. Corpse query templates remain in SPEC-017; battleground healer queue/time forms are assigned to SPEC-051.
- No dead/alive state machine, reclaim radius, cooldown eligibility, health restoration rules or corpse persistence. A valid wire response is not resurrection authorization.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze offer/accept/refuse/failure fixtures with different GUIDs and nonzero reclaim delays; verify all conditional name/string fields.
- Test opcode-only requests, unexpected tails, high GUID octets and truncation at each scalar boundary.
- Check map/location byte order independently from a local coordinate round trip.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Native and two-source review is recorded in the [SPEC-029 endpoint dossier](../tests/fixtures/spec_029/native-review.md). It uses retained build-12340 disassembly/indexes and pinned source revisions; no new extraction or client execution is claimed. The review closes ordinary GUID/status/empty/packed-GUID layouts and identifies three source corrections. It does not close message applicability, strict EOF, or the disputed resurrection-request suffix.

Blocking rows:

- `0x015B` `SMSG_RESURRECT_REQUEST` — decide strict-body policy for AC's conditional `NO_RES_TIMER` u32 versus native known-prefix handling; no arbitrary suffix rule.
- `0x01E5` `CMSG_GHOST` — static native opcode references and AC `Handle_NULL` do not establish wire applicability/body; trace the internal packet-shaped candidate to its consumer or obtain independent evidence.
- `0x0252` `SMSG_RESURRECT_FAILED` — native route reads no body, wowm's u32 is ArcEmu-only, and no pinned AC writer exists; decide admitted empty/u32 or reviewed catalog-only disposition from independent evidence.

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

### `SMSG_RESURRECT_REQUEST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_resurrect_request.wowm:1–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
name_region_length: u32
name_region: NUL-terminated raw bytes [u8; name_region_length]
sickness: raw u8
timer: raw u8
```

The name length includes its NUL terminator; preserve bytes without UTF-8
conversion. Native `OnResurrectRequest` at `0x006DBD00` reads this prefix. The first and
second octets are stored separately and observed through native
`Script_ResurrectHasSickness` (`0x005159C0`) and
`Script_ResurrectHasTimer` (`0x00515A00`), each treating nonzero as true. Keep
raw octets; do not use strict Bool decoding. Empty-name minimum is 15 bytes.
Native suffix/EOF behavior and AC's conditional 4-byte `NO_RES_TIMER` tail
remain unresolved; no arbitrary optional extension is inferred.

### `CMSG_RESURRECT_RESPONSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_resurrect_response.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
status: raw u8
```

Native sender and AC reader agree on nine bytes. Native accept/decline callers
emit status 1/0; AC uses zero for refusal and nonzero for acceptance. Preserve
other octets without gameplay validation.

### `CMSG_RECLAIM_CORPSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_reclaim_corpse.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_SPIRIT_HEALER_ACTIVATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_spirit_healer_activate.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_SPIRIT_HEALER_CONFIRM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_spirit_healer_confirm.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_RESURRECT_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_resurrect_failed.wowm:1–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
```

### `SMSG_CORPSE_RECLAIM_DELAY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_corpse_reclaim_delay.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
delay_milliseconds: raw u32
```

Native adds this word directly to `OsGetAsyncTimeMs`; AC converts its
second-based game delay to milliseconds before writing. Pinned `Seconds` /
`Duration::from_secs` declaration is corrected by ORACLE-029.

### `CMSG_SELF_RES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_self_res.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_DEATH_RELEASE_LOC` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_death_release_loc.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_death_release_loc.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map_word: raw u32
position_words: [raw f32; 3]
```

Native reads four raw words; AC emits `0xFFFFFFFF` with zero position to clear
the healer marker. The pinned closed `Map` conversion cannot represent this
observed value; see ORACLE-029.

### `SMSG_FORCED_DEATH_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_forced_death_update.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_PRE_RESURRECT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_pre_resurrect.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pre_resurrect.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
```

### `CMSG_HEARTH_AND_RESURRECT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_hearth_and_resurrect.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_hearth_and_resurrect.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
