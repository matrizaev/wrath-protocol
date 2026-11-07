# SPEC-064: Cheat, debug and profiling catalog families

Status: implemented.

**Planning/evidence status:** `0x0015` native direction, fixed-field contract,
and typed codec are implemented under this owner. Its synthetic fixture and
public codec tests are recorded in the evidence dossier. Focused review found
eight additional native endpoint/body candidates; all remain unimplemented
without independent fixtures or final dispositions. All 73 catalog audit
obligations remain open; this is not a claim of completed compatibility.

Prerequisites: [SPEC-063](SPEC-063-gm-administration-catalog.md). Numeric implementation order still applies.

## Goal

Resolve cataloged cheat/debug/bot/profiling/script/diagnostic data packet definitions for the native build.

## Scope

Own the following 74 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x000C` | `CMSG_DEBUG_CHANGECELLZONE` | C→S | catalog-only |
| `0x0015` | `SMSG_CHECK_FOR_BOTS` | S→C | native fixed 16-byte opaque field; codec implemented; native suffix/EOF policy unproven |
| `0x0017` | `CMSG_BOT_DETECTED2` | C→S native sender | two-u32 body candidate; codec/fixture pending |
| `0x001F` | `CMSG_WEATHER_SPEED_CHEAT` | C→S | catalog-only |
| `0x0024` | `CMSG_CHEAT_SETMONEY` | C→S | catalog-only |
| `0x0025` | `CMSG_LEVEL_CHEAT` | C→S | catalog-only |
| `0x0026` | `CMSG_PET_LEVEL_CHEAT` | C→S | catalog-only |
| `0x0028` | `CMSG_COOLDOWN_CHEAT` | C→S | catalog-only |
| `0x0029` | `CMSG_USE_SKILL_CHEAT` | C→S | catalog-only |
| `0x002E` | `CMSG_DEBUG_AISTATE` | C→S | catalog-only |
| `0x002F` | `SMSG_DEBUG_AISTATE` | S→C | catalog-only |
| `0x0030` | `CMSG_DISABLE_PVP_CHEAT` | C→S | catalog-only |
| `0x00F8` | `CMSG_TRIGGER_CINEMATIC_CHEAT` | C→S | catalog-only |
| `0x0126` | `CMSG_SET_FACTION_CHEAT` | C→S | catalog-only |
| `0x0140` | `CMSG_DEBUG_PASSIVE_AURA` | C→S | catalog-only |
| `0x01D8` | `CMSG_SET_SKILL_CHEAT` | C→S | catalog-only |
| `0x01E1` | `SMSG_COOLDOWN_CHEAT` | S→C native receiver | u64 GUID read candidate; suffix/EOF unproven |
| `0x021D` | `CMSG_SET_STAT_CHEAT` | C→S | catalog-only |
| `0x0221` | `CMSG_XP_CHEAT` | C→S | catalog-only |
| `0x0223` | `CMSG_CHARACTER_POINT_CHEAT` | C→S | catalog-only |
| `0x0227` | `CMSG_SERVER_COMMAND` | C→S | catalog-only |
| `0x024D` | `SMSG_DEBUGAURAPROC` | S→C | catalog-only |
| `0x026C` | `CMSG_PLAYER_AI_CHEAT` | C→S | catalog-only |
| `0x0281` | `CMSG_RESET_FACTION_CHEAT` | C→S | catalog-only |
| `0x0287` | `CMSG_SET_DURABILITY_CHEAT` | C→S | catalog-only |
| `0x0288` | `CMSG_SET_PVP_RANK_CHEAT` | C→S | catalog-only |
| `0x0289` | `CMSG_ADD_PVP_MEDAL_CHEAT` | C→S | catalog-only |
| `0x028A` | `CMSG_DEL_PVP_MEDAL_CHEAT` | C→S | catalog-only |
| `0x0294` | `CMSG_TEST_DROP_RATE` | C→S | catalog-only |
| `0x0295` | `SMSG_TEST_DROP_RATE_RESULT` | S→C native receiver | bounded NUL-string candidate (`0x400` capacity); suffix/EOF unproven |
| `0x02B2` | `CMSG_SERVER_BROADCAST` | C→S | catalog-only |
| `0x02B5` | `CMSG_RUN_SCRIPT` | C→S | catalog-only |
| `0x02B6` | `SMSG_SCRIPT_MESSAGE` | S→C | catalog-only |
| `0x0315` | `CMSG_DEBUG_ACTIONS_START` | C→S | catalog-only |
| `0x0316` | `CMSG_DEBUG_ACTIONS_STOP` | C→S | catalog-only |
| `0x0323` | `CMSG_LUA_USAGE` | C→S | catalog-only |
| `0x032C` | `CMSG_IGNORE_KNOCKBACK_CHEAT` | C→S | catalog-only |
| `0x037B` | `CMSG_CHEAT_SET_HONOR_CURRENCY` | C→S | catalog-only |
| `0x037C` | `CMSG_CHEAT_SET_ARENA_CURRENCY` | C→S | catalog-only |
| `0x0387` | `CMSG_MAELSTROM_INVALIDATE_CACHE` | C→S | catalog-only |
| `0x0395` | `CMSG_MAELSTROM_GM_SENT_MAIL` | C→S | catalog-only |
| `0x0399` | `CMSG_ACTIVE_PVP_CHEAT` | C→S | catalog-only |
| `0x039A` | `CMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY` | C→S | catalog-only |
| `0x039B` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` | S→C native receiver | route to item parser; body unresolved |
| `0x039C` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE_WRITE_FILE` | S→C | catalog-only |
| `0x03A8` | `CMSG_IGNORE_REQUIREMENTS_CHEAT` | C→S | catalog-only |
| `0x03A9` | `SMSG_IGNORE_REQUIREMENTS_CHEAT` | S→C native receiver | shared handler route; body unresolved |
| `0x03C0` | `CMSG_BOT_DETECTED` | C→S native sender | three u8s + 20-byte digest candidate; codec/fixture pending |
| `0x03C2` | `CMSG_CHEAT_PLAYER_LOGIN` | C→S | catalog-only |
| `0x03C3` | `CMSG_CHEAT_PLAYER_LOOKUP` | C→S | catalog-only |
| `0x03C4` | `SMSG_CHEAT_PLAYER_LOOKUP` | S→C | catalog-only |
| `0x03D8` | `CMSG_DEBUG_LIST_TARGETS` | C→S | catalog-only |
| `0x03D9` | `SMSG_DEBUG_LIST_TARGETS` | S→C | catalog-only |
| `0x0400` | `CMSG_MAELSTROM_RENAME_GUILD` | C→S | catalog-only |
| `0x0405` | `CMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | C→S | catalog-only |
| `0x0406` | `SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | S→C native receiver | shared handler route; body unresolved |
| `0x041B` | `CMSG_QUERY_SERVER_BUCK_DATA` | C→S | catalog-only |
| `0x041C` | `CMSG_CLEAR_SERVER_BUCK_DATA` | C→S | catalog-only |
| `0x041D` | `SMSG_SERVER_BUCK_DATA` | S→C | catalog-only |
| `0x046E` | `CMSG_COMPLETE_ACHIEVEMENT_CHEAT` | C→S | catalog-only |
| `0x0470` | `CMSG_SET_CRITERIA_CHEAT` | C→S | catalog-only |
| `0x0472` | `CMSG_UNITANIMTIER_CHEAT` | C→S | catalog-only |
| `0x047E` | `CMSG_FORCE_SAY_CHEAT` | C→S | catalog-only |
| `0x048B` | `CMSG_DUMP_OBJECTS` | C→S | catalog-only |
| `0x048C` | `SMSG_DUMP_OBJECTS_DATA` | S→C | catalog-only |
| `0x0497` | `CMSG_FLOOD_GRACE_CHEAT` | C→S | catalog-only |
| `0x04A3` | `SMSG_SERVER_BUCK_DATA_START` | S→C | catalog-only |
| `0x04C9` | `CMSG_PROFILEDATA_REQUEST` | C→S | catalog-only |
| `0x04CA` | `SMSG_PROFILEDATA_RESPONSE` | S→C | catalog-only |
| `0x04CB` | `CMSG_START_BATTLEFIELD_CHEAT` | C→S | catalog-only |
| `0x04CC` | `CMSG_END_BATTLEFIELD_CHEAT` | C→S | catalog-only |
| `0x04DD` | `CMSG_SET_PAID_SERVICE_CHEAT` | C→S | catalog-only |
| `0x04FB` | `CMSG_DEBUG_SERVER_GEO` | C→S | catalog-only |
| `0x04FC` | `SMSG_DEBUG_SERVER_GEO` | S→C native receiver | return-true handler; body unresolved, not assumed empty |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Inventory assigned debug/cheat/test-drop-rate/profile/server-buck-data/geometry/bot and script-related requests/results with their exact counts, scalar widths and strings. Packet naming is not a field schema.
- Commands may be client-console-only, developer-only, obsolete or non-native; native-client evidence must establish which. Keep references and distinctions visible rather than narrowing the catalog to emulator gameplay.
- No script execution, debug service, bot detection, game mutation or policy. Compression/crypto-shaped diagnostics use existing reviewed boundaries only when actual bytes prove those envelopes.
- Split this feature into consecutively numbered subordinate work only through a reviewed plan update if needed; do not mark its unresolved catalog slots implemented en masse.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Every admitted request and response requires independent literal bytes and direction/build provenance, including multi-record debug replies.
- Test count/length/terminator/selector errors and payload feasibility before allocation or iteration on large profiling/object/geometry data without guessing a format.
- Audit all assigned slots for codec evidence or a reviewed non-native classification, with no blanket STATUS_NEVER exclusion.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Blocking catalog rows (73); eight have focused native endpoint/body candidates but remain unresolved:

- `0x000C` `CMSG_DEBUG_CHANGECELLZONE` — bounded native immediate-index review found no endpoint; direction/body remain unresolved. Do not infer absence or empty body.
- `0x0017` `CMSG_BOT_DETECTED2` — native sender/body candidate found; confirm contract and add independent fixture/codec under an approved owner plan.
- `0x001F` `CMSG_WEATHER_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0024` `CMSG_CHEAT_SETMONEY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0025` `CMSG_LEVEL_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0026` `CMSG_PET_LEVEL_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0028` `CMSG_COOLDOWN_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0029` `CMSG_USE_SKILL_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x002E` `CMSG_DEBUG_AISTATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x002F` `SMSG_DEBUG_AISTATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0030` `CMSG_DISABLE_PVP_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00F8` `CMSG_TRIGGER_CINEMATIC_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0126` `CMSG_SET_FACTION_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0140` `CMSG_DEBUG_PASSIVE_AURA` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01D8` `CMSG_SET_SKILL_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01E1` `SMSG_COOLDOWN_CHEAT` — native receiver reads a u64 GUID candidate; confirm body/EOF policy and add independent fixture/codec under an approved owner plan.
- `0x021D` `CMSG_SET_STAT_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0221` `CMSG_XP_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0223` `CMSG_CHARACTER_POINT_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0227` `CMSG_SERVER_COMMAND` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x024D` `SMSG_DEBUGAURAPROC` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x026C` `CMSG_PLAYER_AI_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0281` `CMSG_RESET_FACTION_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0287` `CMSG_SET_DURABILITY_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0288` `CMSG_SET_PVP_RANK_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0289` `CMSG_ADD_PVP_MEDAL_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x028A` `CMSG_DEL_PVP_MEDAL_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0294` `CMSG_TEST_DROP_RATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0295` `SMSG_TEST_DROP_RATE_RESULT` — native bounded string-read candidate found; review contract and add independent fixture/codec under an approved owner plan.
- `0x02B2` `CMSG_SERVER_BROADCAST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02B5` `CMSG_RUN_SCRIPT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02B6` `SMSG_SCRIPT_MESSAGE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0315` `CMSG_DEBUG_ACTIONS_START` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0316` `CMSG_DEBUG_ACTIONS_STOP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0323` `CMSG_LUA_USAGE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x032C` `CMSG_IGNORE_KNOCKBACK_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x037B` `CMSG_CHEAT_SET_HONOR_CURRENCY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x037C` `CMSG_CHEAT_SET_ARENA_CURRENCY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0387` `CMSG_MAELSTROM_INVALIDATE_CACHE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0395` `CMSG_MAELSTROM_GM_SENT_MAIL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0399` `CMSG_ACTIVE_PVP_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x039A` `CMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x039B` `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` — native route to item parser found; body contract remains unresolved.
- `0x039C` `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE_WRITE_FILE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A8` `CMSG_IGNORE_REQUIREMENTS_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A9` `SMSG_IGNORE_REQUIREMENTS_CHEAT` — native shared-handler route found; body contract remains unresolved.
- `0x03C0` `CMSG_BOT_DETECTED` — guarded native sender with three-u8/20-byte candidate body; add independent fixture/codec under an approved owner plan.
- `0x03C2` `CMSG_CHEAT_PLAYER_LOGIN` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03C3` `CMSG_CHEAT_PLAYER_LOOKUP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03C4` `SMSG_CHEAT_PLAYER_LOOKUP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03D8` `CMSG_DEBUG_LIST_TARGETS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03D9` `SMSG_DEBUG_LIST_TARGETS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0400` `CMSG_MAELSTROM_RENAME_GUILD` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0405` `CMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0406` `SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` — native shared-handler route found; body contract remains unresolved.
- `0x041B` `CMSG_QUERY_SERVER_BUCK_DATA` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x041C` `CMSG_CLEAR_SERVER_BUCK_DATA` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x041D` `SMSG_SERVER_BUCK_DATA` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x046E` `CMSG_COMPLETE_ACHIEVEMENT_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0470` `CMSG_SET_CRITERIA_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0472` `CMSG_UNITANIMTIER_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x047E` `CMSG_FORCE_SAY_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x048B` `CMSG_DUMP_OBJECTS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x048C` `SMSG_DUMP_OBJECTS_DATA` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0497` `CMSG_FLOOD_GRACE_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04A3` `SMSG_SERVER_BUCK_DATA_START` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04C9` `CMSG_PROFILEDATA_REQUEST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04CA` `SMSG_PROFILEDATA_RESPONSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04CB` `CMSG_START_BATTLEFIELD_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04CC` `CMSG_END_BATTLEFIELD_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04DD` `CMSG_SET_PAID_SERVICE_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04FB` `CMSG_DEBUG_SERVER_GEO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04FC` `SMSG_DEBUG_SERVER_GEO` — native return-true handler found; body remains unresolved; do not infer empty body.

Resolved native row with implemented codec: `0x0015 SMSG_CHECK_FOR_BOTS` is
S→C with one fixed 16-byte opaque field. Its canonical codec is
`src/world/messages/diagnostic/`; it enforces exact length as complete-body API
policy, not as a native EOF claim. Tests cover the independent synthetic
fixture `S064-0015-SC-RAW-16`, strict prefixes, trailing data, arbitrary input,
and resolver availability. See the [SPEC-064 evidence
dossier](../../tests/fixtures/spec_064/README.md). Native short-input,
suffix, and EOF behavior remain unproven.

The `0x0015` owner follow-up and focused candidate pass do not resolve the other
73 catalog rows or complete SPEC-064 compatibility. Continue evidence review
and implementation only under separately approved owner plans; update coverage
and fixture records from observed results. Do not infer layouts or declare full
coverage from round trips, source enum presence, or opaque forwarding.
