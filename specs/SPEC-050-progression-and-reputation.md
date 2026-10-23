# SPEC-050: Progression, reputation and titles

Status: **unimplemented as canonical full feature**. SPEC-070's ten-message
subset has provisional codecs; no owner-spec promotion or full compatibility
claim.

**Planning/evidence status:** remaining source-backed contracts and explicit
blocking research obligations remain; selected rows and evidence are recorded
below and in the fixture/native dossiers.

## SPEC-070 provisional subset delivered

Eleven selected faction, reputation, exploration-XP, XP-log and level-up rows are implemented
under `src/world/messages/progression/` and tested in `tests/spec_050.rs`.
Independent synthetic body literals and source comparisons are indexed in
[`tests/fixtures/spec_050/README.md`](../tests/fixtures/spec_050/README.md).
The subset retains raw indices, flags, standing words and toggle bytes, and
bounds counted lists against remaining body bytes. Remaining SPEC-050 rows,
captures, fuzzing and full build-12340 compatibility are not established.

Prerequisites: [SPEC-049](implemented/SPEC-049-pets-and-stables.md). Numeric implementation order still applies.

## Goal

Cover experience/level/reputation/faction/title/played-time and XP-toggle payloads assigned here.

## Scope

Own the following 14 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0122` | `SMSG_INITIALIZE_FACTIONS` | S→C | gt-layout |
| `0x0123` | `SMSG_SET_FACTION_VISIBLE` | S→C | gt-layout |
| `0x0124` | `SMSG_SET_FACTION_STANDING` | S→C | gt-layout |
| `0x0125` | `CMSG_SET_FACTION_ATWAR` | C→S | gt-layout |
| `0x01D0` | `SMSG_LOG_XPGAIN` | S→C | gt-layout |
| `0x01D4` | `SMSG_LEVELUP_INFO` | S→C | gt-layout |
| `0x01F8` | `SMSG_EXPLORATION_EXPERIENCE` | S→C | SPEC-071 provisional two-u32 codec; native, ACore and wowm agree; EOF unproven |
| `0x02A5` | `SMSG_SET_FORCED_REACTIONS` | S→C | gt-layout |
| `0x0313` | `SMSG_SET_FACTION_ATWAR` | S→C | native receiver; no matching source body path |
| `0x0317` | `CMSG_SET_FACTION_INACTIVE` | C→S | gt-layout |
| `0x0318` | `CMSG_SET_WATCHED_FACTION` | C→S | gt-layout |
| `0x03F7` | `CMSG_SET_TITLE_SUFFIX` | C→S | catalog-only |
| `0x04EC` | `CMSG_TOGGLE_XP_GAIN` | C→S | catalog-only |
| `0x04ED` | `SMSG_TOGGLE_XP_GAIN` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Experience award reasons and level-up records select creature/bonus/group/stat fields with exact widths and signedness. Faction initialization retains indexed records and actual `u8` flag masks. At-war/inactive requests instead carry scalar nonzero booleans, not those masks.
- Title/set and XP-gain toggle forms preserve protocol IDs and empty/result structures; do not infer a title's existence or permission from its integer representation.
- No XP curve, reputation thresholds, stat calculation, faction hostility, PvP title eligibility or toggle entitlement. All calculations stay outside codecs.

### Reviewed reputation corrections

The pinned fork still has the faction defects recorded in
[KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md). These field tables override its
`Faction<u16>` declarations and closed-enum readers; do not copy those codecs.
All scalar words below are little-endian.

| Message | Ordered payload | Exact payload size |
| --- | --- | --- |
| `SMSG_SET_FACTION_VISIBLE` | `u32 reputation_list_id` | 4 |
| `SMSG_SET_FACTION_STANDING` | `f32 refer_a_friend_bonus`, `u8 any_rank_increased`, `u32 count`, count × (`u32 reputation_list_id`, `u32 standing_bits`) | `9 + 8*count` |
| `CMSG_SET_WATCHED_FACTION` | `u32 reputation_list_id_or_none` | 4 |
| `CMSG_SET_FACTION_INACTIVE` | `u32 reputation_list_id`, `u8 inactive` | 5 |
| `CMSG_SET_FACTION_ATWAR` | `u32 reputation_list_id`, `u8 at_war` | 5 |
| `SMSG_SET_FORCED_REACTIONS` | `u32 count`, count × (`u32 faction_id`, `u32 reputation_rank`) | `4 + 8*count` |
| `SMSG_SET_FACTION_ATWAR` | `u32 reputation_list_id`, raw `u8 state_bits` (native handler tests bit `0x02`) | 5 |

- Reputation-list indices and base `Faction.dbc` IDs are different protocol concepts. Use distinct lossless `u32` representations; neither is a closed DBC enum. The forced-reaction message uses base faction IDs, not list indices, and has its own related two-byte oracle defect.
- Watched value `0xFFFFFFFF` means no watched faction. Preserve other `u32` values at the structural boundary; caller/content interpretation decides whether a slot exists. Do not impose a 128-slot application validity rule on these scalar codecs.
- At-war/inactive bytes use zero versus nonzero semantics. Preserve raw bytes, including `0x02` and `0xFF`; do not interpret at-war as testing the `FactionFlag::AT_WAR` bit or normalize input silently. Define any convenience boolean constructors separately from lossless decoding.
- `SMSG_SET_FACTION_STANDING.any_rank_increased` is a raw u8. Native `OnSetFactionStanding` reads the octet and later tests zero/nonzero; that UI behavior is not codec validation. AzerothCore emits canonical 0/1, while wow_messages' strict Bool declaration does not override native evidence. Preserve and re-encode every octet.
- Standing is a 32-bit two's-complement earned-offset word, not an unsigned nonnegative reputation total or a rank. Preserve all bits; a signed observation/construction must use bit-preserving byte conversions, not a lossy numeric cast.
- Initialization has `u32 count`, then count × (`u8 flags`, `u32 standing_bits`). Native `CGReputationInfo__OnInitializeFactions` reads the count and consumes count five-byte records; no fixed 128-record wire cap appears. AzerothCore emits count 128, hence 644 payload bytes; fixture is structural and synthetic, not a capture. Enforce count feasibility against remaining bytes before looping or allocating; do not import the native DBC-application range or AzerothCore's standard count as wire validity.
- `SMSG_SET_FACTION_ATWAR` (`0x0313`) is native-only evidence: client receiver reads a u32 list index and a raw u8 whose `0x02` bit sets/clears at-war state. Keep this distinct from `CMSG_SET_FACTION_ATWAR`, whose AC receiver treats any nonzero byte as true. Do not infer identical scalar semantics from matching field widths.
- Check count multiplication, payload feasibility and encoded sizes before looping or allocating. Truncated six-byte standing/forced-reaction records and two-byte visible/watched payloads are invalid, not compatibility variants.

Independent literal bodies and required regression IDs are recorded in the bug
ledger. They are structural fixtures, not assertions that synthetic large IDs
name client content or that a server applies the requested gameplay change.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze each XP reason tail, level-up stat array and full faction table with different visible/inactive/at-war bits. Initialization fixtures cover count 0, 1 and standard emitted count 128; native reader evidence shows five-byte records and no fixed 128 cap.
- Test negative signed reputation and high raw flag bits, exact fixed array lengths, and title/played-time word order where assigned.
- Assert application-disallowed but representable values remain encodable and decodable.
- Named regressions use the bug ledger's literal four-/five-byte scalar bodies and 17-byte single-standing body. Cover list indices 0, 127, 128, 257, `u32::MAX - 1`, watched-none `0xFFFFFFFF`, negative standing bits, and raw `any_rank_increased` bytes 0/1/2/255. Assert sizes independently; same-bug round trips are insufficient.
- Verify each message in its admitted direction, every strict prefix, trailing bytes, impossible counts and count/size overflow. Initialization count feasibility must be checked before allocation/iteration. Forced-reaction base IDs must not be confused with list indices or narrowed to `u16`.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Entities/Player/Player.cpp`: watched-field initialization and updates.
- `src/server/game/Reputation/ReputationMgr.cpp:165–262`: forced reactions, standing, 128-entry initialization and visible-list writers.
- `src/server/game/Reputation/ReputationMgr.h:39–49`: `RepListID` is `uint32`, distinct from base faction ID.
- Original client binary `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, Binana `3.3.5a-windows-386`: `CGReputationInfo__OnInitializeFactions` at `0x005D2E30–0x005D2EA3`, registered for `0x0122` by `CGReputationInfo__InitializeGame` at `0x005D2EB0–0x005D2F86`. Handler reads u32 count and loops count times, each iteration reading u8 then u32; no fixed 128 parser cap appears. It then calls `CGReputationInfo__EnterWorld`. Records beyond the DBC lookup range may not be applied, but remain parsed wire entries.
- `src/server/game/Handlers/CharacterHandler.cpp:1292–1301`, `1338–1353`: at-war, watched and inactive readers.
- `wow_message_parser/wowm/world/faction/` plus the corresponding Wrath codecs: still faulty `Faction<u16>` fields, with no attached fixtures for the five corrected request/visible/standing declarations. No operational `0x0313` body path exists in either oracle.
- Cached native client receiver `CGReputationInfo__OnSetFactionAtWar` at `0x005D0850–0x005D08CE`, registered for `0x0313` at `0x005D2ECD`: reads `u32` via `0x0047B3C0`, then `u8` via `0x0047B340`; tests raw-byte bit `0x02` and updates the client's at-war state. This admits the S→C row and establishes five-byte minimum body shape; native EOF policy is not established. See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md) and retained cache artifact `.upstream/native-12340/spec-070/`.

Blocking rows (2):

- `0x03F7` `CMSG_SET_TITLE_SUFFIX` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03F7` `CMSG_SET_TITLE_SUFFIX` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04EC` `CMSG_TOGGLE_XP_GAIN` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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
observations, not automatically valid input restrictions. The reputation-list
fields below are explicit AzerothCore-backed corrections, not transcriptions of
the still-buggy fork. Their original declarations remain evidence locators only.

### `SMSG_INITIALIZE_FACTIONS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm:26–33`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_initialize_factions.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_factions: u32; count/length for factions
factions: FactionInitializer[amount_of_factions]
```

### `SMSG_SET_FACTION_VISIBLE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/faction/smsg_set_faction_visible.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_faction_visible.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reputation_list_id: u32; corrected from oracle Faction<u16>
```

### `SMSG_SET_FACTION_STANDING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/faction/smsg_set_faction_standing.wowm:25–34`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_faction_standing.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
refer_a_friend_bonus: f32 bits
any_rank_increased: raw u8; preserve all octets, native treats nonzero as set
amount_of_faction_standings: u32; count/length for faction_standings
faction_standings: FactionStanding[amount_of_faction_standings]
```

### `CMSG_SET_FACTION_ATWAR` (C→S declaration)

Definition: `wow_message_parser/wowm/world/faction/cmsg_set_faction_atwar.wowm:50–55`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_faction_atwar.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reputation_list_id: u32; corrected from oracle Faction<u16>
at_war: u8; zero/nonzero scalar, preserve raw byte; not FactionFlag
```

### `SMSG_LOG_XPGAIN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/exp/smsg_log_xpgain.wowm:21–33`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_log_xpgain.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: Guid<u64>
total_exp: u32
exp_type: ExperienceAwardType<u8; numeric catalog>
if selector(exp_type; KILL):
    experience_without_rested: u32
    exp_group_bonus: f32 bits
exp_includes_recruit_a_friend_bonus: Bool<u8>
```

Native `CGChat__OnLogXPGain` reads the same fields and conditional: award type
zero reads u32 experience-without-rested and f32 group bonus; nonzero skips both,
then reads the recruit-a-friend byte. AzerothCore `Player::SendLogXPGain`,
`Player.cpp:2385–2397`, emits 22-byte KILL and 14-byte NON_KILL bodies. Matches
pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_LEVELUP_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm:18–35`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_levelup_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
new_level: Level32
health: u32
mana: u32
rage: u32
focus: u32
energy: u32
happiness: u32
rune: u32
runic_power: u32
strength: u32
agility: u32
stamina: u32
intellect: u32
spirit: u32
```

Native `OnPlayerEvent` reads 14 u32s for this opcode. AzerothCore
`LevelUpInfo::Write`, `MiscPackets.cpp:34–47`, writes level, health, seven power
values, and five stats: exact 56-byte body. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_EXPLORATION_EXPERIENCE` (S→C)

Provisional codec `SmsgExplorationExperience` in
`src/world/messages/progression/exploration_experience.rs` reads/writes two raw
u32 words, area ID then experience. Native dispatch/body reads, AzerothCore
sender and wowm/generated codec agree on exact eight-byte body. No area catalog
validation; native EOF remains unproven. See
[progression evidence review](../docs/evidence/spec-071-progression-review.md).

Fixtures `XP-EXPLORATION-ZERO/RAW/MAX`; test
`exploration_experience_preserves_two_raw_words`.

### `SMSG_SET_FORCED_REACTIONS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/faction/smsg_set_forced_reactions.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_forced_reactions.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_reactions: u32; count/length for reactions
reactions: ForcedReaction[amount_of_reactions]
```

### `CMSG_SET_FACTION_INACTIVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/faction/cmsg_set_faction_inactive.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_faction_inactive.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reputation_list_id: u32; corrected from oracle Faction<u16>
inactive: u8; zero/nonzero scalar, preserve raw byte
```

### `CMSG_SET_WATCHED_FACTION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/faction/cmsg_set_watched_faction.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_watched_faction.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reputation_list_id_or_none: u32; 0xFFFFFFFF means none; corrected from oracle Faction<u16>
```

### `SMSG_TOGGLE_XP_GAIN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/exp/smsg_toggle_xp_gain.wowm:2–4`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_toggle_xp_gain.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
