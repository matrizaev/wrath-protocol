# SPEC-042: Groups and raids

Status: implemented and archived; independent review ready.

**Delivery status:** 55 opcode slots have codecs covering 61 direction-specific
contracts; three slots have bounded catalog-only dispositions. Two additional
direction dispositions are catalog-only without body claims: C→S `0x03AE` and
C→S `0x03DF`. The suite has 124 independent fixtures and 73 public integration
tests, split into modules under `tests/spec_042_suite/`. All 1,561 exact native
literal hits across fifty-eight rows are classified. The S→C `0x03C6` codec has a valid empty body: native registration establishes
direction, wowdecomp's active handler completes the ready check without body
reads, and AzerothCore broadcasts an empty packet. Native EOF behavior remains
untraced.
Per-row native/source comparisons, conditional layouts,
discrepancies, fixtures, and limits are recorded in this spec,
[`COVERAGE.md`](../COVERAGE.md), and the
[review dossier](../../docs/evidence/spec-042-review.md). The last recorded
`make check` predates the empty-handler additions and was not rerun. Nightly
formatting, all-target/all-feature compilation and Clippy,
warning-denied rustdoc, and `git diff --check` passed. Tests and `make check`
were not run per instruction. Hosted CI and fuzz infrastructure remain
unavailable; no capture/live-client or universal EOF compatibility claim is made.

Prerequisites: [SPEC-041](SPEC-041-gossip-and-npc-dialog.md). Numeric implementation order still applies.

## Goal

Cover group invites/rosters/roles, raid controls/targets/ready checks, party stats and loot-method metadata.

## Scope

Own the following 58 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x006E` | `CMSG_GROUP_INVITE` | C→S | native CString + raw u32; implemented; all 65 exact literal hits classified |
| `0x006F` | `SMSG_GROUP_INVITE` | S→C | native raw status/name/type/count/list/trailing word; implemented; wow_messages count-list discrepancy documented; all 31 exact literal hits classified |
| `0x0070` | `CMSG_GROUP_CANCEL` | C→S catalog-only | no native sender/body trace; 192 exact hits classified; no codec/body claim |
| `0x0071` | `SMSG_GROUP_CANCEL` | native S→C receiver | raw NUL-terminated string; implemented; no pinned source writer/declaration; all 31 exact literal hits classified |
| `0x0072` | `CMSG_GROUP_ACCEPT` | C→S | native sender and AzerothCore receiver establish raw roles `u32`; codec implemented; wow_messages empty-body discrepancy documented; all 24 exact literal hits classified |
| `0x0073` | `CMSG_GROUP_DECLINE` | native C→S sender | opcode-only empty body; implemented; all 37 exact literal hits classified |
| `0x0074` | `SMSG_GROUP_DECLINE` | native S→C receiver + AC writer | raw NUL-terminated name; implemented; all 84 exact literal hits classified |
| `0x0075` | `CMSG_GROUP_UNINVITE` | C→S catalog-only | no native sender/body trace; 46 exact hits classified; candidates not native proof; no body claim |
| `0x0076` | `CMSG_GROUP_UNINVITE_GUID` | C→S | native full GUID plus NUL-terminated target name; codec and independent fixture implemented; all 25 exact literal hits classified |
| `0x0077` | `SMSG_GROUP_UNINVITE` | native S→C active receiver | Valid empty body: native/wowdecomp remove group state, display error, clear LFG party state, and signal event without body reads; wowm/AC send empty; EOF untraced; 21 exact hits classified |
| `0x0078` | `CMSG_GROUP_SET_LEADER` | C→S | native full GUID; codec and independent fixture implemented; all 154 exact literal hits classified |
| `0x0079` | `SMSG_GROUP_SET_LEADER` | S→C | native receiver reads CString into 48-byte local buffer; raw name codec and fixture implemented; all 15 exact literal hits classified |
| `0x007A` | `CMSG_LOOT_METHOD` | C→S | native raw u32/full GUID/raw u32; codec and fixture implemented; all 33 exact literal hits classified |
| `0x007B` | `CMSG_GROUP_DISBAND` | C→S | native opcode-only sender; exact empty-body codec and independent fixture implemented; all 36 exact literal hits classified |
| `0x007C` | `SMSG_GROUP_DESTROYED` | native S→C active receiver | Valid empty body: native/wowdecomp clear group state, display error when applicable, and signal event without body reads; wowm/AC send empty; EOF untraced; 128 exact hits classified |
| `0x007D` | `SMSG_GROUP_LIST` | S→C | native member/LFG/loot branches traced; three fixtures, malformed/count tests, multi-member order, and member-count error-context regression implemented; all 35 exact literal hits classified |
| `0x007E` | `SMSG_PARTY_MEMBER_STATS` | S→C | native mask fields traced; status/zone are u16; codec and per-bit literals implemented; all 31 exact literal hits classified |
| `0x007F` | `SMSG_PARTY_COMMAND_RESULT` | S→C | native receiver reads operation/name/result/value; fourth u32 omitted by wow_messages; implemented; all 260 exact literal hits classified |
| `0x013F` | `CMSG_INSTANCE_LOCK_RESPONSE` | C→S | native one-byte response; raw codec and true/false/unknown fixtures implemented; all six literal hits classified |
| `0x01D5` | `MSG_MINIMAP_PING` | C↔S | distinct client coordinate and server GUID+coordinate layouts; codecs/fixtures implemented |
| `0x0214` | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` | native S→C handler | native branch reads; type 1/2 conflict with all three pinned source candidates recorded; known-tag codec implemented; all 46 exact literal hits classified |
| `0x027E` | `CMSG_GROUP_CHANGE_SUB_GROUP` | C→S | native CString + raw u8 subgroup; codec/fixture implemented; literal collision classified |
| `0x027F` | `CMSG_REQUEST_PARTY_MEMBER_STATS` | C→S | native full GUID request; codec/fixture implemented; all 21 literal hits classified |
| `0x0280` | `CMSG_GROUP_SWAP_SUB_GROUP` | C→S | native two raw CStrings; codec/fixture implemented; all 22 literal hits classified |
| `0x0286` | `SMSG_RAID_GROUP_ONLY` | S→C | native two u32 reads; raw body codec/fixtures implemented; wow_messages reason enum defect tracked |
| `0x028E` | `CMSG_GROUP_RAID_CONVERT` | C→S | native opcode-only sender; empty-body codec/fixture implemented |
| `0x028F` | `CMSG_GROUP_ASSISTANT_LEADER` | C→S | native full GUID + raw u8; true/false and unknown fixtures implemented; all five literal hits classified |
| `0x0292` | `CMSG_SET_SAVED_INSTANCE_EXTEND` | C→S | native u32 map + u32 difficulty + u8 toggle; codec/fixtures implemented; both literal hits classified; wow_messages width defect tracked |
| `0x02CB` | `SMSG_INSTANCE_SAVE_CREATED` | native S→C handler reconstructed through nonlocal registration | native handler reads raw `u32`; codec and independent fixture implemented |
| `0x02CC` | `SMSG_RAID_INSTANCE_INFO` | S→C | count u32 plus 22-byte records; codec and zero/two-record fixtures implemented |
| `0x02CD` | `CMSG_REQUEST_RAID_INFO` | C→S | native opcode-only sender; exact empty-body codec and independent fixture implemented |
| `0x02E8` | `SMSG_GROUP_JOINED_BATTLEGROUND` | S→C | result-selected GUID tails; raw selector codec and three fixtures implemented; all seven literal hits classified
| `0x02F2` | `SMSG_PARTY_MEMBER_STATS_FULL` | S→C | native extra u8 prefix and mask fields traced; codec/fixture implemented |
| `0x02FA` | `SMSG_RAID_INSTANCE_MESSAGE` | S→C | selector 4 carries two extra raw bytes; codec and branch fixtures implemented; both literal hits classified
| `0x031D` | `CMSG_RESET_INSTANCES` | C→S | native opcode-only sender; exact empty-body codec and independent fixture implemented |
| `0x031E` | `SMSG_INSTANCE_RESET` | S→C | native receiver reads raw map u32; codec and zero/max fixtures implemented; wow_messages Map enum restriction tracked |
| `0x031F` | `SMSG_INSTANCE_RESET_FAILED` | S→C | native receiver reads two raw u32 words; codec and zero/max fixtures implemented; wow_messages reason/map enums tracked |
| `0x0320` | `SMSG_UPDATE_LAST_INSTANCE` | S→C | raw map u32 codec and boundary fixture implemented |
| `0x0321` | `MSG_RAID_TARGET_UPDATE` | C↔S | native client request/set and server zero-or-more entry branches; both codecs/fixtures implemented, including zero-entry partial; all eight literal hits classified; wow_messages layout defect tracked |
| `0x0322` | `MSG_RAID_READY_CHECK` | C↔S | C→S empty request/one-byte answer; S→C exactly full GUID; reject wow_messages 9-byte optional-state candidate, which lacks native/AC output evidence |
| `0x032B` | `SMSG_UPDATE_INSTANCE_OWNERSHIP` | S→C | native receiver reads one raw u32; codec and false/true/raw/max fixtures implemented; wow_messages Bool32 panic restriction tracked |
| `0x033B` | `SMSG_INSTANCE_DIFFICULTY` | S→C | native client reads two raw u32 words; codec and max-boundary fixtures implemented; generated Bool32 restriction tracked |
| `0x0371` | `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` | C→S | native sender writes opcode only; empty-body codec and fixture implemented |
| `0x038E` | `MSG_PARTY_ASSIGNMENT` | C→S only | raw role/apply bytes plus full GUID; codec/fixture implemented; no S→C trace |
| `0x0396` | `SMSG_RESET_FAILED_NOTIFY` | native S→C active callback | Valid empty body: native/wowdecomp display fixed localized message without body reads; this overrides AC/wowm map-u32 candidate; EOF untraced |
| `0x0397` | `SMSG_REAL_GROUP_UPDATE` | native S→C receiver | native u8/u32/full-GUID reads; codec implemented; both exact literal hits classified as registration/shutdown clear; no source writer/declaration |
| `0x03AE` | `MSG_RAID_READY_CHECK_CONFIRM` | native S→C only | S→C GUID+optional raw state codec/fixtures implemented; C→S candidate is reviewed catalog-only/nonblocking: native answer sender uses `0x0322`; no `0x03AE` sender/body contract |
| `0x03C6` | `MSG_RAID_READY_CHECK_FINISHED` | native C→S sender and S→C receiver registration | Valid empty bodies both directions; S→C wowdecomp handler performs completion action without body reads and AzerothCore broadcasts no fields; native EOF untraced; wow_messages has no SMSG |
| `0x03DD` | `CMSG_PARTY_SILENCE` | native C→S sender | full GUID + raw u8; codec/fixture implemented; all six exact hits classified; no pinned wow_messages or AC body reader |
| `0x03DE` | `CMSG_PARTY_UNSILENCE` | native C→S sender | full GUID + raw u8; codec/fixture implemented; sole exact hit is native sender; no pinned wow_messages or AC body reader |
| `0x03DF` | `MSG_NOTIFY_PARTY_SQUELCH` | native S→C only | `SmsgNotifyPartySquelch` exposes server-header u16 opcode and one raw u32; C→S candidate is reviewed catalog-only/nonblocking; all five exact hits are registration/clear, local helper arguments, or byte-fill length |
| `0x03F6` | `SMSG_ECHO_PARTY_SQUELCH` | native S→C receiver | full GUID + raw u32; codec/fixture implemented; all four exact hits classified; no pinned wow_messages or AC writer |
| `0x0408` | `SMSG_RAID_READY_CHECK_ERROR` | native S→C active handler | Valid empty body; native/wowdecomp display fixed error without body reads; EOF untraced |
| `0x0411` | `SMSG_GROUPACTION_THROTTLED` | native S→C active handler | Valid empty body; native/wowdecomp display fixed error without body reads; EOF untraced |
| `0x0415` | `CMSG_EXPIRE_RAID_INSTANCE` | C→S catalog metadata only | reviewed catalog-only/nonblocking; no codec or empty-body claim |
| `0x047C` | `SMSG_SET_PHASE_SHIFT` | S→C | native shared-handler branch reads raw `u32`; codec and independent fixture implemented |
| `0x04EB` | `MSG_SET_RAID_DIFFICULTY` | C↔S | native client raw u32 and server three raw u32s; both codecs/fixtures implemented; wow_messages enum narrowing tracked |
| `0x0506` | `SMSG_CORPSE_NOT_IN_INSTANCE` | native S→C active callback | Valid empty body; native/wowdecomp display fixed error without body reads; wowm/AC empty; EOF untraced |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Group roster flags select battleground/raid/LFG-like metadata, member records, leader GUID, loot method and difficulty fields in exact Wrath order.
- Party-stat update masks independently select health/power/level/zone/position/aura/pet/vehicle sections. Aura masks and pet records require complete count/presence handling; do not truncate unknown stat bits without an explicit rule.
- Ready-check and raid-target MSG client/server bodies differ. Assist/subgroup/leader/party assignment messages keep full names/GUIDs and raw role/flag values.
- No membership authorization, roster mutation, ready-check timing, loot distribution or difficulty eligibility. Some group-in-battleground notifications are owned here by explicit table assignment.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze normal/raid/battleground/group-flag combinations, unequal member GUIDs and each party-stat mask bit alone and in combinations.
- Test pet-present/absent stats, multi-aura updates, different ready-check directions and raid-target clear/set forms.
- Named regressions cover mask-selected field order, high GUID bytes, and list count disagreement.

## Evidence and completion record

Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`;
pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`;
pinned wowdecomp revision: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
Original-client PE and `.text` identities and reproducible cache commands are
recorded in [native cache README](../../.upstream/native-12340/spec-042/README.md).
The [coverage ledger](../COVERAGE.md) gives exact row locators; the
[review dossier](../../docs/evidence/spec-042-review.md) records native control
flow, source comparisons, source gaps, disagreements, and native trace limits.

All 58 opcode rows and candidate directions are resolved: 55 slots have
hand-maintained codecs over 61 direction-specific contracts; three slots and
two additional directions have bounded catalog-only dispositions with no body
claims. `0x03C6` and six newly admitted active-handler messages have valid empty
bodies under the shared rule; native EOF remains untraced. Independent fixtures
and test coverage are indexed in [the fixture README](../../tests/fixtures/spec_042/README.md),
`tests/spec_042.rs`, and `tests/spec_042_suite/`. The last recorded `make check`
predates these additions and was not rerun. Hosted CI, live-client captures,
and fuzz infrastructure are unavailable; static disassembly does not establish
general packet-boundary or EOF behavior. No full compatibility claim is made
beyond reviewed body contracts.

Initial catalog-only leads (9) are retained below as historical planning input;
final dispositions appear in the scope matrix and dossier. Registration status,
source declarations, and server policy are not native wire-validity rules.

## Reviewed codec contracts

### `MSG_SET_RAID_DIFFICULTY` (`0x04EB`, C↔S)

Native client `Script_SetRaidDifficulty` at `.text 0x005261A0..0x005262C4`
sends one raw little-endian difficulty `u32`. Native client receiver's
`CGGameUI::MessageHandler` dispatches the server direction to `.text
0x00526CB0`, reading three raw `u32` words in order: difficulty, unknown, and
group-state. Pinned AzerothCore `InstancePackets.cpp::SetRaidDifficultyClient::Read`
reads the one-word request; `SetRaidDifficulty::Write` emits all three server
words. Pinned wow_messages models difficulty as an enum and group-state as
`Bool32`; preserve raw words rather than importing enum or boolean
canonicalization as codec policy. AC's range check is application handling.

Implemented codecs are in `src/world/messages/group/raid_difficulty.rs`.
Independent fixtures `S042-04EB-CS-RAW-U32` and
`S042-04EB-SC-RAW-WORDS` cover both directions, exact lengths, truncations, and
trailing bytes. Full source comparison and trace limits are recorded in
[`docs/evidence/spec-042-review.md`](../../docs/evidence/spec-042-review.md) and
`ORACLE-042-SET-RAID-DIFFICULTY-RAW-WORDS`.

### `SMSG_INSTANCE_RESET_FAILED` (`0x031F`, S→C)

Native `CGChat::OnInstanceResetFailed` at `.text
0x0050CDA0..0x0050CEDB` reads raw reason u32 and map-ID u32. AzerothCore
`InstancePackets.cpp:27–32` writes reason then map ID as u32. Pinned wow_messages
models reason and map as enums; generated decoding narrows/rejects values that
native reads and passes to application formatting. Keep both raw words in the
codec. Implementation is `src/world/messages/group/instance_reset_failed.rs`;
fixtures cover all-zero and all-maximum fields, with truncation/suffix cases.
See `ORACLE-042-INSTANCE-RESET-FAILED-RAW-WORDS` and the
[`evidence dossier`](../../docs/evidence/spec-042-review.md).

### `SMSG_INSTANCE_RESET` (`0x031E`, S→C)

Native `CGChat::OnInstanceReset` at `.text 0x0050CCD0..0x0050CD9D` reads
one raw u32 map identifier. AzerothCore `InstancePackets.cpp:20–24` writes
`MapId` as u32. Pinned wow_messages declares a `Map` enum whose generated
reader rejects unknown map IDs; native lookup is application handling after
read, so codec preserves raw u32. Codec lives in
`src/world/messages/group/instance_reset.rs`; fixtures cover zero and maximum,
with all truncations and suffix rejection. See
`ORACLE-042-INSTANCE-RESET-RAW-MAP-ID` and the
[`evidence dossier`](../../docs/evidence/spec-042-review.md).

### `SMSG_INSTANCE_DIFFICULTY` (`0x033B`, S→C)

Native `CGGameUI::MessageHandler` dispatches opcode `0x033B` to `.text
0x00526BAC`, which reads difficulty and dynamic-difficulty as two raw u32
words. AzerothCore `Player.cpp:11778–11784` writes the map difficulty and
bool-derived dynamic-difficulty word. Pinned wow_messages models the second
word as `Bool32`; its generated reader panics for values outside 0/1. Preserve
both words as raw u32; do not import that restriction. Codec is in
`src/world/messages/group/instance_difficulty.rs`; independent fixtures cover
AC-shaped words and `u32::MAX`, with all truncations and suffix rejection.
See `ORACLE-042-INSTANCE-DIFFICULTY-RAW-WORDS` and the
[`evidence dossier`](../../docs/evidence/spec-042-review.md).

### `SMSG_UPDATE_INSTANCE_OWNERSHIP` (`0x032B`, S→C)

Native `CGChat::OnUpdateInstanceOwnership` at `.text
0x004FB990..0x004FB9B5` reads one raw `u32`; client handler registration at
`0x0050F2D8` establishes S→C. AzerothCore `PlayerStorage.cpp:6722–6724`
sends its boolean state as `uint32`. Pinned wow_messages declares `Bool32`,
and generated `read_bool_u32` panics on values other than 0 or 1; codec keeps
the raw u32 to preserve native-received values and avoid imported restrictions.
Codec is in `src/world/messages/group/instance_ownership.rs`.
Fixtures cover false, true, arbitrary raw word, and `u32::MAX`, plus all
truncation points and suffix rejection. See
`ORACLE-042-INSTANCE-OWNERSHIP-RAW-U32` and the
[`evidence dossier`](../../docs/evidence/spec-042-review.md).

### `SMSG_INSTANCE_SAVE_CREATED` (`0x02CB`, S→C)

Native `CGPartyInfo::InitializeGame` at `.text 0x0052D0E0..` pushes user data
zero, handler `0x0052BB10`, then opcode `0x02CB` at `0x0052D0EB`; the eventual
`ClientServices::SetMessageHandler` call at `0x0052D1AA` consumes those stacked
arguments. This nonlocal call setup establishes the native receive route even
though the focused literal extractor does not associate operands across the
intervening initialization stores. Handler `0x0052BB10..0x0052BBBE` calls
`CDataStore::Get(u32)` once at `0x0052BB20` and branches on the raw value for
local display behavior. It does not establish EOF handling.

Pinned wowdecomp reconstructs the same handler. Pinned wow_messages
`world/raid/smsg_instance_save_created.wowm:3–7` declares one raw `u32 unknown`.
AzerothCore `PlayerStorage.cpp::SendDirectMessage` and `Maps/Map.cpp` both emit
one `u32(0)`; their canonical zero is server behavior, not codec normalization.

All five exact native literal hits are classified: `0x0052D0EB` is handler
registration, `0x0052BC24` shutdown clear, `0x0052C4FB` a local display-error
selector, `0x00539AB4` a Battlenet setting-change script-event ID, and
`0x007543DA` a local `ClntObjMgrObjectPtr` object-type argument. Independent
fixture `S042-02CB-SC-RAW-U32` uses `0xA1B2C3D4`; public tests cover exact bytes,
all truncations, suffix rejection, opcode, and catalog status. Codec:
`src/world/messages/group/instance_save_created.rs`.

### `SMSG_SET_PHASE_SHIFT` (`0x047C`, S→C)

Native registration at `0x0052B6B7` maps `0x047C` to the shared
`CGGameUI::MessageHandler` (`.text 0x00526530..`). The original dispatch
compares against `0x0412`, subtracts `0x0413`, reads selector byte
`0x00527099 = 0x04`, and indexes jump table entry `0x00527014`, whose target
is `0x00526CF4`. That branch calls `CDataStore::Get(u32)` at `0x00526CFB`, then
passes the raw word to the phase-shift updater. This branch trace establishes
one little-endian `u32`; the table bytes and instruction windows are retained
in `.upstream/native-12340/spec-042/instruction-windows/`.

Pinned wowdecomp `WoW/Source/Ui/GameUI.cpp::CGGameUI::MessageHandler` names the
same case `SMSG_PHASE_SHIFT_CHANGE`, reads one `uint32_t phase`, and calls
`SetPhaseShift`. Pinned wow_messages
`world/raid/smsg_set_phase_shift.wowm:1–4` defines `new_phase: u32`.
AzerothCore `Handlers/MiscHandler.cpp::WorldSession::SendSetPhaseShift` writes
one `uint32 PhaseShift`. The names differ across source catalogs but numeric
opcode is `0x047C`; field width/order agree.

All three exact native literal hits are accounted for: `0x0052B6B2` is handler
registration, `0x005294B8` is shutdown clear, and `0x0071690A` passes `0x047C`
to `ClntObjMgrObjectPtr` as a local object-type argument in
`TargetChangeHandler`, not a network path. Independent fixture
`S042-047C-SC-RAW-U32` encodes `0xA1B2C3D4`; public test verifies exact bytes,
all truncations, suffix rejection, opcode and catalog status. Codec:
`src/world/messages/group/phase_shift.rs`. Decoder's strict EOF check follows
crate contract; native instructions do not establish packet-boundary policy.

### `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` (`0x0371`, C→S)

Native `CGLookingForGroup::RequestLFGPartyInfo` at `.text
0x00555A00..0x00555A66` constructs a datastore, writes opcode `0x0371` through
`CDataStore::Put(u32)`, then finalizes/sends without writing body fields. The
full cached instruction window and sole exact-value literal hit are retained
under `.upstream/native-12340/spec-042/`. Pinned wowdecomp
`WoW/Source/Ui/LFGInfo.cpp::CGLookingForGroup::RequestLFGPartyInfo` reconstructs
the same opcode-only request. Pinned wow_messages
`world/lfg/cmsg_lfd_party_lock_info_request.wowm:1–3` and generated Wrath codec
also define an empty body. AzerothCore `LFGHandler.cpp::HandleLfgPartyLockInfoRequestOpcode`
ignores `recvData`; this corroborates but does not establish native framing or
EOF behavior. The exhaustive native literal corpus has one hit, the sender's
opcode write at `0x00555A09`; its focused candidate report has no handler
registration, while direct sender callsite is traced to the same function.

Contract: exact empty C→S body. Complete-body decoder rejects suffix bytes per
crate contract; no native EOF or packet-boundary claim. Independent fixture
`S042-0371-CS-EMPTY` and public test cover exact zero-byte encoding and suffix
rejection. Codec: `src/world/messages/group/lfg.rs`.

### `SMSG_PARTY_COMMAND_RESULT` (`0x007F`, S→C)

Native registration at `.text 0x006E85A0` maps `0x007F` to
`OnGroupCommandResult` (`.text 0x006CBEC0..0x006CC285`). The receiver reads
raw operation `u32` at `0x006CBED3`, a NUL-terminated name through
`CDataStore::GetString` at `0x006CBEE0` (48-byte local destination), raw result
`u32` at `0x006CBEEB`, then a fourth raw `u32` at `0x006CBEF6`. The original
instruction trace establishes field order and widths; local codec does not
claim native EOF handling or use the stack buffer size as a wire cap.

Pinned wowdecomp `WoW/Source/Object/ObjectClient/Player_C.cpp::Packet_SMSG_PARTY_COMMAND_RESULT`
reconstructs the same four reads. Pinned AzerothCore
`src/server/game/Handlers/GroupHandler.cpp::WorldSession::SendPartyResult`
constructs `SMSG_PARTY_COMMAND_RESULT` with capacity `4 + member.size() + 1 + 4 + 4`
and writes operation u32, member CString, result u32, and `val` u32; its default
`val = 0` is server behavior, not codec canonicalization. Pinned wow_messages
`wow_message_parser/wowm/world/social/smsg_party_command_result.wowm:49–57`
and `wow_world_messages/src/world/wrath/smsg_party_command_result.rs::read_inner/write_into_vec/size`
omit the final word and cap/UTF-8-convert the string. Native disassembly controls;
this discrepancy is recorded as
[`ORACLE-042-PARTY-COMMAND-RESULT-FOURTH-WORD`](../KNOWN-ORACLE-BUGS.md#oracle-042-party-command-result-fourth-word).

Contract: raw operation `u32`, raw NUL-terminated member bytes, raw result
`u32`, trailing raw `u32`; exact body length is `12 + member_wire_len`.
Independent synthetic fixture `S042-007F-SC-FOUR-WORDS` records distinct raw
words and non-UTF-8 member bytes. Public tests exercise independent read/write,
length, every strict prefix, trailing data, and arbitrary-input round trips in
`tests/spec_042.rs`. Codec: `src/world/messages/group/party_command_result.rs`.

## Per-row reviewed source/layout contracts

Entries below record the selected build-12340 wire contract after native and
pinned-source review. Scalars are little-endian unless stated. Native bit tests,
branch precedence, conditional tails, and nested counts control layout; source
constants and application ranges do not narrow wire validity. Specialized types
and nested records are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md).

### `CMSG_GROUP_INVITE` (C→S declaration)

Native disassembly traces `CGPlayer_C::GroupInvite` at
`0x006D4300..0x006D43B3`: it writes opcode `0x006E`, calls the C-string writer
with the name argument, writes the second argument as one `u32`, then finalizes
and sends. The pinned wowdecomp reconstruction agrees. Pinned wow_messages
`cmsg_group_invite.wowm:7–12` and its Wrath codec specify CString then `u32`;
AzerothCore `GroupHandler.cpp:64–68` reads string then skips `u32`, while
`ByteBuffer.h:291–294,415` and `ByteBuffer.cpp:77–89` establish the NUL-terminated
read and its UTF-8 application validation. This codec preserves raw bytes and
does not adopt the generated codec's 256-byte candidate cap.

Contract: one raw NUL-terminated name followed by one little-endian opaque
`u32`; no native count cap or semantic interpretation. Native trace/source
comparison and fixture `S042-006E-CS-NAME-RAW-WORD` are documented in
[`docs/evidence/spec-042-review.md`](../../docs/evidence/spec-042-review.md),
`tests/fixtures/spec_042/README.md`, and `tests/spec_042.rs`.

Definition: `wow_message_parser/wowm/world/social/cmsg_group_invite.wowm:7–12`.

Rust codec/re-export: `src/world/messages/group/invite.rs`.

### `SMSG_GROUP_INVITE` (S→C declaration)

Native registration `0x006E8549` maps opcode `0x006F` to
`Packet_SMSG_GROUP_INVITE` (`0x006DF1A0..0x006DF2AB`). Native reads status
`u8`, one CString, dungeon type `u32`, count `u8`, exactly count dungeon IDs
(`u32` each), and trailing `u32`. Body length is
`1 + cstring_wire_len + 4 + 1 + 4*count + 4`; count is one-byte and therefore
0–255. The receiver branches on status zero/nonzero but does not reject other
status octets. The 48-byte local name buffer is not a wire cap. Native EOF and
unread-suffix behavior are not established.

Pinned wow_messages `smsg_group_invite.wowm:14–27` models an enum status and
optional `u32/u8/u32` tail, with no repeated list entries; generated codec
likewise omits count-sized `u32`s. AzerothCore `GroupHandler.cpp:169–177,229–237`
writes the same fixed tail with count zero, so confirms only zero-count form.
This native/source discrepancy is recorded in
[`KNOWN-ORACLE-BUGS.md`](../KNOWN-ORACLE-BUGS.md#oracle-042-group-invite-dungeon-count).

Independent fixtures `S042-006F-SC-ZERO-DUNGEONS` and
`S042-006F-SC-MULTIPLE-DUNGEONS` plus public branch/truncation/count-boundary
checks are indexed in `tests/fixtures/spec_042/README.md` and
`tests/spec_042.rs`.

Definition: `wow_message_parser/wowm/world/social/smsg_group_invite.wowm:14–27`.

Rust codec/re-export: `src/world/messages/group/invite.rs`.

### `CMSG_GROUP_CANCEL` (`0x0070`) — reviewed catalog-only/nonblocking

Native focused and exhaustive reports show no C→S sender, handler-map row,
registration, or protocol-context literal candidate. The sole `OnGroupCancel`
name overlap is the distinct `0x0071` S→C receiver. The 192 exact immediate
hits comprise arithmetic (114), comparison (25), move (19), push (29), and
other instruction classes (5); no hit is a native packet endpoint. Pinned
wow_messages `cmsg_group_cancel.wowm` and generated
`world/shared/cmsg_group_cancel_tbc_wrath.rs` declare/write an empty CMSG, while
AzerothCore catalogs `Handle_NULL` and has no body reader. Neither substitutes
for native direction/body evidence.
Keep catalog metadata with no payload codec or body claim; this bounded native
review does not prove universal nonexistence. Hit inventory and source pins are
recorded in the [evidence dossier](../../docs/evidence/spec-042-review.md).

### `CMSG_GROUP_ACCEPT` (C→S declaration)

Native build-12340 sender evidence and source comparison are recorded in
[`docs/evidence/spec-042-review.md`](../../docs/evidence/spec-042-review.md).
The native body is one raw little-endian `u32 roles`; the empty wow_messages
candidate is contradicted by native sender and AzerothCore receiver. Hand-maintained codecs are in `src/world/messages/group/`. Independent
fixtures are indexed in `tests/fixtures/spec_042/README.md`; public byte/error
and arbitrary-input checks are in `tests/spec_042.rs`.

### `SMSG_GROUP_CANCEL` (S→C declaration)

Native registration `0x006E855A` dispatches `OnGroupCancel`
(`0x006CBD10..0x006CBD32`), which calls `CDataStore::GetString`
(`0x0047B480`) with a 48-byte local buffer. wowdecomp reconstructs the same
read. Pinned wow_messages has no matching declaration or codec, and pinned
AzerothCore has no matching writer. Body contract is one raw NUL-terminated
byte string; 48 is native destination storage, not a codec cap. Native EOF
behavior is unknown; local complete decoding rejects trailing bytes by crate
contract. Fixture `S042-0071-SC-NAME-RAW` and public tests are indexed in
`tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`.

Rust codec: `src/world/messages/group/cancel.rs`.

### `CMSG_GROUP_DECLINE` (C→S declaration)

Native sender `CGPlayer_C::DeclineGroup` (`0x006D44D0..0x006D4532`) writes only
opcode `0x0073` and sends; wowdecomp reconstructs the same path. AzerothCore
`HandleGroupDeclineOpcode` ignores its body. The pinned wowm declaration and
codec also specify zero body bytes. Contract is exactly empty; local fixture
`S042-0073-CS-EMPTY` and public boundary tests are in `tests/fixtures/spec_042/`
and `tests/spec_042.rs`.

Definition: `wow_message_parser/wowm/world/social/cmsg_group_decline.wowm:3–5`.

Rust codec/re-export: `src/world/messages/group/decline.rs`.

No packet-specific source fixture is used as an expected-byte oracle; pinned
source declaration/codec was compared against native sender and independent
local fixture `S042-0073-CS-EMPTY`.

### `SMSG_GROUP_DECLINE` (S→C declaration)

Native receiver `OnGroupDecline` (`0x006CBD40..0x006CBD6A`) reads one CString;
AC `HandleGroupDeclineOpcode` writes the player name as CString. Preserve raw
bytes rather than generated codec's UTF-8 conversion or its 256-byte candidate
bound. Native receiver uses a 48-byte destination but does not establish a wire
cap or EOF policy. Independent literal `S042-0074-SC-NAME` and tests are indexed
in `tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`.

Definition: `wow_message_parser/wowm/world/social/smsg_group_decline.wowm:3–7`.

Rust codec/re-export: `src/world/messages/group/decline.rs`.

No packet-specific source fixture is used as an expected-byte oracle; pinned
source declaration/codec and AzerothCore writer were compared with the native
receiver and independent local fixture `S042-0074-SC-NAME`.

### `CMSG_GROUP_UNINVITE` (`0x0075`) — reviewed catalog-only/nonblocking

Native focused report and all 46 exact immediate hits show no client sender,
handler-map row, registration, or protocol-context endpoint. The `0x75` value
inside `OnGuildEvent` is a local guild-event selector; other push/move hits are
local call arguments or table/data values, while comparisons/arithmetic are
non-packet immediates. Pinned wow_messages `cmsg_group_uninvite.wowm` and
generated `world/shared/cmsg_group_uninvite_vanilla_tbc_wrath.rs` declare a
CString; generated reader additionally restricts size to 1..=256 and UTF-8.
AzerothCore `HandleGroupUninviteOpcode` reads a CString, but none establishes
that the build-12340 client emits this opcode. Keep catalog metadata without codec or
body claim; this is bounded to inspected native artifacts and does not assert
universal absence. See the [evidence dossier](../../docs/evidence/spec-042-review.md).

### `CMSG_GROUP_UNINVITE_GUID` (C→S declaration)

Native `CGPlayer_C::Uninvite` at `.text 0x006D43C0..0x006D443E` writes
opcode `0x0076`, full GUID, then the target name via `CDataStore::PutString`.
That helper computes `strlen + 1`; no fixed wire cap is evidenced. Pinned
wowdecomp `Player_C.cpp::Uninvite` agrees. AzerothCore
`HandleGroupUninviteGuidOpcode` reads `ObjectGuid` then CString; its helpers
read full u64 GUID and stop at NUL (with application UTF-8 validation). Pinned
wow_messages Wrath declaration/codecs use Guid plus CString but impose a
9..=264 body-size cap and UTF-8 conversion; native evidence supports raw bytes
without that cap. See `ORACLE-042-GROUP-UNINVITE-GUID-NAME-LIMIT`.

Contract: full little-endian GUID followed by raw NUL-terminated target name;
no arbitrary name cap or UTF-8 rule. Complete decoder rejects missing NUL and
trailing bytes. Independent synthetic fixture
`S042-0076-CS-FULL-GUID-NAME` is indexed in `tests/fixtures/spec_042/README.md`.
Rust codec: `src/world/messages/group/uninvite.rs`.

### `SMSG_GROUP_UNINVITE` (`0x0077`)

Native `OnGroupUninvite` at `0x006CBE10..0x006CBE38` removes group state,
displays the uninvite error, clears LFG party state, and signals the cancel-
summon event without body reads. Pinned wowdecomp reconstructs the same active
action. wow_messages declares an empty body; AzerothCore `Group.cpp:673–675`
sends a zero-byte `WorldPacket`. These sources corroborate the valid empty body
under the active-handler rule. Native EOF/trailing-byte behavior remains
untraced. Codec `SmsgGroupUninvite`; independent fixture
`S042-0077-SC-GROUP-UNINVITE-EMPTY`; complete-body codec rejects suffixes.
All 21 exact native hits and instruction-role classifications are in the
[evidence dossier](../../docs/evidence/spec-042-review.md).

### `CMSG_GROUP_SET_LEADER` (C→S declaration)

Native `Script_PromoteToLeader` at `.text 0x00573E10..0x00573EE2` writes
opcode `0x0078`, then one full eight-byte GUID, and sends. Pinned wowdecomp
`Ui/RaidInfo_Scripts.cpp::Script_PromoteToLeader` and wow_messages
`cmsg_group_set_leader.wowm` plus generated shared codec agree. AzerothCore
`GroupHandler.cpp::HandleGroupSetLeaderOpcode` reads an `ObjectGuid`; its
`ObjectGuid.cpp::operator>>` delegates to `read<uint64>()`, confirming full
little-endian GUID width/order. Independent synthetic fixture
`S042-0078-CS-FULL-GUID` and exact-byte/boundary tests are in
`tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`.

Rust codec/re-export: `src/world/messages/group/leadership.rs`.

### `SMSG_GROUP_SET_LEADER` (S→C declaration)

Native receiver `Packet_SMSG_GROUP_SET_LEADER` at `.text
0x006CBD70..0x006CBE10` calls `CDataStore::GetString` with a 48-byte local
buffer. The native helper consumes a NUL-terminated string; the buffer size is
not asserted as a protocol maximum. Pinned wowdecomp reconstructs this call.
Pinned wow_messages `smsg_group_set_leader.wowm` and generated shared codec use
one CString but impose a 255-byte maximum and UTF-8 conversion; local codec
preserves raw bytes and does not import that cap. AzerothCore `Group.cpp:810–812`
writes the leader name CString. Native static receiver does not establish EOF
policy or packet suffix behavior.

Contract: raw NUL-terminated name with complete-body validation. Independent
synthetic fixture `S042-0079-SC-NAME` and tests are in
`tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`.
Rust codec: `src/world/messages/group/leadership.rs`.

### `CMSG_LOOT_METHOD` (C→S declaration)

Native `CGPlayer_C::SetLootMethod` at `.text 0x006D46D0..0x006D4757` writes
opcode `0x007A`, method `u32`, full GUID, and threshold `u32`, then sends.
Pinned wowdecomp `Player_C.cpp::SetLootMethod` agrees. wow_messages
`cmsg_loot_method.wowm:17–23` and generated Wrath codec declare the same fields;
its enum-shaped fields are not used to reject raw wire words. AzerothCore
`HandleLootMethodOpcode` reads the same three fields but then applies gameplay
range/membership checks, not wire validity. Native C++ enum calls opcode
`CMSG_SET_LOOT_METHOD`; pinned message/Catalog name is `CMSG_LOOT_METHOD`,
same opcode `0x007A`.

Contract: exact 16-byte body preserving raw method/threshold and full GUID.
Independent synthetic fixture `S042-007A-CS-RAW-VALUES`; exact bytes, all
truncations and suffix rejection in `tests/spec_042.rs`.
Rust codec: `src/world/messages/group/loot_method.rs`.

### `CMSG_GROUP_DISBAND` (C→S declaration)

Native `CGPlayer_C::LeaveGroup` at `.text 0x006D4540..0x006D45A2` writes
opcode `0x007B`, finalizes and sends without body fields. Pinned wowdecomp
`Object/ObjectClient/Player_C.cpp::LeaveGroup` and wow_messages
`cmsg_group_disband.wowm:1–3` plus generated shared codec agree on an empty
body. AzerothCore `GroupHandler.cpp::HandleGroupDisbandOpcode` accepts an unused
packet parameter; this corroborates source behavior but does not prove native
EOF policy.

Contract: exact empty C→S body; local complete decoder rejects any suffix.
Independent synthetic fixture `S042-007B-CS-EMPTY` and public test are indexed
in `tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`. All 36 exact
literal hits are classified; the per-row source/native review is closed in the
final evidence record and row matrix.

Rust codec/re-export: `src/world/messages/group/disband.rs`.

### `SMSG_GROUP_DESTROYED` (`0x007C`)

Native `OnGroupDestroy` at `0x006CBE40..0x006CBE74` displays the group-disband
error when applicable, clears group and LFG party state, and signals the
cancel-summon event without body reads. Pinned wowdecomp reconstructs the same
action. wow_messages declares an empty body; AzerothCore `Group.cpp:862–866`
sends a zero-byte `WorldPacket`. These sources corroborate the valid empty body
under the active-handler rule. Native EOF/trailing-byte behavior remains
untraced. Codec `SmsgGroupDestroyed`; independent fixture
`S042-007C-SC-GROUP-DESTROYED-EMPTY`; complete-body codec rejects suffixes.
All 128 exact native hits and instruction-role classifications are in the
[evidence dossier](../../docs/evidence/spec-042-review.md).

### `SMSG_GROUP_LIST` (`0x007D`, S→C)

Native layout: four raw header octets; if `groupType & 0x08`, LFG flags u8 and
slot u32; group GUID, sequence u32, count u32, counted member records, leader
GUID; if count is nonzero, loot method u8, master GUID, then four raw setting /
difficulty octets. A member is CString, full GUID, and four raw status/group/
assignment/role octets. The 40-member native storage is not a wire cap.

Pinned wow_messages `smsg_group_list.wowm:88–111` omits the LFG pair; AzerothCore
`Group.cpp:1888–1932` writes it conditionally and agrees on member/loot order.
Native and wowdecomp branch trace plus malformed/count rules are in the
[evidence dossier](../../docs/evidence/spec-042-review.md) and
[`ORACLE-042-GROUP-LIST-LFG-PAIR`](../KNOWN-ORACLE-BUGS.md#oracle-042-group-list-lfg-pair).

Independent fixtures: `S042-007D-SC-EMPTY-ROSTER`,
`S042-007D-SC-LFG-MEMBER-LOOT`, and
`S042-007D-SC-LFG-TWO-MEMBERS-LOOT`. Public tests exercise count feasibility,
every fixture prefix, suffix rejection, member order, and distinct GUIDs.
Regression `group_list_loot_mismatch_reports_member_count_selector` verifies
constructor errors report roster member count (zero or nonzero), the value that
selects the loot tail, rather than unrelated `group_type`.
Rust codec: `src/world/messages/group/list.rs`.

### `SMSG_PARTY_MEMBER_STATS` (`0x007E`) and `SMSG_PARTY_MEMBER_STATS_FULL` (`0x02F2`), S→C

Native handler tests each raw mask bit independently. Status and zone are u16;
all selected values follow native mask order. Aura sections carry a u64 mask,
then `(spell:u32, flags:u8)` per set bit. Full `0x02F2` has a leading raw u8
before packed GUID and mask. Pet-name native buffer is not a wire cap; no guessed
limit is imposed. Unknown mask bits remain preserved.

Pinned wow_messages generated codecs use a u8 status and omit the `0x02F2`
prefix; AzerothCore writer agrees with native status/zone widths and prefix.
Full evidence and the source discrepancy are in the
[evidence dossier](../../docs/evidence/spec-042-review.md) and
[`ORACLE-042-PARTY-STATS-NATIVE-WIDTHS-AND-FULL-PREFIX`](../KNOWN-ORACLE-BUGS.md#oracle-042-party-stats-native-widths-and-full-prefix).

The fixture index includes independent literals for each known mask bit,
combined/unknown mask bits, the full-response prefix, and inner aura-mask
population boundaries of zero and all 64 entries (`S042-007E-SC-AURA-COUNT-ZERO`
and `S042-007E-SC-AURA-COUNT-64`). Native scans all 64 mask positions; aura
record count equals mask population. Public tests exercise exact bytes, lengths,
all strict prefixes, and selected-field error boundaries. Codec:
`src/world/messages/group/party_member_stats.rs`.

### `SMSG_PARTY_COMMAND_RESULT` (S→C declaration)

Pinned wow_messages declaration/codec is a discrepant candidate: it omits the
native receiver's trailing value word and narrows enum/string representations.
See the reviewed field table above and
[`ORACLE-042-PARTY-COMMAND-RESULT-FOURTH-WORD`](../KNOWN-ORACLE-BUGS.md#oracle-042-party-command-result-fourth-word).
The implemented contract is raw operation u32, raw CString member, raw result
u32, and trailing raw value u32. Independent fixture
`S042-007F-SC-FOUR-WORDS` is exercised by `tests/spec_042.rs`; no source fixture
is treated as independent build-12340 evidence.

### `CMSG_INSTANCE_LOCK_RESPONSE` (C→S declaration)

Native `Script_RespondInstanceLock` at `.text 0x00613ED0..0x00613F8C` writes
opcode `0x013F`, one byte via `CDataStore::Put(u8)` at `0x00613F2B`, finalizes,
and sends. Pinned wowdecomp source and wow_messages
`cmsg_instance_lock_response.wowm` agree on a one-byte Bool; AzerothCore
packet reader stores `uint8 Accept`. Codec preserves raw byte, not just boolean
interpretation.

Independent fixtures `S042-013F-CS-ACCEPT/DECLINE` match native outputs;
synthetic `S042-013F-CS-RAW-FF` checks raw preservation, not native sender
output. Public tests cover exact bytes, truncation, suffix and arbitrary input.
Rust codec: `src/world/messages/group/instance.rs`.

### `MSG_MINIMAP_PING` (`0x01D5`, C↔S)

Native client request is two raw f32 bit patterns; native server notification is
full sender GUID plus two raw f32 bit patterns. Both codecs expose `F32Bits`,
so equality and hashing preserve signed zero and NaN payload distinctions. The
C→S API opcode is `u32`; S→C API opcode is `u16`, matching header widths.
Pinned wowdecomp and wow_messages have distinct directional definitions;
AzerothCore packet helpers agree. Independent fixtures
`S042-01D5-CS-COORDINATES`, `S042-01D5-SC-GUID-COORDINATES`,
`S042-01D5-CS-RAW-F32-BITS`, and `S042-01D5-SC-RAW-F32-BITS` cover the
separate forms and exact float-bit preservation. Codec:
`src/world/messages/group/minimap_ping.rs`. Native/source details:
[evidence dossier](../../docs/evidence/spec-042-review.md).

### `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` (`0x0214`, S→C)

Original-client registration at `0x005EDEE0..0x005EDEE5` binds opcode `0x0214`
to `Packet_SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` at `0x005EDDD0`. Native reads
the selector as `u32` at `0x005EDDE0`, then dispatches through jump table
`0x005EDEB0`. Exact field reads:

```text
frame 0: PackedGuid + u8
frame 1: u8
frame 2: u8 + u8
frame 3: u8
frame 4: u8
frame 5: u8 + u8
frame 6: u8
frame 7: no fields
frame > 7: callback returns without reading fields; body contract unknown
```

Frame 0 calls native `SmartGUID` reader `0x0076DC20`, which reads mask byte and
selected GUID octets low-to-high; decoding accepts noncanonical selected-zero
octets and encoding emits canonical packed bytes. For frame 2, native consumes
two bytes but only invokes the objective update when selector equals 5, so both
bytes remain raw and no semantic labels are assigned.

Source discrepancy: pinned wow_messages `world/raid/smsg_update_instance_encounter_unit.wowm:15–36`
and generated Wrath codec, pinned wowdecomp `Ui/InstanceEncounter_C.cpp:251–286`,
and AzerothCore `InstanceScript.cpp::SendEncounterUnit` all say frames 0, 1,
and 2 carry `PackedGuid + u8`. Original-client instructions directly contradict
that for frames 1 and 2; native behavior controls. The shared source-defined
field names are retained only where unambiguous. Native handler does not prove
EOF policy or frame-boundary behavior. Frame selectors above 7 are rejected as
unsupported because native supplies no reviewed body layout.

Eight independent synthetic fixtures `S042-0214-SC-FRAME-0` through
`S042-0214-SC-FRAME-7` cover each native branch. Public tests compare exact
bytes and values, every strict prefix, suffix rejection, unknown selector, and
noncanonical packed-GUID canonicalization; arbitrary input test checks safe
round-trip semantics. Codec: `src/world/messages/group/instance_encounter.rs`.

### `CMSG_GROUP_CHANGE_SUB_GROUP` (C→S declaration)

Native `Script_SetRaidSubgroup` at `.text 0x00573B50..0x00573C8E` writes
opcode `0x027E` at `0x00573C3B`, target name via `CDataStore::PutString`, then
one subgroup `u8`, finalizes, and sends. Pinned wowdecomp
`Ui/RaidInfo_Scripts.cpp::Script_SetRaidSubgroup` and wow_messages
`cmsg_group_change_sub_group.wowm:3–6` agree. AzerothCore
`HandleGroupChangeSubGroupOpcode` reads name then byte; its `< 8` check and
authorization/capacity rules are application policy. Preserve any subgroup
byte and raw name bytes.

Independent synthetic fixture `S042-027E-CS-RAW-SUBGROUP`; public tests cover
exact bytes, every truncation, trailing bytes and arbitrary-input round-trip.
The cached two-literal index hits include native sender `0x00573C3B` and an
unrelated equipment-set error-report call at `CGEquipmentManager::UseEquipmentSet`
`0x005ADDE4`; both are classified. Rust codec:
`src/world/messages/group/change_subgroup.rs`.

### `CMSG_REQUEST_PARTY_MEMBER_STATS` (C→S declaration)

Native `CGPartyInfo::EnableMember` at `.text 0x0052C760..0x0052C83F` writes
opcode `0x027F`, then the member's full GUID, finalizes and sends. Additional
native send paths occur in `CGPartyInfo::AddMember`, `CGRaidInfo::EnableMember`,
`CGRaidInfo::UpdateRoster`, and `CGUnit_C::Disable`. Pinned wowdecomp source
and wow_messages `cmsg_request_party_member_stats.wowm` agree on one `Guid`;
AzerothCore `HandleRequestPartyMemberStatsOpcode` reads `ObjectGuid`. Application
stats refresh behavior is outside this body codec.

Contract: one full little-endian GUID, exact eight-byte body. Independent
synthetic fixture `S042-027F-CS-FULL-GUID`; tests cover exact bytes, all
truncations, suffix and arbitrary input. Rust codec:
`src/world/messages/group/request_member_stats.rs`.

### `CMSG_GROUP_SWAP_SUB_GROUP` (C→S declaration)

Native `Script_SwapRaidSubgroup` at `.text 0x00573C90..0x00573E08` writes
opcode `0x0280`, then first and second names via `CDataStore::PutString`,
finalizes and sends. Pinned wowdecomp `Ui/RaidInfo_Scripts.cpp` and wow_messages
`cmsg_group_swap_sub_group.wowm:3–6` agree on two CStrings in that order.
AzerothCore `HandleGroupSwapSubGroupOpcode` reads two strings, then applies
name normalization and raid/authorization policy, none of which is codec
validity.

Contract: two raw NUL-terminated names; no UTF-8 or arbitrary length rule.
Independent synthetic fixture `S042-0280-CS-TWO-NAMES`; public tests cover
exact bytes, truncations, suffix and arbitrary round-trip. Rust codec shares
`src/world/messages/group/change_subgroup.rs`.

### `SMSG_RAID_GROUP_ONLY` (S→C declaration)

Native `Packet_Group_9` dispatch at `.text 0x006E2E90` maps this opcode to
`.text 0x006E3BBA`, which calls native u32 reader `0x0047B3C0` twice at
`0x006E3BC0` and `0x006E3BCE`; native logic branches on reason values 1–4.
Pinned wowdecomp switch body and AzerothCore `PlayerUpdates.cpp:1409–1412,
1432–1435` corroborate two u32 fields (timer/reason). wow_messages
`smsg_raid_group_only.wowm` only names enum reasons 1/2; it omits native-handled
0/3/4, tracked in `ORACLE-042-RAID-GROUP-ONLY-REASON-CATALOG`. Preserve raw
u32s. Static native handler does not establish EOF or trailing-byte policy.

Contract: exact two-u32 body, eight bytes. Independent synthetic fixtures
`S042-0286-SC-NO-HOMEBIND`, `S042-0286-SC-HOMEBIND-REASON-1`, and
`S042-0286-SC-REASON-4`; final case preserves native-supported reason 4.
Rust codec: `src/world/messages/group/raid_group_only.rs`.

### `CMSG_GROUP_RAID_CONVERT` (C→S declaration)

Native `Script_ConvertToRaid` at `.text 0x00574A00..0x00574AA7` writes opcode
`0x028E` at `0x00574A62`, finalizes, and sends without body fields. Pinned
wowdecomp `Ui/RaidInfo_Scripts.cpp::Script_ConvertToRaid` and wow_messages
`cmsg_group_raid_convert.wowm:1–3` plus generated shared codec agree on empty
body. AzerothCore `HandleGroupRaidConvertOpcode` ignores its packet argument;
this corroborates but does not establish native EOF policy.

Contract: exact empty C→S body; local complete decoder rejects any suffix.
Independent synthetic fixture `S042-028E-CS-EMPTY` and public test are indexed
in `tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`.
Rust codec: `src/world/messages/group/raid_convert.rs`.

### `CMSG_GROUP_ASSISTANT_LEADER` (C→S declaration)

Native `Script_PromoteToAssistant` at `.text 0x00573EF0..0x00573FCE` and
`Script_DemoteAssistant` at `.text 0x00573FD0..0x005740AF` write opcode
`0x028F`, full GUID, then byte `1` or `0`, respectively, before send. Pinned
wowdecomp and wow_messages `cmsg_group_assistant_leader.wowm:3–6` agree. AC
`HandleGroupAssistantLeaderOpcode` reads GUID then `bool`; `ByteBuffer` maps any
positive raw byte to true. Codec keeps raw `u8`, preserving values instead of
normalizing or imposing application policy.

Independent fixtures `S042-028F-CS-SET-TRUE` and
`S042-028F-CS-SET-FALSE` establish native sender outputs; synthetic
`S042-028F-CS-RAW-FF` tests raw preservation beyond native sender values.
Public tests cover exact bytes, truncation, suffix and arbitrary round-trips.
Rust codec: `src/world/messages/group/assistant.rs`.

### `CMSG_SET_SAVED_INSTANCE_EXTEND` (C→S declaration)

Native `Script_SetSavedInstanceExtend` at `.text 0x0050DC10..0x0050DDBF`
writes map u32, difficulty u32, and toggle u8; its two word fields call native
`CDataStore::Put` `0x0047B0A0`, toggle uses byte writer `0x0047AFE0`, then it
finalizes/sends. Pinned wowdecomp agrees. AzerothCore
`CalendarHandler.cpp::HandleSetSavedInstanceExtend` reads two u32 words then
one u8. Pinned wow_messages uses u8 `RaidDifficulty`, making six-byte body;
this is recorded in `ORACLE-042-SAVED-INSTANCE-EXTEND-DIFFICULTY-WIDTH`.

Contract: exact nine bytes; preserve map/difficulty u32 and raw toggle u8.
Native sender writes toggle 0/1; synthetic fixture `S042-0292-CS-RAW-FF`
exercises unknown raw value alongside independent native true/false literals.
Tests cover exact bytes, all truncations, suffix and raw-field round trips.
Rust codec: `src/world/messages/group/instance.rs`.

### `SMSG_INSTANCE_SAVE_CREATED` (`0x02CB`, S→C)

Native nonlocal registration and handler read one raw u32. wowdecomp and
wow_messages agree on one word; AzerothCore writers emit canonical zero, which
is not a codec normalization rule. Independent fixture `S042-02CB-SC-RAW-U32`;
full registration/source trace in [dossier](../../docs/evidence/spec-042-review.md).
Codec: `src/world/messages/group/instance_save_created.rs`.

### `SMSG_RAID_INSTANCE_INFO` (`0x02CC`, S→C)

Native handler reads `count:u32`, then 22-byte records: map u32, difficulty u32,
instance u64, expired u8, extended u8, reset seconds u32. Native 32-byte client
storage stride is not wire record length. wowdecomp and wow_messages agree on
layout; AzerothCore writer emits same fields. Keep all fields raw and check
count feasibility before allocation. Fixtures `S042-02CC-SC-EMPTY` and
`S042-02CC-SC-TWO-RAW-RECORDS`; see [dossier](../../docs/evidence/spec-042-review.md).
Codec: `src/world/messages/group/raid_instance_info.rs`.

### `CMSG_REQUEST_RAID_INFO` (C→S declaration)

Native `Script_RequestRaidInfo` at `.text 0x00500BE0..0x00500C7F` writes opcode
`0x02CD`, finalizes and sends without writing body fields. Pinned wowdecomp
`Ui/ChatFrame_Scripts.cpp::Script_RequestRaidInfo` and wow_messages
`cmsg_request_raid_info.wowm:2–4` agree on an empty body. The generated source
fixture's header case is explicitly tagged Vanilla (`versions = "1.12"`); it is
not used as build-12340 fixture evidence. AzerothCore
`HandleRequestRaidInfoOpcode` accepts an unused packet parameter and reads no
body fields; this corroborates source behavior but does not independently
establish body EOF policy.

Contract: exact empty C→S body; local complete decoder rejects any suffix.
Independent synthetic fixture `S042-02CD-CS-EMPTY` and public boundary test
are in `tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`. Other exact
literal hits are classified in `docs/evidence/spec-042-review.md`.

Rust codec/re-export: `src/world/messages/group/raid_info.rs`.

### `SMSG_GROUP_JOINED_BATTLEGROUND` (`0x02E8`, S→C)

Native raw result word controls optional full GUID: result `-11` and `-12` carry
the GUID; other values carry no GUID. Preserve selector and GUID raw. AzerothCore
writer and pinned wow_messages branch reviewed; three independent fixtures cover
no-GUID and each GUID branch. Codec: `src/world/messages/group/joined_battleground.rs`.

### `SMSG_PARTY_MEMBER_STATS_FULL` (`0x02F2`, S→C)

Same independently selected fields as `0x007E`, preceded by one raw u8, then
packed GUID and u32 mask. Native and AzerothCore confirm this prefix and the
u16 status/zone widths; wow_messages omits prefix and narrows those fields.
Unknown mask bits remain preserved. Fixture
`S042-02F2-SC-LEADING-BYTE-ALL-FIELDS`; per-bit/all-field fixtures and source
review in [dossier](../../docs/evidence/spec-042-review.md). Codec:
`src/world/messages/group/party_member_stats.rs`.

### `SMSG_RAID_INSTANCE_MESSAGE` (`0x02FA`, S→C)

Native body begins with four raw u32 words. Selector `4` adds two raw u8
welcome fields; all other selectors have no extra fields. Unknown selectors
remain raw. Independent fixtures cover ordinary and selector-4 branches.
Native/wowdecomp/source comparison: [dossier](../../docs/evidence/spec-042-review.md).
Codec: `src/world/messages/group/raid_instance_message.rs`.

### `CMSG_RESET_INSTANCES` (C→S declaration)

Native `Script_ResetInstances` at `.text 0x00515630..0x00515697` writes opcode
`0x031D`, finalizes and sends without body fields. Pinned wowdecomp
`Ui/GameUI_Scripts.cpp::Script_ResetInstances`, wow_messages
`cmsg_reset_instances.wowm:1–3` and generated shared codec agree on an empty
body. AzerothCore `InstancePackets.h::ResetInstances::Read` is empty and
`MiscHandler.cpp::HandleResetInstancesOpcode` accepts an unused packet; these
corroborate source behavior but do not establish native EOF policy.

Contract: exact empty C→S body; local complete decoder rejects any suffix.
Independent synthetic fixture `S042-031D-CS-EMPTY` and public tests are in
`tests/fixtures/spec_042/README.md` and `tests/spec_042.rs`. All native literal
hits are classified in `docs/evidence/spec-042-review.md`.

Rust codec/re-export: `src/world/messages/group/instance.rs`.

### `SMSG_INSTANCE_RESET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_instance_reset.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_instance_reset.rs`.

No packet-specific source fixture is used as an expected-byte oracle; the
pinned declaration/codec was compared with the native raw-u32 reader, AzerothCore
writer, and independent local zero/max fixtures.

### `SMSG_INSTANCE_RESET_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_instance_reset_failed.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_instance_reset_failed.rs`.

No packet-specific source fixture is used as an expected-byte oracle; pinned
declaration/codec and AzerothCore writer were compared with the native two-u32
reader and independent local zero/max fixtures.

### `SMSG_UPDATE_LAST_INSTANCE` (`0x0320`, S→C)

Native handler reads one raw u32 map identifier; wowdecomp and wow_messages
agree on width/order, and AzerothCore writes the same word. Preserve values
without map-membership validation. Fixture `S042-0320-SC-MAP-MAX`; codec:
`src/world/messages/group/update_last_instance.rs`.

### `MSG_RAID_TARGET_UPDATE_Client` (C→S declaration)

Native `Script_SetRaidTarget` at `.text 0x00574AB0` writes opcode, one raw
index byte, and full GUID; native roster request sender at `.text 0x0057562B`
writes sentinel `0xFF` only. Public `CmsgRaidTargetUpdate` retains a `u32`
client-header opcode. AzerothCore `HandleRaidTargetUpdateOpcode` reads index
byte, treats `0xFF` as list request, otherwise reads a full GUID.
Pinned wow_messages declaration uses enum selector; codec preserves raw
non-sentinel indices. `RaidTargetIndex` is a validated newtype over `0..=0xFE`,
so `Set` cannot hold request sentinel `0xFF`; construction uses `TryFrom<u8>`.
Its encoded length therefore always agrees with its valid encoding. Contract:
exact one-byte request or nine-byte set body.

Independent fixtures: `S042-0321-CS-REQUEST` and
`S042-0321-CS-SET/RAW-INDEX`; raw unknown index fixture is synthetic. The
public `Set` variant stores a validated `RaidTargetIndex` (`0..=0xFE`), created
with `TryFrom<u8>`, so request sentinel `0xFF` cannot form an invalid set whose
reported size disagrees with encoding. A named regression checks accepted
boundary indices and sentinel rejection.
Rust codec: `src/world/messages/group/raid_target.rs`.

### `MSG_RAID_TARGET_UPDATE_Server` (S→C declaration)

Native `Packet_MSG_RAID_TARGET_UPDATE` at `.text 0x005743B0..0x005744E3`
reads raw marker u8; nonzero clears target state, zero reads setter full GUID,
then repeatedly reads raw index u8 + full GUID until input ends; zero entries
are valid after either branch prefix. AzerothCore `Group::SetTargetIcon` writes
zero + setter + one entry. `SendTargetIconList` writes marker one plus only
nonempty entries, so entry count varies from zero to eight. Pinned wow_messages
declaration instead restricts marker enum and uses fixed eight-entry FULL or
one-entry PARTIAL. See
`ORACLE-042-RAID-TARGET-UPDATE-LAYOUT`; preserve nonzero marker and all raw
entries. Each entry is nine bytes; partial remainder is malformed. Local
complete-body decoding does not claim native EOF behavior.

Independent fixtures cover empty and populated full lists, zero-entry and
populated partial updates, plus eight-entry boundary:
`S042-0321-SC-FULL-EMPTY`, `S042-0321-SC-PARTIAL-EMPTY`, and other
`S042-0321-SC-*` cases. The partial zero-entry literal is the exact nine-byte
setter-only body. Rust codec:
`src/world/messages/group/raid_target.rs`.

### `MSG_RAID_READY_CHECK_Client` (C→S declaration)

Native `CGRaidInfo::SendReadyCheck` at `.text 0x005732B0..0x0057338E`
writes opcode `0x0322` and no body. Pinned wow_messages declares optional
`state: u8`; AzerothCore `HandleRaidReadyCheckOpcode` accepts empty request or
one-byte answer. Codec supports both source-declared shapes and retains raw
state; only empty request is confirmed native client output. Local complete-body
contract rejects inputs longer than one byte.

Fixtures: native-empty `S042-0322-CS-REQUEST`, synthetic one-byte raw state
`S042-0322-CS-ANSWER-RAW`. Codec: `CmsgRaidReadyCheck` in
`src/world/messages/group/raid_ready_check.rs`.

### `MSG_RAID_READY_CHECK_Server` (S→C declaration)

Native receiver `Packet_MSG_RAID_READY_CHECK` at `.text
0x00574D50..0x00574F06` unconditionally reads initiator full GUID. AzerothCore
`HandleRaidReadyCheckOpcode` broadcasts exactly those eight GUID bytes. Pinned
wow_messages declares `optional state_check { Guid guid; u8 state; }`, a
source-only 0-or-9-byte candidate. Its zero-byte form conflicts with native's
required-GUID read; no native state read or matching server writer establishes
the 9-byte form. Implement only the exact 8-byte GUID body; retain the
source-declared 9-byte fixture as a rejected candidate, not an accepted codec
branch. Native handler does not establish EOF behavior.
See `ORACLE-042-RAID-READY-CHECK-OPTIONAL-BLOCK`.

Fixture: `S042-0322-SC-INITIATOR`; rejected source candidate:
`S042-0322-SC-INITIATOR-STATE`. Codec: `SmsgRaidReadyCheck` in
`src/world/messages/group/raid_ready_check.rs`.

### `SMSG_UPDATE_INSTANCE_OWNERSHIP` (`0x032B`, S→C)

Native reads one raw u32; AzerothCore writes boolean state as u32. Preserve
noncanonical words; generated Bool32 panic/restriction is not copied. Independent
false/true/raw/max fixtures and codec are documented in the table, coverage
ledger, and [evidence dossier](../../docs/evidence/spec-042-review.md).

### `SMSG_INSTANCE_DIFFICULTY` (`0x033B`, S→C)

Native receiver reads two raw u32 words. AzerothCore writes the same widths;
wow_messages Bool32 narrowing is not adopted. Independent AC-shaped and raw-max
fixtures and codec are linked from the coverage ledger and
[evidence dossier](../../docs/evidence/spec-042-review.md).

### `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfd_party_lock_info_request.wowm:1–3`.

Native/source review confirms native opcode-only send; see the reviewed codec
contract above. Rust codec is `src/world/messages/group/lfg.rs`, public test is
`lfd_party_lock_info_request_is_native_empty_client_body`, and independent
fixture is `S042-0371-CS-EMPTY`.

### `MSG_PARTY_ASSIGNMENT` (`0x038E`, C→S only)

Native client set/clear senders write role u8, apply u8, then full GUID. Preserve
both bytes raw. Public type is `CmsgPartyAssignment` with client-header opcode
`u32`; native mnemonic `MSG_PARTY_ASSIGNMENT` does not make this one-way codec
bidirectional. No native S→C route is admitted; pinned wowdecomp/wow_messages
client definition agrees, while AzerothCore body path is unavailable. Fixture
`S042-038E-CS-RAW-ASSIGNMENT`; source/literal limits in
[evidence dossier](../../docs/evidence/spec-042-review.md). Codec:
`src/world/messages/group/party_assignment.rs`.

### `SMSG_RESET_FAILED_NOTIFY` (S→C)

The native and wowdecomp callback displays a fixed localized message without
body reads, establishing a valid empty body under the active-handler rule.
Pinned wow_messages and AzerothCore propose a `Map` u32, a lower-priority source
discrepancy that does not override native behavior. Native EOF/trailing-byte
behavior remains untraced. Codec `SmsgResetFailedNotify`; fixture
`S042-0396-SC-RESET-FAILED-NOTIFY-EMPTY`.

### `SMSG_RAID_READY_CHECK_ERROR` (`0x0408`)

Native `CGRaidInfo::OnReadyCheckError` at `0x005725A0..0x005725B3` displays a
fixed UI error and returns without reading body fields; wowdecomp reconstructs
the same active action. AzerothCore has no writer and wow_messages has no
message declaration. The active handler establishes a valid empty body; native
EOF/trailing-byte behavior remains untraced. Codec `SmsgRaidReadyCheckError`;
fixture `S042-0408-SC-RAID-READY-CHECK-ERROR-EMPTY`.

### `SMSG_GROUPACTION_THROTTLED` (`0x0411`)

Native `OnGroupActionThrottled` at `0x006CBE80..0x006CBE93` displays a fixed UI
error and returns without body reads; wowdecomp reconstructs the same action.
AzerothCore has no writer and wow_messages has no matching declaration. The
active handler establishes a valid empty body; native EOF/trailing-byte
behavior remains untraced. Codec `SmsgGroupActionThrottled`; fixture
`S042-0411-SC-GROUPACTION-THROTTLED-EMPTY`.

### `MSG_RAID_READY_CHECK_CONFIRM_Client` (C→S candidate; reviewed catalog-only/nonblocking)

Pinned wow_messages
`wow_message_parser/wowm/world/raid/msg_raid_ready_check_confirm.wowm:1–5` and
generated client codec
`wow_world_messages/src/world/shared/msg_raid_ready_check_confirm_client_tbc_wrath.rs`
declare optional `state: u8`; that source candidate is not admitted for native
build 12340. Native `Script_ConfirmReadyCheck`
(`.text 0x005740C0..0x0057417E`) writes opcode `0x0322` at `0x00574110`,
then its state byte via `CDataStore::Put(u8)` at `0x0057413A..0x00574141`,
and sends through `ClientServices::Send` at `0x0057414D`. Native start requests
also use `0x0322` (`CGRaidInfo::SendReadyCheck`, `.text
0x005732B0..0x0057338E`). Therefore client ready-check answers belong to
`MSG_RAID_READY_CHECK` (`0x0322`), not `0x03AE`.

The exhaustive `0x03AE` literal corpus has four hits: shutdown at `0x00574325`,
initialization/registration at `0x005756EA`, and arguments at `0x0091286F` and
`0x0092AAAB` to local helpers `0x008CFFF0` and `0x008CFF30`. Caller context
stores returned pointers in object fields; neither path has a datastore writer,
message finalization, `ClientServices::Send`, or handler registration.
AzerothCore `Opcodes.cpp:1073` uses `STATUS_NEVER/Handle_NULL` and has no C→S
reader; its Group/GroupHandler writers use the server direction. wow_messages'
CMSG candidate is retained as a source discrepancy, not native admission. Close
C→S as reviewed catalog-only/nonblocking, with no body or empty-body claim;
reopen only on concrete build-12340 sender/body evidence.

### `MSG_RAID_READY_CHECK_CONFIRM_Server` (S→C declaration)

Native receiver `Packet_MSG_RAID_READY_CHECK_CONFIRM` at
`.text 0x005744F0..0x005747CD` reads full player GUID, then checks `IsRead` and
optionally reads one raw u8 state. wowdecomp `Ui/RaidInfo.cpp:Packet_MSG_RAID_READY_CHECK_CONFIRM`
reconstructs this handler. Pinned wow_messages declaration
`wow_message_parser/wowm/world/raid/msg_raid_ready_check_confirm.wowm:9–11`
and generated server codec `wow_world_messages/src/world/shared/msg_raid_ready_check_confirm_server_tbc_wrath.rs`
require GUID+u8; AzerothCore `GroupHandler.cpp:797–800` writes GUID+state.
Native receiver accepts absent state, so codec supports 8-byte and 9-byte
bodies and preserves state byte.

Fixtures: `S042-03AE-SC-GUID` covers native-accepted GUID-only branch;
`S042-03AE-SC-STATE-RAW` covers AC output shape and raw state preservation.
Rust type `SmsgRaidReadyCheckConfirm` lives in
`src/world/messages/group/raid_ready_check.rs`.

### `MSG_RAID_READY_CHECK_FINISHED` (C↔S direction evidence)

Native `CGRaidInfo::CheckReadyCheckTime` at `.text 0x00573390..0x00573664`
writes opcode `0x03C6`, finalizes and sends no body, establishing the native
C→S empty codec. Native `CGRaidInfo::InitializeGame` registers `.text 0x00572560`
as the S→C receive handler. Pinned wowdecomp's
`Packet_MSG_RAID_READY_CHECK_FINISHED` performs the completion action by clearing
ready-check state and signaling the event without reading body fields. Pinned
AzerothCore's `WorldSession::HandleRaidReadyCheckFinishedOpcode` constructs
`WorldPacket(MSG_RAID_READY_CHECK_FINISHED)` without writes and broadcasts it;
`WorldPacket`/`ByteBuffer` evidence establishes zero-byte output. Together these
establish the S→C empty body under the active-handler rule. Native trailing-byte
and EOF behavior remain untraced. Pinned wow_messages 3.3.5 declares C→S only
and has no SMSG codec.

Independent fixtures `S042-03C6-CS-EMPTY` and
`S042-03C6-SC-EMPTY` cover each accepted direction. Public tests
exercise exact empty read/write and suffix rejection under the crate's
complete-body contract. `CmsgRaidReadyCheckFinished` and
`SmsgRaidReadyCheckFinished` are in
`src/world/messages/group/raid_ready_check.rs`.

### `SMSG_SET_PHASE_SHIFT` (S→C declaration)

Native dispatch trace and pinned-source comparison confirm one raw `u32`; see
the reviewed codec contract above. Codec: `src/world/messages/group/phase_shift.rs`.
Independent fixture: `S042-047C-SC-RAW-U32`.

### `MSG_SET_RAID_DIFFICULTY_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_set_raid_difficulty.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_set_raid_difficulty_client.rs`.

No packet-specific source fixture is used as an expected-byte oracle; pinned
declaration/codec was compared with the native one-u32 sender and independent
local fixture `S042-04EB-CS-RAW-U32`.

### `MSG_SET_RAID_DIFFICULTY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_set_raid_difficulty.wowm:7–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_set_raid_difficulty_server.rs`.

No packet-specific source fixture is used as an expected-byte oracle; pinned
declaration/codec and AzerothCore writer were compared with the native three-u32
receiver and independent local fixture `S042-04EB-SC-RAW-WORDS`.

### `SMSG_CORPSE_NOT_IN_INSTANCE` (S→C)

The native shared-dispatch branch and wowdecomp handler display the fixed
corpse-instance error without body reads. Pinned wow_messages declares an empty
body and AzerothCore sends zero bytes. These active-handler and sender paths
establish a valid empty body; native EOF/trailing-byte behavior remains
untraced. Codec `SmsgCorpseNotInInstance`; fixture
`S042-0506-SC-CORPSE-NOT-IN-INSTANCE-EMPTY`.
