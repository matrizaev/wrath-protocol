# SPEC-050: Progression, reputation and titles

Status: **implemented and archived**. Twelve admitted directional codecs cover
twelve slots; `0x03F7` and `0x04EC` have bounded reviewed catalog-only
(nonblocking) dispositions. Canonical owner review supersedes provisional
SPEC-070/SPEC-071 labels.

Evidence and independent synthetic fixtures are indexed in
[`docs/evidence/spec-050-review.md`](../../docs/evidence/spec-050-review.md) and
[`tests/fixtures/spec_050/README.md`](../../tests/fixtures/spec_050/README.md).
No captures, client execution, native EOF claim, fuzz assurance, or hosted CI run
is claimed.

Prerequisites: [SPEC-049](SPEC-049-pets-and-stables.md). Numeric implementation order still applies.

## Goal

Cover the 14 assigned experience/level/reputation/faction and XP-toggle opcode slots. No standalone played-time opcode is included.

## Scope

Own the following 14 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0122` | `SMSG_INITIALIZE_FACTIONS` | S→C | native count/u8/u32 records |
| `0x0123` | `SMSG_SET_FACTION_VISIBLE` | S→C | native u32 |
| `0x0124` | `SMSG_SET_FACTION_STANDING` | S→C | native f32/u8/u32 + u32/u32 records |
| `0x0125` | `CMSG_SET_FACTION_ATWAR` | C→S | native u32/u8 |
| `0x01D0` | `SMSG_LOG_XPGAIN` | S→C | native conditional body; raw selectors/toggle octets |
| `0x01D4` | `SMSG_LEVELUP_INFO` | S→C | native fourteen u32s |
| `0x01F8` | `SMSG_EXPLORATION_EXPERIENCE` | S→C | native two u32s; EOF policy unproven |
| `0x02A5` | `SMSG_SET_FORCED_REACTIONS` | S→C | native u32 count + u32/u32 records |
| `0x0313` | `SMSG_SET_FACTION_ATWAR` | S→C | native receiver u32/u8; bit `0x02` inspected |
| `0x0317` | `CMSG_SET_FACTION_INACTIVE` | C→S | native u32/u8 |
| `0x0318` | `CMSG_SET_WATCHED_FACTION` | C→S | native u32, including `0xFFFFFFFF` sentinel |
| `0x03F7` | `CMSG_SET_TITLE_SUFFIX` | catalog name only | reviewed catalog-only / nonblocking |
| `0x04EC` | `CMSG_TOGGLE_XP_GAIN` | catalog name only | reviewed catalog-only / nonblocking |
| `0x04ED` | `SMSG_TOGGLE_XP_GAIN` | S→C | native one-u8 body; wowm empty-body defect corrected |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Experience award reasons and level-up records select creature/bonus/group/stat fields with exact widths and signedness. `SMSG_LOG_XPGAIN` retains raw award and recruit-a-friend octets; branch and boolean observations use zero versus nonzero without rejecting or normalizing unknown values. Faction initialization retains indexed records and actual `u8` flag masks. At-war/inactive requests instead carry scalar nonzero booleans, not those masks.
- `SMSG_TOGGLE_XP_GAIN` carries one raw u8 enabled octet; any nonzero value is enabled. `CMSG_SET_TITLE_SUFFIX` and `CMSG_TOGGLE_XP_GAIN` remain metadata-only because bounded native review establishes no message-specific sender/receiver body contract. Do not infer a title's existence or permission from its integer representation.
- No XP curve, reputation thresholds, stat calculation, faction hostility, PvP title eligibility or toggle entitlement. All calculations stay outside codecs.

### Reviewed reputation corrections

The pinned fork still has the faction defects recorded in
[KNOWN-ORACLE-BUGS.md](../KNOWN-ORACLE-BUGS.md). These field tables override its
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
- Check count multiplication, payload feasibility and encoded sizes before looping or allocating. Standing and forced-reaction records are eight bytes each; reject truncated records and two-byte visible/watched payloads rather than adopting faulty oracle widths.

Independent literal bodies and required regression IDs are recorded in the bug
ledger. They are structural fixtures, not assertions that synthetic large IDs
name client content or that a server applies the requested gameplay change.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze each XP reason tail, level-up stat array and full faction table with different visible/inactive/at-war bits. Initialization fixtures cover count 0, 1 and emitted count 128; native reader evidence shows five-byte records and no fixed 128 cap. XP selector and recruit-a-friend fields preserve noncanonical octets.
- Test negative signed reputation and high raw flag bits; these codecs impose no title-content or played-time policy.
- Assert application-disallowed but representable values remain encodable and decodable.
- Named regressions use the bug ledger's literal scalar, conditional and nested bodies. Cover list indices 0, 127, 128, 257, `u32::MAX - 1`, watched-none `0xFFFFFFFF`, negative standing bits, raw rank/selector/recruit-a-friend/toggle bytes 0/1/2/255, and exact sizes. Same-bug round trips are insufficient.
- Verify each message in its admitted direction, every strict prefix, trailing bytes, impossible counts and count/size overflow. Initialization count feasibility must be checked before allocation/iteration. Forced-reaction base IDs must not be confused with list indices or narrowed to `u16`.

## Evidence and completion record

Primary native artifact: pinned build-12340 client and retained `.text`
disassembly, identity and checksums recorded in
[the native cache README](../../.upstream/native-12340/README.md). Pinned
secondary revisions: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`. Per-row source paths, native
handler/sender traces, schema disagreements, catalog-only hit adjudication and
trace limits are in [`docs/evidence/spec-050-review.md`](../../docs/evidence/spec-050-review.md).
Opcode catalog cross-checks remain in [`COVERAGE.md`](../COVERAGE.md), but catalog
status is never treated as a body contract.

Independent body literals and public-path tests are indexed in
[`tests/fixtures/spec_050/README.md`](../../tests/fixtures/spec_050/README.md) and
[`tests/spec_050.rs`](../../tests/spec_050.rs). They cover admitted directions,
exact sizes, conditional/nested layouts, every strict prefix, trailing bytes,
raw values and count feasibility. Fixtures are synthetic—not captures. Runtime
catalog entry `0x04ED` is implemented; `tests/spec_010.rs` verifies S→C resolver
availability and rejects the opposite direction.

Local verification passes: `cargo +nightly fmt --all --check`, all-target/all-feature
Clippy with warnings denied, `cargo test --all-features` (including doctests and
architecture tests), warning-denied rustdoc, explicit `cargo test --test
architecture`, and `make check`.

Known evidence limits: no captured traffic, client execution, native
packet-boundary/EOF policy, fuzz assurance, or hosted CI result. The two
catalog-only dispositions establish no body and are bounded to this binary;
they do not prove universal absence across other builds or custom clients.

## Oracle schema locators (not protocol authority)

The following source declarations are retained as comparison locators, not as
contracts to copy. Native instructions control body existence, direction and
layout. Scalars are little-endian unless evidence states otherwise. Source
constants/ranges are not automatically wire-validity restrictions. Reputation
fields below record reviewed corrections to the pinned wow_messages fork.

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
exp_includes_recruit_a_friend_bonus: raw u8; preserve all octets, native treats nonzero as true
```

Native `CGChat__OnLogXPGain` reads the same conditional: award type zero reads
u32 experience-without-rested and f32 group bonus; nonzero skips both, then
reads the recruit-a-friend byte and tests zero/nonzero. AzerothCore
`Player::SendLogXPGain`, `Player.cpp:2385–2397`, emits canonical 0/1 and
22-byte KILL / 14-byte NON_KILL bodies; pinned wow_messages incorrectly models
the final byte as strict Bool. The local decoder preserves every octet. See
[owner evidence review](../../docs/evidence/spec-050-review.md#admitted-message-contracts).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `SMSG_EXPLORATION_EXPERIENCE` (S→C)

Canonical codec `SmsgExplorationExperience` in
`src/world/messages/progression/exploration_experience.rs` reads/writes two raw
u32 words, area ID then experience. Native dispatch/body reads, AzerothCore
sender and wowm/generated codec agree on exact eight-byte body. No area catalog
validation; native EOF remains unproven. See
[owner evidence review](../../docs/evidence/spec-050-review.md#admitted-message-contracts).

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
enabled: raw u8; any nonzero value means enabled
```

Native `OnPlayerEvent` registration and case read exactly one u8; this overrides
the empty wowm/generated declaration. Preserve the byte without bool
normalization. The opposite-direction `CMSG_TOGGLE_XP_GAIN` (`0x04EC`) is
catalog-only, not an empty-body message. See
[owner evidence review](../../docs/evidence/spec-050-review.md#admitted-message-contracts).

### Catalog-only name rows

`CMSG_SET_TITLE_SUFFIX` (`0x03F7`) and `CMSG_TOGGLE_XP_GAIN` (`0x04EC`) remain
in opcode metadata, but this build has no reviewed message-specific native
sender, registration or body path for either. No payload contract or empty body
is inferred. Their all-source comparison and material literal-hit
adjudication are recorded under [bounded catalog-only dispositions](../../docs/evidence/spec-050-review.md#final-bounded-catalog-only-dispositions).
