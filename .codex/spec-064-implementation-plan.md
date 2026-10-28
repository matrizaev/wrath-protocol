# SPEC-064 implementation plan — Cheat, debug and profiling catalog families

Source: [SPEC-064](../specs/SPEC-064-cheat-debug-and-profiling-catalog.md).
Apply [implementation contract](IMPLEMENTATION-CONTRACT.md), especially
thiserror 2.x, numeric order, no speculative helpers, and evidence readiness.

## Bounded owner follow-up: `0x0015 SMSG_CHECK_FOR_BOTS`

This plan revision is limited to the explicitly user-authorized, out-of-order
SPEC-064 owner follow-up for `0x0015`. The user approved this revised plan;
implementation is complete. Canonical ownership stays with SPEC-064. This
follow-up does not complete SPEC-064, resolve its other catalog rows, or modify
SPEC-068's dispatch implementation.

### Frozen wire/evidence contract

- Direction: server-to-client; opcode `0x0015`.
- Body: exactly one fixed `[u8; 16]` field. Preserve all bytes; do not interpret
  integer endianness or validate token contents.
- Complete-body API: decode exactly 16 bytes; reject shorter input as truncated
  and longer input as trailing bytes under shared codec policy. This strict
  boundary is local API policy, not a native EOF claim.
- Native build-12340 handler `0x006B9670` calls `CDataStore::GetArray`
  (`0x0047B560`) for 16 bytes, then compares read position against datastore
  size. If read position exceeds size, control branches to common exit and
  returns `1`; do not describe that branch as a native rejection. The handler
  does not compare read position for equality with size. Native short-input,
  suffix, and packet-boundary policy remain unproven.
- Registration at `0x006B995D–0x006B9964` maps opcode `0x0015` to this active
  client handler. Native image identity and exact pinned source revisions are
  recorded in `tests/fixtures/spec_064/README.md`.
- wowdecomp corroborates the 16-byte array/read. Pinned AzerothCore has catalog
  metadata only (`STATUS_NEVER`, no writer); pinned wow_messages has no matching
  declaration/codec. These lower-priority gaps do not override native evidence.
- Independent literal `S064-0015-SC-RAW-16` is
  `10 32 54 76 98 BA DC FE 01 23 45 67 89 AB CD EF`; synthetic, not captured.

### Bounded implementation and acceptance

- Add public `SmsgCheckForBots` codec under canonical
  `src/world/messages/diagnostic/` with fixed-array storage, `OPCODE`,
  `decode_body`, `encode_body`, and `encoded_body_len`. Reuse shared reader,
  writer, and typed codec errors; add no dependency or feature-local byte engine.
- Update only `0x0015` catalog codec status to implemented. Keep all other rows
  unchanged. Do not add SPEC-068's global typed dispatch here.
- Add public-codec tests in `tests/spec_064.rs`: independent exact read/write
  fixture and length; every strict prefix; one-byte trailing input; arbitrary
  input no-panic/property coverage. Check direction and resolver availability.
- Update `tests/fixtures/spec_064/README.md` and the `0x0015` coverage/fixture
  status from observed implementation results. Correct native overrun wording;
  retain suffix/EOF limitation. Preserve other in-progress work and do not edit
  SPEC-068 as part of this owner follow-up.
- Focused check: `cargo test --test spec_064`; completion requires the direct
  format, Clippy, and all-features test commands plus `make check` from
  `AGENTS.md`. No capture or fuzz assurance may be claimed.

Stop and return to planning if reviewed source or implementation contradicts
this fixed-width contract. Plan approval authorized only this bounded follow-up;
it does not imply SPEC-064 or full protocol coverage is complete.

### Implementation result

- Implemented `SmsgCheckForBots` at `src/world/messages/diagnostic/` with fixed
  `[u8; 16]` storage and exact complete-body decode/encode/length APIs.
- Marked only catalog slot `0x0015` implemented. SPEC-068 dispatch remains
  separate and unchanged by this owner implementation.
- Added the independent synthetic fixture and public tests for exact bytes,
  strict prefixes, trailing bytes, arbitrary input, and resolver behavior.
- Updated the SPEC-064 evidence dossier and coverage/fixture records. Native
  short-input, suffix, and EOF policy remain unproven; no capture or fuzz
  assurance is claimed.
- Verification passed: `cargo test --test spec_064`, architecture tests,
  `cargo +nightly fmt --all --check`, warning-denied Clippy,
  `cargo test --all-features`, and `make check`.

## 1. Entry conditions and scope

Complete SPEC-001 through SPEC-063 first. Explicit spec prerequisites: [SPEC-063](../specs/SPEC-063-gm-administration-catalog.md). Numeric implementation order still applies.

Resolve cataloged cheat/debug/bot/profiling/script/diagnostic data packet definitions for the native build.

| Opcode | Canonical name / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x000C` | `CMSG_DEBUG_CHANGECELLZONE` | C→S | catalog-only |
| `0x0015` | `SMSG_CHECK_FOR_BOTS` | S→C | native fixed 16-byte opaque field; codec implemented; suffix/EOF policy unproven |
| `0x0017` | `CMSG_BOT_DETECTED2` | C→S | catalog-only |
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
| `0x01E1` | `SMSG_COOLDOWN_CHEAT` | S→C | catalog-only |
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
| `0x0295` | `SMSG_TEST_DROP_RATE_RESULT` | S→C | catalog-only |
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
| `0x039B` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` | S→C | catalog-only |
| `0x039C` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE_WRITE_FILE` | S→C | catalog-only |
| `0x03A8` | `CMSG_IGNORE_REQUIREMENTS_CHEAT` | C→S | catalog-only |
| `0x03A9` | `SMSG_IGNORE_REQUIREMENTS_CHEAT` | S→C | catalog-only |
| `0x03C0` | `CMSG_BOT_DETECTED` | C→S | catalog-only |
| `0x03C2` | `CMSG_CHEAT_PLAYER_LOGIN` | C→S | catalog-only |
| `0x03C3` | `CMSG_CHEAT_PLAYER_LOOKUP` | C→S | catalog-only |
| `0x03C4` | `SMSG_CHEAT_PLAYER_LOOKUP` | S→C | catalog-only |
| `0x03D8` | `CMSG_DEBUG_LIST_TARGETS` | C→S | catalog-only |
| `0x03D9` | `SMSG_DEBUG_LIST_TARGETS` | S→C | catalog-only |
| `0x0400` | `CMSG_MAELSTROM_RENAME_GUILD` | C→S | catalog-only |
| `0x0405` | `CMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | C→S | catalog-only |
| `0x0406` | `SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | S→C | catalog-only |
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
| `0x04FC` | `SMSG_DEBUG_SERVER_GEO` | S→C | catalog-only |

## 2. Exact file/API ownership

- Owning facade: `src/world/messages/diagnostic/mod.rs`. Add missing parent directory `mod.rs`
  declarations/re-exports only when exercised; preserve canonical six roots.
- Owning errors: `src/world/messages/diagnostic/error/mod.rs`, re-exported by facade;
  `DiagnosticError` derives `Debug, thiserror::Error`, is non-exhaustive, and
  preserves safe sources/context. Extend an existing owning error instead of duplicating it.
- Planned named facade values: `DiagnosticError`.
- Public integration tests: `tests/spec_064.rs`; ordinary native messages use
  complete body/packet APIs, immutable validated data, derived counts and exact
  size methods from the common contract. Compressed/contextual forms use its explicit exception.
- Reuse `codec::{ReadError, WriteError}` and private reader/writer; add only
  actually called primitive operations, not a feature-local cursor.
- No new dependency by default. `thiserror = "2"` was introduced with
  SPEC-001; any first true bitflags dependency requires exact manifest-guard
  review, preserves unknown required bits, and has an actual current user.

## 3. Feature implementation sequence

1. Keep all seventy-four assigned diagnostic/cheat/profile/bot/script/geometry rows individually accounted. No zero-body batch, guess from names, broad STATUS_NEVER exclusion or blanket raw wrapper.
2. Evidence owner supplies direction, native applicability, scalar/count/string and selected reply tables for each admitted row, including multi-record profiling/geometry output; otherwise supplies reviewed non-wire proof.
3. Implement concrete native packet modules and thiserror DiagnosticError only after those tables exist. Errors retain raw selectors/lengths/count overflow and safe sources without executing scripts or exposing server diagnostics.
4. Validate payload feasibility before allocation/iteration; use reviewed compression/crypto boundary only if actual native bytes establish such an envelope. No bot detection or game mutation logic.
5. Tests cover each admitted multi-record reply, independent bytes/direction, terminator/count/selector failures and excluded metadata/dispatch cases. Any split into additional numbered work needs explicit roadmap approval first.

## 4. Error and test execution contract

Use `DiagnosticError` for the implemented owning failures above. Add transparent
shared read/write variants only when actually returned; retain safe contextual
sources using `#[source]`. Unsupported layout retains the raw selector/bits;
allocation failure differs from impossible native count/length. Do not collapse
errors to strings, leak proofs/keys, suppress lints, or introduce placeholder variants.

For every admitted direction and branch: independent literal READ and separately
constructed WRITE expectations, exact LENGTH, every strict PREFIX, forbidden
TRAIL, unknown-value/bit behavior and count/length BOUNDARY/max-plus-one.
Selected masks need independent bits and combinations; lists need unequal
multiple elements. Variable tails/sentinel streams may have shorter valid
boundaries: classify those prefixes from the frozen contract rather than
asserting every strict prefix must fail. Source fixtures are not independent
local fixtures or native captures. Public tests must not inspect private cursors.

## 5. Evidence handoff and unresolved gates

**Planning/evidence owner, not codec implementer, must close this gate:**

Seventy-three other rows lack matching native layouts or final non-wire dispositions. The admitted S→C `0x0015` row has an implemented fixed 16-byte codec; its evidence dossier and synthetic fixture record the contract. Native suffix/EOF policy remains unproven.

Exact catalog/direction blockers from owning spec:

- `0x000C` `CMSG_DEBUG_CHANGECELLZONE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0017` `CMSG_BOT_DETECTED2` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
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
- `0x01E1` `SMSG_COOLDOWN_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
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
- `0x0295` `SMSG_TEST_DROP_RATE_RESULT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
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
- `0x039B` `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x039C` `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE_WRITE_FILE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A8` `CMSG_IGNORE_REQUIREMENTS_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A9` `SMSG_IGNORE_REQUIREMENTS_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03C0` `CMSG_BOT_DETECTED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03C2` `CMSG_CHEAT_PLAYER_LOGIN` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03C3` `CMSG_CHEAT_PLAYER_LOOKUP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03C4` `SMSG_CHEAT_PLAYER_LOOKUP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03D8` `CMSG_DEBUG_LIST_TARGETS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03D9` `SMSG_DEBUG_LIST_TARGETS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0400` `CMSG_MAELSTROM_RENAME_GUILD` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0405` `CMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0406` `SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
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
- `0x04FC` `SMSG_DEBUG_SERVER_GEO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Complete per-message two-source field/branch/helper review is not certified
by this plan. Supply frozen field offsets/widths/endian, exact read/write/size
symbols at pinned revisions, source differences/rationale, native direction
and applicability, and literal fixtures before marking any pending row ready.
A missing handler or source test does not prove native absence or empty body.

Owning spec source-entry locators (review candidates, not completed findings):

- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Use published wow_srp 0.7.0 APIs.
Reviewed [known-oracle corrections](../specs/KNOWN-ORACLE-BUGS.md) override
faulty candidates; [evidence blockers](EVIDENCE-BLOCKERS.md) track handoff rules.

## 6. Per-message implementation worksheets

No candidate payload declarations owned here. §3 fixes the infrastructure
algorithm/API or the catalog-only admission work. No fabricated packet files.

### Resolved native row with implemented codec: `0x0015 SMSG_CHECK_FOR_BOTS`

Canonical owner SPEC-064 admits this S→C message as one fixed 16-byte opaque
field. Its `SmsgCheckForBots` codec is implemented at
`src/world/messages/diagnostic/`; complete-body decoding uses exact 16-byte
input under the shared API contract. Independent synthetic fixture
`S064-0015-SC-RAW-16` and public tests are in `tests/fixtures/spec_064/` and
`tests/spec_064.rs`. Native code does not establish short-input, suffix, or EOF
policy; do not classify this active handler as catalog-only.

### Rows with no candidate payload worksheet

These have no approved Rust type, constructor, length formula or byte fixture.
Supply a complete reviewed row before creating its production file; otherwise
the feature cannot complete. Planned filenames follow native snake_case only
after admission. Keep catalog entries visible throughout.

| Opcode | Native name | AzerothCore body-use leads |
| --- | --- | --- |
| `0x000C` | `CMSG_DEBUG_CHANGECELLZONE` | none found in game sources; research required |
| `0x0017` | `CMSG_BOT_DETECTED2` | none found in game sources; research required |
| `0x001F` | `CMSG_WEATHER_SPEED_CHEAT` | none found in game sources; research required |
| `0x0024` | `CMSG_CHEAT_SETMONEY` | none found in game sources; research required |
| `0x0025` | `CMSG_LEVEL_CHEAT` | none found in game sources; research required |
| `0x0026` | `CMSG_PET_LEVEL_CHEAT` | none found in game sources; research required |
| `0x0028` | `CMSG_COOLDOWN_CHEAT` | none found in game sources; research required |
| `0x0029` | `CMSG_USE_SKILL_CHEAT` | none found in game sources; research required |
| `0x002E` | `CMSG_DEBUG_AISTATE` | none found in game sources; research required |
| `0x002F` | `SMSG_DEBUG_AISTATE` | none found in game sources; research required |
| `0x0030` | `CMSG_DISABLE_PVP_CHEAT` | none found in game sources; research required |
| `0x00F8` | `CMSG_TRIGGER_CINEMATIC_CHEAT` | none found in game sources; research required |
| `0x0126` | `CMSG_SET_FACTION_CHEAT` | none found in game sources; research required |
| `0x0140` | `CMSG_DEBUG_PASSIVE_AURA` | none found in game sources; research required |
| `0x01D8` | `CMSG_SET_SKILL_CHEAT` | none found in game sources; research required |
| `0x01E1` | `SMSG_COOLDOWN_CHEAT` | none found in game sources; research required |
| `0x021D` | `CMSG_SET_STAT_CHEAT` | none found in game sources; research required |
| `0x0221` | `CMSG_XP_CHEAT` | none found in game sources; research required |
| `0x0223` | `CMSG_CHARACTER_POINT_CHEAT` | none found in game sources; research required |
| `0x0227` | `CMSG_SERVER_COMMAND` | none found in game sources; research required |
| `0x024D` | `SMSG_DEBUGAURAPROC` | none found in game sources; research required |
| `0x026C` | `CMSG_PLAYER_AI_CHEAT` | none found in game sources; research required |
| `0x0281` | `CMSG_RESET_FACTION_CHEAT` | none found in game sources; research required |
| `0x0287` | `CMSG_SET_DURABILITY_CHEAT` | none found in game sources; research required |
| `0x0288` | `CMSG_SET_PVP_RANK_CHEAT` | none found in game sources; research required |
| `0x0289` | `CMSG_ADD_PVP_MEDAL_CHEAT` | none found in game sources; research required |
| `0x028A` | `CMSG_DEL_PVP_MEDAL_CHEAT` | none found in game sources; research required |
| `0x0294` | `CMSG_TEST_DROP_RATE` | none found in game sources; research required |
| `0x0295` | `SMSG_TEST_DROP_RATE_RESULT` | none found in game sources; research required |
| `0x02B2` | `CMSG_SERVER_BROADCAST` | none found in game sources; research required |
| `0x02B5` | `CMSG_RUN_SCRIPT` | none found in game sources; research required |
| `0x02B6` | `SMSG_SCRIPT_MESSAGE` | none found in game sources; research required |
| `0x0315` | `CMSG_DEBUG_ACTIONS_START` | none found in game sources; research required |
| `0x0316` | `CMSG_DEBUG_ACTIONS_STOP` | none found in game sources; research required |
| `0x0323` | `CMSG_LUA_USAGE` | none found in game sources; research required |
| `0x032C` | `CMSG_IGNORE_KNOCKBACK_CHEAT` | none found in game sources; research required |
| `0x037B` | `CMSG_CHEAT_SET_HONOR_CURRENCY` | none found in game sources; research required |
| `0x037C` | `CMSG_CHEAT_SET_ARENA_CURRENCY` | none found in game sources; research required |
| `0x0387` | `CMSG_MAELSTROM_INVALIDATE_CACHE` | none found in game sources; research required |
| `0x0395` | `CMSG_MAELSTROM_GM_SENT_MAIL` | none found in game sources; research required |
| `0x0399` | `CMSG_ACTIVE_PVP_CHEAT` | none found in game sources; research required |
| `0x039A` | `CMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY` | none found in game sources; research required |
| `0x039B` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` | none found in game sources; research required |
| `0x039C` | `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE_WRITE_FILE` | none found in game sources; research required |
| `0x03A8` | `CMSG_IGNORE_REQUIREMENTS_CHEAT` | none found in game sources; research required |
| `0x03A9` | `SMSG_IGNORE_REQUIREMENTS_CHEAT` | none found in game sources; research required |
| `0x03C0` | `CMSG_BOT_DETECTED` | none found in game sources; research required |
| `0x03C2` | `CMSG_CHEAT_PLAYER_LOGIN` | none found in game sources; research required |
| `0x03C3` | `CMSG_CHEAT_PLAYER_LOOKUP` | none found in game sources; research required |
| `0x03C4` | `SMSG_CHEAT_PLAYER_LOOKUP` | none found in game sources; research required |
| `0x03D8` | `CMSG_DEBUG_LIST_TARGETS` | none found in game sources; research required |
| `0x03D9` | `SMSG_DEBUG_LIST_TARGETS` | none found in game sources; research required |
| `0x0400` | `CMSG_MAELSTROM_RENAME_GUILD` | none found in game sources; research required |
| `0x0405` | `CMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | none found in game sources; research required |
| `0x0406` | `SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | none found in game sources; research required |
| `0x041B` | `CMSG_QUERY_SERVER_BUCK_DATA` | none found in game sources; research required |
| `0x041C` | `CMSG_CLEAR_SERVER_BUCK_DATA` | none found in game sources; research required |
| `0x041D` | `SMSG_SERVER_BUCK_DATA` | none found in game sources; research required |
| `0x046E` | `CMSG_COMPLETE_ACHIEVEMENT_CHEAT` | none found in game sources; research required |
| `0x0470` | `CMSG_SET_CRITERIA_CHEAT` | none found in game sources; research required |
| `0x0472` | `CMSG_UNITANIMTIER_CHEAT` | none found in game sources; research required |
| `0x047E` | `CMSG_FORCE_SAY_CHEAT` | none found in game sources; research required |
| `0x048B` | `CMSG_DUMP_OBJECTS` | none found in game sources; research required |
| `0x048C` | `SMSG_DUMP_OBJECTS_DATA` | none found in game sources; research required |
| `0x0497` | `CMSG_FLOOD_GRACE_CHEAT` | none found in game sources; research required |
| `0x04A3` | `SMSG_SERVER_BUCK_DATA_START` | none found in game sources; research required |
| `0x04C9` | `CMSG_PROFILEDATA_REQUEST` | none found in game sources; research required |
| `0x04CA` | `SMSG_PROFILEDATA_RESPONSE` | none found in game sources; research required |
| `0x04CB` | `CMSG_START_BATTLEFIELD_CHEAT` | none found in game sources; research required |
| `0x04CC` | `CMSG_END_BATTLEFIELD_CHEAT` | none found in game sources; research required |
| `0x04DD` | `CMSG_SET_PAID_SERVICE_CHEAT` | none found in game sources; research required |
| `0x04FB` | `CMSG_DEBUG_SERVER_GEO` | none found in game sources; research required |
| `0x04FC` | `SMSG_DEBUG_SERVER_GEO` | none found in game sources; research required |

## 7. Completion, documentation and stop conditions

Stop and return the row to planning for any unresolved layout/direction/native
applicability, unavailable public dependency API or contradictory fixture. Do
not resolve uncertainty by weakening validation, borrowing another build,
implementing a later spec or marking opaque data complete.

```sh
cargo test --test spec_064
cargo test --test architecture --test target
make check
```

Update owning spec evidence and actual fixture IDs, coverage status/catalog
codec status, bug regressions and bootstrap availability/counts. Move only the
completed active spec to `specs/implemented/`; update links in specs and plans.
No commits, consumer changes, source generator or reference checkout changes.
