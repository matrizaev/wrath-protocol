# SPEC-064: Cheat, debug and profiling catalog families

Status: partial; six source-evidenced routes, with remaining rows codec-free.

**Planning/evidence status:** Six source-evidenced rows now route through typed
body codecs: `0x0015`, `0x0017`, `0x01E1`, `0x0295`, `0x039B`, and `0x03C0`.
Five use diagnostic codecs under this owner; `0x039B` reuses SPEC-017's exact
item-record parser because both opcodes share native `ReceiveSingleItem` and
`AddItems(single=true)`. Eight initial endpoint/body candidates yielded five
routed rows. Three registered shared-handler/stub rows have bounded
`ReviewedCatalogOnly` dispositions without body or empty-layout claims. All 65
former provisional catalog rows now have bounded reviewed dispositions; all 68
codec-free rows remain unimplemented and catalog direction claims are retained.
SPEC-064 remains partial.

Prerequisites: [SPEC-063](SPEC-063-gm-administration-catalog.md). Numeric implementation order still applies.

## Goal

Resolve cataloged cheat/debug/bot/profiling/script/diagnostic data packet definitions for the native build.

## Scope

Own the following 74 world opcode slots, including codec-free reviewed catalog rows.
Encode and decode every independently admitted direction. The C→S/S→C entries
for reviewed catalog-only rows preserve catalog metadata; they are not native
direction or body admissions.

| Opcode | Message / aliases | Direction metadata / evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x000C` | `CMSG_DEBUG_CHANGECELLZONE` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0015` | `SMSG_CHECK_FOR_BOTS` | S→C | native fixed 16-byte opaque field; codec implemented; native suffix/EOF policy unproven |
| `0x0017` | `CMSG_BOT_DETECTED2` | C→S native sender | two raw little-endian u32s; typed codec and synthetic fixture implemented; native suffix/EOF behavior unproven |
| `0x001F` | `CMSG_WEATHER_SPEED_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0024` | `CMSG_CHEAT_SETMONEY` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0025` | `CMSG_LEVEL_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0026` | `CMSG_PET_LEVEL_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0028` | `CMSG_COOLDOWN_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0029` | `CMSG_USE_SKILL_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x002E` | `CMSG_DEBUG_AISTATE` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x002F` | `SMSG_DEBUG_AISTATE` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0030` | `CMSG_DISABLE_PVP_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x00F8` | `CMSG_TRIGGER_CINEMATIC_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0126` | `CMSG_SET_FACTION_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0140` | `CMSG_DEBUG_PASSIVE_AURA` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x01D8` | `CMSG_SET_SKILL_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x01E1` | `SMSG_COOLDOWN_CHEAT` | S→C native receiver | one full raw GUID; typed codec and synthetic fixture implemented; native suffix/EOF behavior unproven |
| `0x021D` | `CMSG_SET_STAT_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0221` | `CMSG_XP_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0223` | `CMSG_CHARACTER_POINT_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0227` | `CMSG_SERVER_COMMAND` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x024D` | `SMSG_DEBUGAURAPROC` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x026C` | `CMSG_PLAYER_AI_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0281` | `CMSG_RESET_FACTION_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0287` | `CMSG_SET_DURABILITY_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0288` | `CMSG_SET_PVP_RANK_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0289` | `CMSG_ADD_PVP_MEDAL_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x028A` | `CMSG_DEL_PVP_MEDAL_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0294` | `CMSG_TEST_DROP_RATE` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0295` | `SMSG_TEST_DROP_RATE_RESULT` | S→C native receiver | raw NUL-terminated bytes, max 0x400 wire bytes including terminator; typed codec and synthetic fixture implemented; native suffix/EOF behavior unproven |
| `0x02B2` | `CMSG_SERVER_BROADCAST` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x02B5` | `CMSG_RUN_SCRIPT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x02B6` | `SMSG_SCRIPT_MESSAGE` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0315` | `CMSG_DEBUG_ACTIONS_START` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0316` | `CMSG_DEBUG_ACTIONS_STOP` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0323` | `CMSG_LUA_USAGE` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x032C` | `CMSG_IGNORE_KNOCKBACK_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x037B` | `CMSG_CHEAT_SET_HONOR_CURRENCY` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x037C` | `CMSG_CHEAT_SET_ARENA_CURRENCY` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0387` | `CMSG_MAELSTROM_INVALIDATE_CACHE` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0395` | `CMSG_MAELSTROM_GM_SENT_MAIL` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0399` | `CMSG_ACTIVE_PVP_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x039A` | `CMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x039B` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` | S→C native receiver | same `ReceiveSingleItem`/`AddItems(single=true)` parser as `0x0058`; typed route reuses SPEC-017 item codec and exact fixture |
| `0x039C` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE_WRITE_FILE` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x03A8` | `CMSG_IGNORE_REQUIREMENTS_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x03A9` | `SMSG_IGNORE_REQUIREMENTS_CHEAT` | S→C handler registration | Generic `Packet_Group_9` switch has no matching case and returns 0; bounded reviewed catalog-only, no body/empty-layout claim |
| `0x03C0` | `CMSG_BOT_DETECTED` | C→S native sender | three raw octets + 20 raw bytes; typed codec and synthetic fixture implemented; digest semantics and native suffix/EOF behavior unproven |
| `0x03C2` | `CMSG_CHEAT_PLAYER_LOGIN` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x03C3` | `CMSG_CHEAT_PLAYER_LOOKUP` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x03C4` | `SMSG_CHEAT_PLAYER_LOOKUP` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x03D8` | `CMSG_DEBUG_LIST_TARGETS` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x03D9` | `SMSG_DEBUG_LIST_TARGETS` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0400` | `CMSG_MAELSTROM_RENAME_GUILD` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0405` | `CMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0406` | `SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | S→C handler registration | Generic `Packet_Group_9` switch has no matching case and returns 0; bounded reviewed catalog-only, no body/empty-layout claim |
| `0x041B` | `CMSG_QUERY_SERVER_BUCK_DATA` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x041C` | `CMSG_CLEAR_SERVER_BUCK_DATA` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x041D` | `SMSG_SERVER_BUCK_DATA` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x046E` | `CMSG_COMPLETE_ACHIEVEMENT_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0470` | `CMSG_SET_CRITERIA_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0472` | `CMSG_UNITANIMTIER_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x047E` | `CMSG_FORCE_SAY_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x048B` | `CMSG_DUMP_OBJECTS` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x048C` | `SMSG_DUMP_OBJECTS_DATA` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x0497` | `CMSG_FLOOD_GRACE_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04A3` | `SMSG_SERVER_BUCK_DATA_START` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04C9` | `CMSG_PROFILEDATA_REQUEST` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04CA` | `SMSG_PROFILEDATA_RESPONSE` | S→C catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04CB` | `CMSG_START_BATTLEFIELD_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04CC` | `CMSG_END_BATTLEFIELD_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04DD` | `CMSG_SET_PAID_SERVICE_CHEAT` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04FB` | `CMSG_DEBUG_SERVER_GEO` | C→S catalog claim; bounded ReviewedCatalogOnly | no admitted body; codec-free; no empty-layout claim; see row audit |
| `0x04FC` | `SMSG_DEBUG_SERVER_GEO` | S→C stub registration | Handler returns 1 without datastore reads; bounded reviewed catalog-only, not an empty-body claim |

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

## Bounded catalog-only dispositions

All 65 previously provisional SPEC-064 catalog rows now have bounded
`ReviewedCatalogOnly` dispositions. Together with the three registered
handler/stub rows already reviewed (`0x03A9`, `0x0406`, `0x04FC`), all 68
codec-free SPEC-064 rows retain their catalog direction metadata and have
row-specific source notes in the [SPEC-068 review crosswalk](../../tests/fixtures/spec_068/catalog-row-review.tsv).
These dispositions admit no body, empty layout, native traffic absence, or
universal-absence claim. Reopen any row if concrete sender, receiver, body, or
writer evidence appears.

Five source-evidenced rows have codecs under canonical owner
`src/world/messages/diagnostic/`: `0x0015` (fixed 16 raw bytes), `0x0017` (two
raw little-endian u32s), `0x01E1` (full GUID), `0x0295` (bounded raw C string),
and `0x03C0` (three raw octets plus 20 raw bytes). `0x039B` routes through the
SPEC-017 item-record codec based on the shared native parser. Synthetic fixtures
and public codec/dispatch tests cover exact bytes, lengths, bounds, malformed
input, and arbitrary inputs. Local strict complete-body rejection is not a
native suffix/EOF claim. See the [SPEC-064 evidence dossier](../../tests/fixtures/spec_064/README.md).

The six source-evidenced routes and 68 bounded codec-free dispositions complete
this owner’s catalog-row disposition pass, not SPEC-064 compatibility or
universal protocol coverage. Continue implementation only from new
source-backed findings; do not infer layouts or claim full coverage from round
trips, source enum presence, or opaque forwarding.
