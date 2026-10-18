# SPEC-031: Auras, cooldowns and spell state

Status: implemented and archived. SPEC-031 owns 49 build-12340 world-opcode
slots: 39 admitted body codecs/directions and 10 reviewed catalog-only/nonblocking
rows. No unresolved row blocks this spec.

Prerequisites: [SPEC-030](SPEC-030-spell-casting-and-targets.md).
Next numeric feature: [SPEC-032](../SPEC-032-combat-spell-and-threat-logs.md).

## Scope and disposition

All codecs own complete message bodies only. They do not own opcode framing,
header crypto, sockets, sessions or application conversion. `CMSG` rows are
client-to-server and `SMSG` rows server-to-client. Exact per-row body fields,
source/native comparisons, fixture IDs and the catalog-only rationale are in
the [SPEC-031 contract dossier](../../tests/fixtures/spec_031/contracts.md).
`COVERAGE.md` remains the authoritative per-opcode status ledger.

| Opcode | Message | Direction | Disposition |
| --- | --- | --- | --- |
| `0x0010` | `CMSG_LEARN_SPELL` | C→S | reviewed catalog-only/nonblocking |
| `0x012D` | `CMSG_NEW_SPELL_SLOT` | C→S | reviewed catalog-only/nonblocking |
| `0x0134` | `SMSG_SPELL_COOLDOWN` | S→C | codec |
| `0x0135` | `SMSG_COOLDOWN_EVENT` | S→C | codec |
| `0x0136` | `CMSG_CANCEL_AURA` | C→S | codec |
| `0x014F` | `SMSG_SPELLBREAKLOG` | S→C | codec; native-only contract |
| `0x0152` | `SMSG_BREAK_TARGET` | S→C | codec |
| `0x01C8` | `SMSG_FISH_NOT_HOOKED` | S→C | codec |
| `0x01C9` | `SMSG_FISH_ESCAPED` | S→C | codec |
| `0x01D1` | `SMSG_AURACASTLOG` | S→C | reviewed catalog-only/nonblocking |
| `0x01D9` | `SMSG_START_MIRROR_TIMER` | S→C | codec |
| `0x01DA` | `SMSG_PAUSE_MIRROR_TIMER` | S→C | codec |
| `0x01DB` | `SMSG_STOP_MIRROR_TIMER` | S→C | codec |
| `0x01DE` | `SMSG_CLEAR_COOLDOWN` | S→C | codec |
| `0x01F3` | `SMSG_PLAY_SPELL_VISUAL` | S→C | codec |
| `0x01F7` | `SMSG_PLAY_SPELL_IMPACT` | S→C | codec |
| `0x020D` | `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` | S→C | codec; source-intended empty body, native receiver reads no fields |
| `0x0266` | `SMSG_SET_FLAT_SPELL_MODIFIER` | S→C | codec |
| `0x0267` | `SMSG_SET_PCT_SPELL_MODIFIER` | S→C | codec |
| `0x026D` | `CMSG_CANCEL_AUTO_REPEAT_SPELL` | C→S | codec |
| `0x027A` | `CMSG_FAR_SIGHT` | C→S | codec |
| `0x029B` | `CMSG_CANCEL_GROWTH_AURA` | C→S | codec |
| `0x029C` | `SMSG_CANCEL_AUTO_REPEAT` | S→C | codec |
| `0x02AB` | `SMSG_SUMMON_REQUEST` | S→C | codec |
| `0x02AC` | `CMSG_SUMMON_RESPONSE` | C→S | codec |
| `0x02B4` | `SMSG_FEIGN_DEATH_RESISTED` | S→C | codec |
| `0x02BC` | `SMSG_PLAYER_SKINNED` | S→C | codec |
| `0x0379` | `CMSG_CANCEL_TEMP_ENCHANTMENT` | C→S | codec |
| `0x039D` | `SMSG_UPDATE_COMBO_POINTS` | S→C | codec |
| `0x03A3` | `SMSG_INIT_EXTRA_AURA_INFO_OBSOLETE` | S→C | reviewed catalog-only/nonblocking |
| `0x03A4` | `SMSG_SET_EXTRA_AURA_INFO_OBSOLETE` | S→C | reviewed catalog-only/nonblocking |
| `0x03A5` | `SMSG_SET_EXTRA_AURA_INFO_NEED_UPDATE_OBSOLETE` | S→C | reviewed catalog-only/nonblocking |
| `0x03A6` | `SMSG_CLEAR_EXTRA_AURA_INFO_OBSOLETE` | S→C | reviewed catalog-only/nonblocking |
| `0x03BF` | `SMSG_CLEAR_TARGET` | S→C | codec |
| `0x0401` | `CMSG_GET_MIRRORIMAGE_DATA` | C→S | codec |
| `0x0402` | `SMSG_MIRRORIMAGE_DATA` | S→C | codec |
| `0x0413` | `SMSG_TOTEM_CREATED` | S→C | codec |
| `0x0414` | `CMSG_TOTEM_DESTROYED` | C→S | codec |
| `0x0416` | `CMSG_NO_SPELL_VARIANCE` | C→S | reviewed catalog-only/nonblocking |
| `0x0458` | `CMSG_SET_RUNE_COUNT` | C→S | reviewed catalog-only/nonblocking |
| `0x0459` | `CMSG_SET_RUNE_COOLDOWN` | C→S | reviewed catalog-only/nonblocking |
| `0x047F` | `SMSG_HEALTH_UPDATE` | S→C | codec; native-only contract |
| `0x0480` | `SMSG_POWER_UPDATE` | S→C | codec |
| `0x0486` | `SMSG_CONVERT_RUNE` | S→C | codec |
| `0x0487` | `SMSG_RESYNC_RUNES` | S→C | codec |
| `0x0488` | `SMSG_ADD_RUNE_POWER` | S→C | codec |
| `0x0491` | `SMSG_MODIFY_COOLDOWN` | S→C | codec |
| `0x0495` | `SMSG_AURA_UPDATE_ALL` | S→C | codec; native/AzerothCore correction |
| `0x0496` | `SMSG_AURA_UPDATE` | S→C | codec |

## Wire contract

Native build-12340 evidence controls over conflicting references. When native
code does not establish a detail, matching exercised AzerothCore code controls
over pinned wow_messages declarations. Exact revisions, handlers, readers,
writers, remaining evidence limits, and field tables are recorded per row in the
[dossier](../../tests/fixtures/spec_031/contracts.md).

- `SMSG_SPELL_COOLDOWN` is full `u64` GUID + raw `u8` flags + zero or more
  `(u32 spell, u32 cooldown)` records through body end. Remainder must divide
  into complete 8-byte records. No application count cap.
- `SMSG_AURA_UPDATE_ALL` is packed unit GUID + records through body end, with no
  record count. A removal is slot `u8` plus spell ID `u32` zero. Active records
  carry nonzero spell ID, raw flags/level/stack, packed caster iff flag `0x08`
  is clear, and duration/time `u32`s iff flag `0x20` is set. `SMSG_AURA_UPDATE`
  carries exactly one same-shape record. Preserve unknown and coexisting bits.
- `SMSG_SPELLBREAKLOG` uses the native-only count-bounded layout: two packed
  GUIDs, raw `u32`/`u8` prefix, `u32` count, then count `(u32,u8)` entries.
  Neutral field names avoid unsupported semantic claims.
- `SMSG_HEALTH_UPDATE` is native-only packed GUID plus `u32` health. Rune
  resync is `u32` count plus two-byte records; spell-break/rune declared counts
  are checked against remaining bytes before allocation or iteration.
- All other field widths, full/packed GUID choices, conditionals, empty bodies,
  and fixed sizes are specified in the dossier. For `0x020D`, the native receiver
  consumes no fields. AzerothCore's commented `Player::CreateViewpoint` path
  constructs `WorldPacket(opcode, 0)` and immediately comments a send without
  appending bytes. The constructor argument is reserve capacity, not wire length;
  `ByteBuffer` initializes its write cursor to zero. This establishes an
  intended empty-body source shape, not an exercised send. Native dispatch does
  not verify full body consumption, so native suffix acceptance remains unknown.
  The codec rejects suffixes under the crate's complete-body contract; that is
  not a claim about native EOF behavior. Variable remainder decoders accept
  every complete additional record defined by their body contract.
- Preserve raw spell/power/area IDs, slot/selector bytes, boolean-like bytes,
  flag bits and signed/unsigned word representations when they do not select an
  invalid structure. Do not apply gameplay eligibility, content-catalog,
  authorization or cooldown policy.
- Mirror-timer start carries a 32-bit scale. wow_messages types it as `u32`,
  while AzerothCore writes `int32`; native confirms same four wire bytes but
  not signed arithmetic. API uses `i32` per AzerothCore; wire bit pattern stays
  lossless.
- `ORACLE-031-AURA-UPDATE` corrects wow_messages' inverted caster selector and
  missing removal branch. Native `AuraData__Unpack` and AzerothCore agree on
  caster-present when `0x08` is clear and on zero-spell removal records.

Catalog-only dispositions are bounded to build 12340. `0x0010` and `0x012D`
have no admitted body declaration or applicable native endpoint; `0x0010`'s
160 function-correlated send candidates are individually resolved in the
[native audit](../../tests/fixtures/spec_031/native-0010-send-audit.md). AC marks
both `Handle_NULL`/`STATUS_NEVER`. `0x01D1` has no applicable declaration or endpoint;
its numeric native hit is a UI event argument, not a transport send. `0x03A3`
has no matching declaration; `0x03A4`–`0x03A6` declarations are explicitly
versioned 2.4.3, not Wrath. `0x0416`, `0x0458` and `0x0459` have no applicable
body declaration or native endpoint and AC routes them to `Handle_NULL`. These
are reviewed catalog dispositions, not guessed empty-body codecs.

## API and implementation

Canonical owner is `src/world/messages/spell_state/`; each message codec is a
separate module and is re-exported from its `mod.rs`. Shared checked `Reader`,
`Writer`, `ReadError`, `WriteError` and typed `SpellStateError` are reused.
Messages own their body data; counts derive from vectors where required. Every
client-originated `CMSG` exposes a `u32` `OPCODE`; every server-originated
`SMSG` exposes a `u16` `OPCODE`. Nonempty message values use `try_new` returning
`Result<Self, SpellStateError>`; empty messages use `new()`. Constructors return
errors when they establish count or conditional-field invariants; constructors
with fully raw or otherwise already-valid fields preserve those values without
additional rejection. Every message's `encoded_body_len` returns
`Result<usize, SpellStateError>`: fixed layouts return their exact constant,
while variable sizes use checked arithmetic. Encoders additionally report
capacity/write failures. No new dependency, generator, world framing, crypto or
application model was added.

Decoders validate all untrusted fields at the body boundary, check count/length
feasibility before reserve/iteration, and reject trailing bytes. Encoders prepare
checked lengths/capacity before output and return owned complete vectors; no
partial output escapes. Length, offset, count and size arithmetic uses checked
operations and fallible reservation. Errors preserve typed truncation, invalid
conditional records, allocation failures and length overflow.

## Fixtures and tests

The [fixture dossier](../../tests/fixtures/spec_031/README.md) indexes 43
independently authored valid synthetic body literals plus a named `0x020D`
trailing-byte rejection literal, using stable `S031-OPCODE-DIRECTION-BRANCH-*`
IDs. Cases include empty/multi-record lists, full and packed GUIDs,
mirror-image data, aura removal/active branches, raw unknown values and all
CMSG/SMSG directions. `tests/spec_031.rs` has 16 public tests: every admitted
codec receives exact-byte, size, round-trip, truncation-prefix and trailing-byte
checks; variable boundaries, count feasibility, aura invariants, raw values and
arbitrary input are covered. Tests
exercise public production codec paths, not private readers or cursor state.

Fuzz infrastructure/targets and a smoke-run command do not exist; no fuzz
assurance is claimed. Static native inspection is not capture evidence and does
not prove EOF policy, hosted CI execution or general client compatibility.

## Completion record

All 49 scope rows are resolved: 39 admitted typed body codecs and 10 reviewed
catalog-only/nonblocking dispositions. Independent bytes, source comparisons,
native evidence, field decisions and limitations are recorded in the linked
dossier. Validation passed locally: `cargo test --test spec_031` (16 tests),
`cargo clippy --test spec_031 -- -D warnings`, `cargo test --test architecture`
(13 tests), and `make check` (nightly format, all-target/all-feature Clippy,
all-feature tests/doctests, warning-denied rustdoc). No fuzz target or smoke
command exists; no fuzz or hosted-CI assurance is claimed. Independent review
remains pending.
