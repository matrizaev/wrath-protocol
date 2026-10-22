# SPEC-015: Character enumeration and character services

Status: implemented and archived.

**Planning/evidence status:** per-message two-source/native review is complete.
Three reviewed catalog-only/nonblocking rows stay in catalog metadata but are
excluded from codec implementation; remaining 22 admitted rows have per-message
codecs and independent fixtures. Focused acceptance tests and all local quality
gates pass. Hosted CI and fuzz assurance remain unavailable; static/native
source evidence is not a packet capture or interoperability claim.

Prerequisites: [SPEC-009](SPEC-009-wire-primitives-and-bounds.md), [SPEC-010](SPEC-010-world-opcode-catalogs.md), [SPEC-011](SPEC-011-world-framing.md). Numeric implementation order still applies.

## Goal

Cover character-screen requests, results, enumeration records, and appearance/name/race/faction services.

## Scope

Track the following 25 world opcode slots. Implement codecs for admitted wire
messages in every independently evidenced direction. Three rows have reviewed
catalog-only/nonblocking dispositions under [CONTRACT.md](../CONTRACT.md): retain
catalog metadata, but do not implement payload types/codecs or add packet fixtures.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0036` | `CMSG_CHAR_CREATE` | C→S | gt-layout |
| `0x0037` | `CMSG_CHAR_ENUM` | C→S | gt-layout |
| `0x0038` | `CMSG_CHAR_DELETE` | C→S | gt-layout |
| `0x003A` | `SMSG_CHAR_CREATE` | S→C | gt-layout |
| `0x003B` | `SMSG_CHAR_ENUM` | S→C | gt-layout |
| `0x003C` | `SMSG_CHAR_DELETE` | S→C | gt-layout |
| `0x003D` | `CMSG_PLAYER_LOGIN` | C→S | gt-layout |
| `0x0041` | `SMSG_CHARACTER_LOGIN_FAILED` | S→C | gt-layout |
| `0x01E7` | `SMSG_INVALID_PROMOTION_CODE` | native S→C handler | Valid empty body; native/wowdecomp error handler consumes no fields; wowm declares empty; EOF untraced |
| `0x0236` | `SMSG_LOGIN_VERIFY_WORLD` | S→C | gt-layout |
| `0x02C7` | `CMSG_CHAR_RENAME` | C→S | gt-layout |
| `0x02C8` | `SMSG_CHAR_RENAME` | S→C | gt-layout |
| `0x0338` | `SMSG_CHARACTER_PROFILE` | catalog label only; no native client route found | reviewed catalog-only / nonblocking; no body contract admitted |
| `0x0339` | `SMSG_CHARACTER_PROFILE_REALM_CONNECTED` | catalog label only; no native client route found | reviewed catalog-only / nonblocking; no body contract admitted |
| `0x038B` | `SMSG_REALM_SPLIT` | S→C | gt-layout |
| `0x038C` | `CMSG_REALM_SPLIT` | C→S | gt-layout |
| `0x0426` | `CMSG_ALTER_APPEARANCE` | C→S | gt-layout |
| `0x0427` | `SMSG_ENABLE_BARBER_SHOP` | S→C | gt-layout |
| `0x0428` | `SMSG_BARBER_SHOP_RESULT` | S→C | gt-layout |
| `0x0473` | `CMSG_CHAR_CUSTOMIZE` | C→S | gt-layout |
| `0x0474` | `SMSG_CHAR_CUSTOMIZE` | S→C | gt-layout |
| `0x04D9` | `CMSG_CHAR_FACTION_CHANGE` | C→S | gt-layout |
| `0x04DA` | `SMSG_CHAR_FACTION_CHANGE` | S→C | gt-layout |
| `0x04F8` | `CMSG_CHAR_RACE_CHANGE` | C→S | gt-layout |
| `0x050C` | `CMSG_SET_CHARACTER_MODEL` | catalog label only; no native client sender found | reviewed catalog-only / nonblocking; no body contract admitted |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. The declined-name
request/result pair (`0x0419`/`0x041A`) belongs to [SPEC-043](./SPEC-043-social-contacts-and-who.md), not this 25-slot scope. No production reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Character enumeration uses a `u8` record count, full GUIDs, name/appearance/class/race fields, positions/maps, character flags, pet fields, and exactly 23 Wrath equipment records. Check count feasibility against remaining bytes before allocation/iteration; do not adopt the client UI's 10-character display limit as wire validity. Character flags remain masks.
- Creation/delete/rename/customize/race/faction replies have result-dependent payloads. Distinguish absent character data on failure from a valid empty string or zero GUID.
- Equipment records are exactly `display_id:u32, inventory_type:u8, enchantment:u32`; native reader shows no reserved bytes. Preserve record order. Preserve raw race/class/style identifiers where they do not select an unknown layout. Creation's outfit ID is also a raw `u8`, not a required zero constant (ORACLE-015).
- Do not enforce name availability, race/class eligibility, paid-service entitlement, or character-count policy. Retain catalog labels without inventing codecs. A reviewed catalog-only/nonblocking disposition follows the bounded evidence policy in `CONTRACT.md`; it closes implementation scope without asserting that custom servers cannot reuse an opcode.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md) to admitted
wire messages only: literal independent read/write fixtures, exact sizes, all
conditional shapes, truncation, malformed input, unknown-value behavior and
direction checks. The three catalog-only/nonblocking rows remain covered by the
SPEC-010 opcode catalog fixture, not by packet codecs or packet fixtures.

- Freeze empty and two-character enum fixtures with different flags and all equipment slots; check precise record count and length.
- Test every result-tail shape for create/delete/rename/customize and faction/race changes, plus missing name terminators. Declined-name arrays belong to SPEC-043 (`0x0419` request; `0x041A` result).
- Regression: high GUID bytes, character flag combinations, equipment count mismatch, and valid wire appearance values rejected only by application policy.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Additional AzerothCore sources reviewed alongside per-message locators below:

- `src/server/game/Handlers/CharacterHandler.cpp`
- `src/server/game/Server/Packets/CharacterPackets.cpp`

Supplemental TrinityCore check: branch `3.3.5`, commit
`92127cd6252edb96fbfa36540db0eba17d0031fa` (local research checkout at
`.upstream/TrinityCore-3.3.5`). `Opcodes.h:853–854,1321` lists all three names
and IDs; `Opcodes.cpp:955–956` marks both profile server opcodes
`STATUS_NEVER`, while `:1423` marks set-character-model
`STATUS_NEVER`/`Handle_NULL`. Search found no additional handler or writer for
these names. This corroborates AzerothCore's catalog-only disposition; it does
not establish a wire body contract or add an independent native oracle.

Supplemental WowPacketParser check: TrinityCore/WowPacketParser commit
`bdb1f22f134a7b324b689aa0462677d7b5125dea`,
`WowPacketParser/Enums/Version/V3_3_5a_12340/Opcodes.cs:633,1007–1008`, also
maps all three names to these IDs. Name searches found no message-specific
parser references beyond the shared opcode enum and version maps. The profile
opcodes also appear in the `V2_4_3_8606` map and carry `NF()` comments in the
`V4_0_3_13329` map (`:673–674`); these are catalog-history clues, not proof of
3.3.5a traffic. The `0x050C` mapping is present in the 3.3.5a map, but no
message parser or native sender was found. None of these references establishes
an active wire contract.

### Native-client evidence and catalog-only dispositions

Disassembly target: unmodified build-12340 Windows 386 client, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; reviewed
with `llvm-objdump` 18.1.3 against the `3.3.5a-windows-386` Binana profile.
These are static-client findings, not packet captures. Full searchable `.text`
and message extraction indexes are in the local, gitignored
`.upstream/native-12340/` cache ([README](../../.upstream/native-12340/README.md),
[manifest](../../.upstream/native-12340/manifest.json)); these links work only in
checkouts with the local cache. See the [tracked native evidence
dossier](../../docs/evidence/login-native-12340.md) for identity and limitations.
Literal/index matches remain candidates, not wire proof.

- `0x01E7 SMSG_INVALID_PROMOTION_CODE`: native dispatch registration at
  `0x0052B63F` binds opcode `0x01E7` to handler `0x00526530`. Its opcode branch
  at `0x0052653C` jumps to `0x00526656`, which displays client error `0x01E5`
  and returns without reading the packet reader argument. The pinned
  wow_messages generated document
  `wowm_language/src/docs/smsg_invalid_promotion_code.md` declares an empty
  body; its originating `.wowm` file is not present in the pinned checkout.
  AzerothCore marks the server opcode `STATUS_NEVER` and has no writer. The
  active handler's error-display action with no body reads establishes a valid
  empty body; this is ordinary codec support, not a source exception. Native
  trailing-byte acceptance/rejection remains unknown; strict suffix rejection
  follows the crate's complete-message contract.
- `0x0338 SMSG_CHARACTER_PROFILE` and
  `0x0339 SMSG_CHARACTER_PROFILE_REALM_CONNECTED`: neither opcode appears in
  the native client's direct `SetMessageHandler` registration calls; no
  corresponding client body reader was found. The pinned wow_messages tree has
  no layout/codec, and AzerothCore marks both `STATUS_NEVER` with no writer.
  Disassembly immediates matching `0x0338` are structure sizes/offsets;
  `0x0339` uses are arguments to `ClntObjMgrObjectPtr` (`0x004D4DB0`), not
  message dispatch. An exhaustive static scan of all 597 direct calls to the
  registration wrapper at `0x006B0B80` found no registration for either
  opcode. Decision: keep catalog names only; do not create empty
  message codecs or claim a body layout/direction beyond catalog labels.
- `0x050C CMSG_SET_CHARACTER_MODEL`: no native client message writer was found.
  Its only opcode-sized immediate use at `0x006FA321` is passed to
  `ClntObjMgrObjectPtr` (`0x004D4DB0`) with an object-manager lookup; it is not
  a network send. AzerothCore registers `STATUS_NEVER/Handle_NULL`, and no
  wow_messages body declaration exists. Decision: retain catalog name only;
  do not infer an empty C→S packet.

The profile/model decisions are reviewed catalog-only/nonblocking dispositions
under `CONTRACT.md`, not claims that third-party servers cannot reuse these
opcodes. All three no-codec dispositions and per-message two-source/native reviews
are complete; no evidence blocker remains for SPEC-015. The `0x01E7` empty-body
contract is a separate admitted codec row with unknown native trailing-byte
behavior. Independent fixtures, focused codec acceptance tests, and all local
quality gates pass.

Additional native layout findings relevant to field-table evidence:

- **ORACLE-015 / creation outfit correction:** pinned wow_messages
  `cmsg_char_create.wowm:46–59` specifies `outfit_id = 0`;
  `world/wrath/cmsg_char_create.rs::{read_inner,write_into_vec,size}` reads and
  discards that byte, always writes zero, and includes its byte in size. No
  Wrath source fixture exists (the file's earlier fixture is Vanilla).
  AzerothCore `WorldSession::HandleCharCreateOpcode`
  (`CharacterHandler.cpp:275–288`) reads `CharacterCreateInfo::OutfitId` as raw
  `uint8` (`WorldSession.h:362`), without a constant check. Native
  `ClientServices__RequestCharacterCreate` (`0x006B1620–0x006B1785`) serializes
  nine bytes from input offsets `+0x30..+0x38`. Specifically,
  `0x006B173F–0x006B1747` loads outfit from `+0x38` and passes it to byte writer
  `0x0047AFE0`; it does not substitute zero. Decision: preserve the full outfit
  byte; zero defaults/UI choices do not establish wire validity. Independent
  `S015-0036-CS-CMSG_CHAR_CREATE-RAW-OUTFIT` (11 bytes, outfit `A5`) and named
  `char_create_preserves_nonzero_outfit_instead_of_treating_it_as_reserved`
  regression cover literal reads/writes, all 256 outfit bytes, prefixes and
  tails. This corrects the initial local constant rejection and oracle's lossy
  model; it does not claim normal UI use of every synthetic outfit value.

- `ClientConnection__HandleCharEnum` (`0x00464C10–0x00464F4D`) reads a `u8`
  character count, full `u64` GUID, NUL-terminated name, nine `u8` identity /
  appearance / level fields, then zone/map `u32`, three `f32` coordinates,
  guild ID and two flag words (`u32` each), first-login `u8`, three pet `u32`
  fields, and exactly 23 equipment records of `u32 + u8 + u32`. No reserved
  bytes occur in this reader. Excluding name bytes, each record has 269 fixed
  bytes; encoded size is `269 + name_bytes + 1`. The native UI clamps counts
  above 10 (`0x00464C4C–0x00464C5D`); this is client policy, not a wire count
  limit. AzerothCore `Player::BuildEnumData` (`Entities/Player/Player.cpp:1154–1346`)
  and the pinned wow_messages 3.3.5 enum declaration agree on the field sequence
  and 23 `display_id:u32, inventory_type:u8, enchantment:u32` entries.
- Native result readers: create (`ClientConnection__HandleCharacterCreate`,
  `0x006B15C0`), delete (`ClientConnection__HandleCharacterDelete`,
  `0x006B1A10`), and login-failed
  (`ClientConnection__HandleCharacterLoginFailed`, `0x006B2070`) consume result
  byte only. Rename (`CGlueMgr__OnCharRenameResult`, `0x004DA090`) has a success
  (`result == 0`) tail of `u64 GUID + CString`; failure has no tail.
  Customize (`CGlueMgr__OnCharCustomizeResult`, `0x004D9190`) adds
  `u64 GUID + CString + gender:u8 + skin:u8 + face:u8 + hair_style:u8 +
  hair_color:u8 + facial_hair:u8` on success. Faction/race response
  (`CGlueMgr__OnCharFactionChangeResult`, `0x004D92D0`) adds
  `u64 GUID + CString + gender:u8 + skin:u8 + face:u8 + hair_style:u8 +
  hair_color:u8 + facial_hair:u8 + race:u8` on success. Failure branches
  have no character tail. AzerothCore `SendCharRename` (`CharacterHandler.cpp:2634`),
  `SendCharCustomize` (`:2665`), and `SendCharFactionChange` (`:2646`) agree;
  raw result values remain codec data, not an application eligibility rule.
- Declined-name arrays are not a SPEC-015 message. Native
  `CGlueMgr__OnCharDeclineResult` (`0x004DA190`) reads a `u32` result and only
  on success a `u64` GUID; request-side name forms belong to SPEC-043. Barber
  result `0x0428` is one `u32` (`CharacterHandler.cpp:1562–1590`); native
  registration at `0x0052FE71` binds it to reader `0x0052E5B0`, which reads one
  `u32`. Native registration at `0x0052FE60` binds enable-barber `0x0427` to
  `0x0052F9B0`, which consumes no packet body.

Per-message two-source review of matching source declarations/codecs/helpers/tests,
AzerothCore readers/writers, and applicable native evidence is complete and
recorded above. Independent expected-byte fixtures and public codec tests are
complete; coverage and fixture statuses are updated. The focused SPEC-015 suite,
architecture tests, and full `make check` pass locally. Hosted CI has not run and
fuzz infrastructure is unavailable; neither is claimed as passing.

### Systematic cached-client route trace

Manually followed all 25 SPEC-015 opcode rows through native client send
construction or receive registration/dispatch/body access, where a route exists.
This supplements, but does not replace, two-source wire review. Addresses refer
to the full `.text` disassembly and the cached
[`ClientConnection` vtable excerpt](../../.upstream/native-12340/clientconnection-vtable.txt).
Static paths establish client behavior only; they are not captures and do not
prove server interoperability, trailing-byte rejection, or wire validity for
catalog-only names.

For `0x003A`, `0x003B`, `0x003C`, and `0x0041`,
`ClientConnection__constructor` (`0x006B0250`) installs vtable
`0x00A307F8` (`0x006B029C`). Its base constructor registers all four opcodes
with `RealmConnection__MessageHandler` (`0x00464F50`) through
`NetClient__SetMessageHandler` (`0x00631FA0`; callsites `0x00465193`,
`0x004651A2`, `0x004651ED`, `0x004651B1`). The shared dispatcher selects the
following paths; vtable slots are confirmed against the cached `.rdata` bytes:

| Opcode | Direction | Native client path |
|---|---|---|
| `0x0036 CMSG_CHAR_CREATE` | C→S | UI `CGlueMgr__CreateCharacter` (`0x004D8C60`) calls `ClientServices__RequestCharacterCreate` (`0x006B1620`); builds opcode/body and sends via `0x00632B50`. |
| `0x0037 CMSG_ENUM_CHARACTERS` | C→S | `ClientConnection__SendCharEnumOpcode` (`0x00464A40`) constructs opcode-only request and sends via `0x00632B50`. |
| `0x0038 CMSG_CHAR_DELETE` | C→S | UI `CGlueMgr__DeleteCharacter` (`0x004D8CC0`) calls `ClientServices__RequestCharacterDelete` (`0x006B1A70`); builds request and sends via `0x00632B50`. |
| `0x003A SMSG_CHAR_CREATE` | S→C | Registration call `0x004651A2`; dispatcher `0x00464F50 → 0x00464780` reads result `u8`, then vtable `+0x50 → 0x006B15C0` (`ClientConnection__HandleCharacterCreate`). |
| `0x003B SMSG_CHAR_ENUM` | S→C | Registration call `0x00465193`; dispatcher `0x00464F50 → 0x00464C10` (`ClientConnection__HandleCharEnum`) parses enumeration body. |
| `0x003C SMSG_CHAR_DELETE` | S→C | Registration call `0x004651ED`; dispatcher `0x00464F50 → 0x004647B0` reads result `u8`, then vtable `+0x54 → 0x006B1A10` (`ClientConnection__HandleCharacterDelete`). |
| `0x003D CMSG_PLAYER_LOGIN` | C→S | `ClientConnection__SendPlayerLoginOpcode` (`0x00464AB0`) builds login request and sends via `0x00632B50`. |
| `0x0041 SMSG_CHARACTER_LOGIN_FAILED` | S→C | Registration call `0x004651B1`; dispatcher `0x00464F50 → 0x00464460` reads result `u8`, then vtable `+0x58 → 0x006B2070` (`ClientConnection__HandleCharacterLoginFailed`). |
| `0x01E7 SMSG_INVALID_PROMOTION_CODE` | S→C | Registration `0x0052B644 → 0x00526530`; opcode branch returns without reading body. Empty-body candidate only; trailing behavior unknown. |
| `0x0236 SMSG_LOGIN_VERIFY_WORLD` | S→C | Registration `0x00405770 → 0x00403DE0`; reader consumes map `u32` and four `f32` position/orientation values. |
| `0x02C7 CMSG_CHAR_RENAME` | C→S | `CGlueMgr__RenameCharacter` (`0x004D8D20`) builds request and sends through `ClientServices__Send` (`0x006B0B50`). |
| `0x02C8 SMSG_CHAR_RENAME` | S→C | Registration `0x004DA909 → 0x004DA090` (`CGlueMgr__OnCharRenameResult`); conditional result reader. |
| `0x0338 SMSG_CHARACTER_PROFILE` | S→C catalog label | No direct client registration or matching body reader found; reviewed catalog-only/nonblocking disposition. |
| `0x0339 SMSG_CHARACTER_PROFILE_REALM_CONNECTED` | S→C catalog label | No direct client registration or matching body reader found; reviewed catalog-only/nonblocking disposition. |
| `0x038B SMSG_REALM_SPLIT` | S→C | Registration `0x004DA939 → 0x004D8200` (`CGlueMgr__OnRealmSplitMsg`); reads two `u32` values and a NUL-terminated string. |
| `0x038C CMSG_REALM_SPLIT` | C→S | `Script_SetRealmSplitState` (`0x004DE250`) and `Script_RequestRealmSplitInfo` (`0x004DE2E0`) each construct opcode `0x038C` with one `u32`; request path sends all-ones sentinel. |
| `0x0426 CMSG_ALTER_APPEARANCE` | C→S | `CGBarberShop__ApplyAppearanceChange` (`0x0052EDA0`) builds request; `0x00406F40` forwards it to send helper `0x00632B50`. |
| `0x0427 SMSG_ENABLE_BARBER_SHOP` | S→C | Registration `0x0052FE6C → 0x0052F9B0`; handler consumes no body. |
| `0x0428 SMSG_BARBER_SHOP_RESULT` | S→C | Registration `0x0052FE7D → 0x0052E5B0`; reader consumes one `u32`. |
| `0x0473 CMSG_CHAR_CUSTOMIZE` | C→S | `CGlueMgr__CustomizeCharacter` (`0x004D8E10`) builds request and sends through `0x006B0B50`. |
| `0x0474 SMSG_CHAR_CUSTOMIZE` | S→C | Registration `0x004DA929 → 0x004D9190` (`CGlueMgr__OnCharCustomizeResult`); conditional result reader. |
| `0x04D9 CMSG_CHAR_FACTION_CHANGE` | C→S | `CGlueMgr__FactionChange` (`0x004D8F20`) builds request and sends through `0x006B0B50`. |
| `0x04DA SMSG_CHAR_FACTION_CHANGE_RESULT` | S→C | Registration `0x004DA95C → 0x004D92D0` (`CGlueMgr__OnCharFactionChangeResult`); conditional result reader. |
| `0x04F8 CMSG_CHAR_RACE_CHANGE` | C→S | `CGlueMgr__RaceChange` (`0x004D9040`) builds request and sends through `0x006B0B50`. |
| `0x050C CMSG_SET_CHARACTER_MODEL` | C→S catalog label | No native client packet writer found; opcode-sized use at `0x006FA321` is an object-manager lookup, not a send; reviewed catalog-only/nonblocking disposition. |

These route traces support the recorded native findings and catalog-only
dispositions; they do not turn static code paths into independent expected-byte
fixtures. The three rows without an admitted build-12340 endpoint are closed as
catalog-only/nonblocking under the bounded policy; they remain visible in catalog
coverage and are excluded from codec implementation. Custom-server reuse remains
outside this disposition.

### Implementation progress

Added public typed codecs in `src/world/messages/character/`, using the shared
checked reader/writer and `WireCString`, `Guid`, and lossless float-bit values.
The enumeration list derives its `u8` count from its vector, checks minimum
record feasibility before reserving, and retains exactly 23 ordered equipment
records. Service response constructors require a success tail exactly when the
raw result byte is zero. Three reviewed catalog-only rows remain codec-free;
`0x01E7` uses the valid empty-body handler contract without asserting native
tail behavior.

Added 28 independent synthetic literal bodies under
`tests/fixtures/spec_015/`, including all directions, empty/two-record
enumeration, success/failure tails, a zero-GUID/empty-name selected tail, high
GUIDs, combined flag bits, raw float words, and all 46 distinct equipment
records. Public acceptance/property tests are in `tests/spec_015.rs`; fixture
manifest/status and the 22 catalog codec states were updated. No capture or
oracle-encoder output is claimed. The fixture IDs and lengths are listed in
`tests/fixtures/spec_015/README.md`.

Each admitted message codec lives in its concise semantic module under
`src/world/messages/character/`; the facade re-exports public message and data
types. Request and success-tail value bundles remain distinct where their wire
field orders differ. Public tests cover independent constructed writes, literal
reads, exact lengths, strict-prefix/trailing-byte rejection, boundaries, and
arbitrary input. `cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features`, warning-denied rustdoc, architecture tests, and
`make check` all pass locally. Hosted CI has not run; fuzz infrastructure is
unavailable.

### Implementation review against the plan

Review corrected creation's lossy outfit constant (ORACLE-015), removed its
unused constant-error variant, and documented exact per-message size/boundary
and failure-effect contracts on the public facade. No new dependencies or byte
engine were added; reviewed catalog-only rows remain codec-free.

`tests/spec_015.rs` now has 15 public tests and 28 independent fixtures. Added
structured properties reach nested enumeration records, all equipment entries,
raw non-UTF-8 names, service success tails and distinct request/reply orders.
Deterministic coverage includes every result byte with both constructor tail
presences, every outfit byte, missing terminators, missing/extra equipment,
all decoded enumeration fields, positive empty-message reads, exact opcode
values/widths, wrong directions, and frame lengths (including extended framing
at the 255-character boundary). These supplement, not replace, literal fixtures
and arbitrary-byte tests. Fuzz/hosted-CI gaps remain unchanged.

## Reviewed source-layout contracts

Field order below records the completed per-message source review. Scalars are
little-endian unless framing/field evidence says otherwise. `mask predicate`
retains the reviewed source selector names and branch precedence. Specialized
types and nested records are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source
constants/ranges remain observations, not automatically valid input restrictions.

### `CMSG_CHAR_CREATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_create.wowm:46–59`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_create.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
name: CString<NUL>
race: Race<u8; numeric catalog>
class: Class<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
skin_color: u8
face: u8
hair_style: u8
hair_color: u8
facial_hair: u8
outfit_id: u8; raw byte (reference constant 0 overridden by ORACLE-015)
```

### `CMSG_CHAR_ENUM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_enum.wowm:2–4`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_char_enum_vanilla_tbc_wrath.rs`.

Attached source fixture cases: 1; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
(reviewed empty body)
```

### `CMSG_CHAR_DELETE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_delete.wowm:5–9`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_char_delete_vanilla_tbc_wrath.rs`.

Attached source fixture cases: 1; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
guid: Guid<u64>
```

### `SMSG_CHAR_CREATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_create.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_create.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
result: WorldResult<u8; numeric catalog>
```

### `SMSG_CHAR_ENUM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_enum_3_3_5.wowm:3–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_enum.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
amount_of_characters: u8; count/length for characters
characters: Character[amount_of_characters]
```

### `SMSG_CHAR_DELETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_delete.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_delete.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
result: WorldResult<u8; numeric catalog>
```

### `CMSG_PLAYER_LOGIN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_player_login.wowm:6–10`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_player_login_vanilla_tbc_wrath.rs`.

Attached source fixture cases: 1; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
guid: Guid<u64>
```

### `SMSG_CHARACTER_LOGIN_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_character_login_failed.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_character_login_failed.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
result: WorldResult<u8; numeric catalog>
```

### `SMSG_LOGIN_VERIFY_WORLD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_login_verify_world.wowm:4–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_login_verify_world.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
map: Map<u32; numeric catalog>
position: Vector4d
```

### `CMSG_CHAR_RENAME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_rename.wowm:4–9`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_char_rename_vanilla_tbc_wrath.rs`.

Attached source fixture cases: 1; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
character: Guid<u64>
new_name: CString<NUL>
```

### `SMSG_CHAR_RENAME` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_rename.wowm:2–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_rename.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
result: WorldResult<u8; numeric catalog>
if selector(result; RESPONSE_SUCCESS):
    character: Guid<u64>
    new_name: CString<NUL>
```

### `SMSG_REALM_SPLIT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_realm_split.wowm:9–16`.

Rust codec/re-export: `wow_world_messages/src/world/shared/smsg_realm_split_tbc_wrath.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
realm_id: u32
state: RealmSplitState<u32; numeric catalog>
split_date: CString<NUL>
```

### `CMSG_REALM_SPLIT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_realm_split.wowm:3–8`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_realm_split_tbc_wrath.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
realm_id: u32
```

### `CMSG_ALTER_APPEARANCE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_alter_appearance.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_alter_appearance.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
hair: u32
hair_color: u32
facial_hair: u32
```

### `SMSG_ENABLE_BARBER_SHOP` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_enable_barber_shop.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_enable_barber_shop.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
(reviewed empty body)
```

### `SMSG_BARBER_SHOP_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_barber_shop_result.wowm:10–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_barber_shop_result.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
result: BarberShopResult<u32; numeric catalog>
```

### `CMSG_CHAR_CUSTOMIZE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_customize.wowm:1–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_customize.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
player: Guid<u64>
new_name: CString<NUL>
gender: Gender<u8; numeric catalog>
skin_color: u8
hair_color: u8
hair_style: u8
facial_hair: u8
face: u8
```

### `SMSG_CHAR_CUSTOMIZE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_customize.wowm:1–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_customize.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
result: WorldResult<u8; numeric catalog>
if selector(result; RESPONSE_SUCCESS):
    guid: Guid<u64>
    name: CString<NUL>
    gender: Gender<u8; numeric catalog>
    skin_color: u8
    face: u8
    hair_style: u8
    hair_color: u8
    facial_hair: u8
```

### `CMSG_CHAR_FACTION_CHANGE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_faction_change.wowm:1–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_faction_change.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
guid: Guid<u64>
name: CString<NUL>
gender: Gender<u8; numeric catalog>
skin_color: u8
hair_color: u8
hair_style: u8
facial_hair: u8
face: u8
race: Race<u8; numeric catalog>
```

### `SMSG_CHAR_FACTION_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_faction_change.wowm:1–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_faction_change.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
result: WorldResult<u8; numeric catalog>
if selector(result; RESPONSE_SUCCESS):
    guid: Guid<u64>
    name: CString<NUL>
    gender: Gender<u8; numeric catalog>
    skin_color: u8
    face: u8
    hair_style: u8
    hair_color: u8
    facial_hair: u8
    race: Race<u8; numeric catalog>
```

### `CMSG_CHAR_RACE_CHANGE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_race_change.wowm:1–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_race_change.rs`.

Attached source fixture cases: 0; these are not independent local expected-byte
fixtures or proof of native behavior.

```text
player: Guid<u64>
name: CString<NUL>
gender: Gender<u8; numeric catalog>
skin_color: u8
hair_color: u8
hair_style: u8
facial_hair: u8
face: u8
race: Race<u8; numeric catalog>
```
