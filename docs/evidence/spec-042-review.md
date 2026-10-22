# SPEC-042 final native/source review

**Status: implementation and evidence review complete; archived with SPEC-042.**
Forty-nine opcode slots have codecs covering 54 direction-specific contracts;
nine slots have bounded catalog-only dispositions (`0x0070`, `0x0075`, `0x0077`,
`0x007C`, `0x0396`, `0x0408`, `0x0411`, `0x0415`, `0x0506`). Two additional
directions (C→S `0x03AE` and C→S `0x03DF`) have bounded catalog-only
dispositions without body claims. S→C `0x03C6` is implemented as empty under a
narrow, explicitly user-approved AzerothCore evidence exception; native
registration establishes direction only, not body length or EOF behavior. The
complete 58-row scope matrix, row-level native/source decisions, conditional
layouts, and fixture IDs are in the [archived spec](../../specs/implemented/SPEC-042-groups-and-raids.md),
[coverage ledger](../../specs/COVERAGE.md), and
[fixture index](../../tests/fixtures/spec_042/README.md). All 1,561 exact
native literal hits across 58 rows are classified. Source discrepancies and
bounded exceptions are tracked by `ORACLE-042-*` records. Local `make check`
passes; hosted CI and fuzz assurance remain unavailable.

Pins: original WoW 3.3.5a build-12340 PE SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
`.text` SHA-256 `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`;
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## Confirmed native traces and candidate corrections

- **`0x006F SMSG_GROUP_INVITE`, S→C.** Original-client registration
  `0x006E8549` maps opcode `0x006F` to `0x006DF1A0..0x006DF2AB`. Instructions
  `0x006DF1B6` read raw status `u8`; `0x006DF1BB..0x006DF1C3` call
  `CDataStore::GetString` with a 48-byte local buffer; `0x006DF1D3..0x006DF1D8`
  read dungeon-type `u32`; `0x006DF1DE..0x006DF1F2` read count `u8`; the
  positive-count loop `0x006DF230..0x006DF246` reads one `u32` per entry;
  `0x006DF24C..0x006DF256` read final `u32`. The display branch tests status
  for zero/nonzero; it does not validate enum membership. Pinned wowdecomp
  `Player_C.cpp::Packet_SMSG_GROUP_INVITE` agrees. Pinned wow_messages
  `smsg_group_invite.wowm:14–27` and generated Wrath reader omit the repeated
  `count × u32` list and model the three fixed tail fields as optional. Pinned
  AzerothCore `GroupHandler.cpp:169–177,229–237` writes the fixed fields with
  count zero; source agrees only for that branch and does not evidence positive
  count. Discrepancy recorded as ORACLE-042-GROUP-INVITE-DUNGEON-COUNT. Native
  48-byte string destination is not a wire cap. Body formula is one status byte
  plus CString bytes including NUL, dungeon-type u32, count byte, `4*count`
  list bytes, and trailing u32; codec checks count/list/suffix feasibility
  before allocation. Fixtures `S042-006F-SC-ZERO-DUNGEONS` and
  `S042-006F-SC-MULTIPLE-DUNGEONS` independently cover zero and two entries,
  statuses `0` and unknown nonzero `0xA5`, and raw non-UTF-8 name byte. Tests
  cover both layouts, every fixture prefix, trailing bytes, count maximum and
  max-plus-one construction. Native code does not establish EOF policy.
- **`0x006E CMSG_GROUP_INVITE`, C→S.** Original-client disassembly traces
  `CGPlayer_C::GroupInvite` at `.text 0x006D4300..0x006D43B3`. The sender writes
  opcode `0x006E` (`0x006D4345`), calls `CDataStore::PutString`
  (`0x0047B300`) with its name argument (`0x006D4369..0x006D436D`), then calls
  the four-byte `CDataStore::Put(u32)` (`0x0047B0A0`) with its second argument
  (`0x006D4372..0x006D4379`), and finalizes/sends. Native helper
  `0x0047B300` computes string length plus one and copies that span, including
  NUL; no native length cap is shown. Pinned wowdecomp
  `Object/ObjectClient/Player_C.cpp::CGPlayer_C::GroupInvite` agrees. Pinned
  wow_messages `cmsg_group_invite.wowm:7–12` and Wrath codec define CString then
  `u32` for 3.3.5. AzerothCore `GroupHandler.cpp:64–68` reads a CString then
  skips `u32`; `ByteBuffer.h:291–294,415` and `ByteBuffer.cpp:77–89` confirm
  source mechanics, with application UTF-8 validation not adopted as protocol
  validity. Independent synthetic fixture `S042-006E-CS-NAME-RAW-WORD` is
  `41 65 72 69 6E 00 D4 C3 B2 A1`; public tests cover exact bytes/length,
  every strict prefix, trailing bytes, and arbitrary input. Cached all-literal
  index reports 65 hits; complete hit-by-hit disposition is recorded in the
  final literal-closure section below.
- **`0x0071 SMSG_GROUP_CANCEL`, S→C.** Native registration at
  `0x006E855A` maps to `OnGroupCancel` (`0x006CBD10..0x006CBD32`). Instructions
  `0x006CBD19..0x006CBD1F` pass a 48-byte local buffer to `CDataStore::GetString`
  (`0x0047B480`), then `0x006CBD24` displays its contents. Native helper
  `0x0047B480..0x0047B55D` checks/read-copies bytes through `0x0047B290`, stops
  on NUL, and updates the datastore cursor; the branch for a full destination
  is not a wire-validity rule. The body contract implemented is one raw
  NUL-terminated string, with strict complete-body EOF imposed by this crate,
  not claimed as native EOF behavior. No matching wow_messages declaration or
  AzerothCore writer exists at the pinned revisions. Pinned wowdecomp
  `Object/ObjectClient/Player_C.cpp::Packet_SMSG_GROUP_CANCEL` at the same
  address reconstructs `GetString(name, sizeof(name))`, confirming the trace.
  Independent synthetic fixture `S042-0071-SC-NAME-RAW` uses
  `80 42 00`; tests assert raw-byte preservation, length, every prefix, and
  trailing rejection. Its `0x80` value is not a capture or claim about normal
  names. The 48-byte native destination is not imposed as a codec cap.
- **`0x0073 CMSG_GROUP_DECLINE`, C→S.** Native
  `CGPlayer_C::DeclineGroup` (`0x006D44D0..0x006D4532`) puts opcode `0x73`
  (`0x006D44D9`), calls `ClientServices::Send2` (`0x006D4504`) without another
  field write, then returns. Pinned wowdecomp `Player_C.cpp::DeclineGroup`
  reconstructs the same opcode-only body. AzerothCore
  `WorldSession::HandleGroupDeclineOpcode` (`Handlers/GroupHandler.cpp:332`)
  ignores its body; pinned wow_messages `cmsg_group_decline.wowm:3–5` and
  generated `cmsg_group_decline_vanilla_tbc_wrath.rs::size_without_header` also
  specify zero bytes. These sources agree with native sender. Fixture
  `S042-0073-CS-EMPTY` is the empty body and test rejects a byte suffix.
- **`0x0074 SMSG_GROUP_DECLINE`, S→C.** Native registration at
  `0x006E8568` in `CGPlayer_C::Initialize` maps to `OnGroupDecline`
  (`0x006CBD40..0x006CBD6A`). The receiver passes
  `char name[48]` to `0x0047B480`, then calls the display helper with that
  string. Pinned wowdecomp `Packet_SMSG_GROUP_DECLINE` agrees. AzerothCore
  `GroupHandler.cpp::HandleGroupDeclineOpcode`, lines 348–350, writes exactly
  `GetPlayer()->GetName()` as a NUL-terminated string. Pinned wow_messages
  `smsg_group_decline.wowm:3–7` and generated shared codec agree on CString
  order, but generated reader additionally imposes 1..=256 bytes and UTF-8;
  neither restriction is established by native instructions. Local contract
  retains raw name bytes, no application name rules, and uses exact complete
  body decoding by shared crate contract (native unread-suffix/EOF behavior is
  unknown). Independent fixture `S042-0074-SC-NAME` is `4C 79 73 00`; tests
  cover exact bytes/length, each prefix, and suffix rejection.
- **`0x0072 CMSG_GROUP_ACCEPT`, C→S.** Native build-12340
  `CGPlayer_C::AcceptGroup` (`.text` `0x006D4450..0x006D44C1`) constructs
  opcode `0x72` at `0x006D4459`, then loads the sole argument from
  `[ebp+8]` (`0x006D447D..0x006D4480`) and passes it through the same
  helper `0x0047B0A0` (`0x006D4481..0x006D4486`). Native helper
  `0x0047B0A0..0x0047B0F0` reserves/writes exactly four bytes at
  `0x0047B0E4` and advances its cursor by four at `0x0047B0E7`; x86 store
  order is little-endian. The sender finalizes and sends at
  `0x006D4489..0x006D4494`. Pinned wowdecomp
  `Object/ObjectClient/Player_C.cpp::CGPlayer_C::AcceptGroup` at `0x006D4450`
  independently reconstructs `msg.Put(static_cast<uint32_t>(CMSG_GROUP_ACCEPT))`
  followed by `msg.Put(roles)` (`// VERIFY: c3f83a27 manual`). Pinned AzerothCore
  `src/server/game/Handlers/GroupHandler.cpp::HandleGroupAcceptOpcode`, lines
  240–243, consumes `recvData.read_skip<uint32>()`. Pinned wow_messages
  `wow_message_parser/wowm/world/social/cmsg_group_accept.wowm:5–7` and
  `wow_world_messages/src/world/wrath/cmsg_group_accept.rs:13–23, 66–68`
  instead specify and implement an empty body. Native sender, reconstruction,
  and receiver agree on one little-endian raw roles `u32`; the wow_messages
  empty-body candidate is a source discrepancy, not native truth. The codec
  preserves every role bit. Independent fixture `S042-0072-CS-ROLES-U32`
  uses literal bytes `D4 C3 B2 A1` for roles `0xA1B2C3D4`; strict truncation,
  trailing-byte, encode/decode and arbitrary-input checks live in
  `tests/spec_042.rs`. The captured code establishes sender body and direction;
  it does not establish role semantics or application eligibility.
- **`0x0397 SMSG_REAL_GROUP_UPDATE`, S→C.** Registration at
  `0x006E85C2` maps to `Packet_SMSG_REAL_GROUP_UPDATE` (`0x006CC300`). Native
  reads `u8 flags`, `u32 count`, and a full `u64 leader GUID`, then branches on
  `flags & 0x02`. wowdecomp
  `Object/ObjectClient/Player_C.cpp::Packet_SMSG_REAL_GROUP_UPDATE` agrees.
  The exhaustive two-hit report contains only registration (`0x006E85BD`,
  called at `0x006E85C2`) and shutdown clear (`0x006CE5A1`); neither is a
  sender/body path. The row is not catalog-only. No matching wow_messages body
  or AzerothCore writer was found in the inspected paths.
- **`0x03DD CMSG_PARTY_SILENCE` and `0x03DE CMSG_PARTY_UNSILENCE`, C→S.**
  Native client senders `CGPlayer_C::SilencePlayer` (`0x006D45B0`) and
  `UnSilencePlayer` (`0x006D4640`) each write full `u64 GUID` plus `u8` value.
  Preserve raw octet in codec; native Boolean call sites do not establish
  receive-side rejection of other values. AzerothCore marks both
  `STATUS_NEVER`/`Handle_NULL`; wow_messages has no matching layouts. The
  pinned client sender is positive body/direction evidence. All six `0x03DD`
  hits are classified: sender at `0x006D45B9`; three immediates at
  `0x004E2CEB`, `0x004E2CF6`, and `0x004E2D0C` are spell-visual record ID 989
  (`0x3DD`) in `CGlueMgr::AttachCharacterSelectVisuals` (`0x004E2CE0`), confirmed
  by wowdecomp `CharacterSelection.cpp::AttachCharacterSelectVisuals` and
  `GetRecord(989)`; `0x00755817` is a source-line argument in
  `ATTACKROUNDINFO::Unpack`'s object-lookup call; `0x00936553` is the same
  file/line/object-helper argument pattern in an unnamed local function block,
  not packet serialization or send. The sole `0x03DE` hit is its sender at
  `0x006D4649`; no other opcode literal hit remains.
- **`0x03DF MSG_NOTIFY_PARTY_SQUELCH`, S→C receive path.** Native handler
  registration at `0x0057571F` maps to `CGRaidInfo__OnPlayerSquelched`
  (`0x005725C0..0x00572602`), which reads one `u32` and selects one of two UI
  errors. wowdecomp `Ui/RaidInfo.cpp::Packet_MSG_NOTIFY_PARTY_SQUELCH` agrees.
  AzerothCore has `Handle_NULL`; wow_messages has no body. No client sender or
  server writer was established, so this trace proves the native receive path,
  not bidirectional MSG support or server emission. The complete five-hit
  corpus is reviewed below; the three non-lifecycle hits are local helper
  arguments/byte-fill length, not packet paths. The reverse candidate is closed
  as reviewed catalog-only/nonblocking, without a C→S body or empty-body claim.
- **`0x03F6 SMSG_ECHO_PARTY_SQUELCH`, S→C.** Native registration at
  `0x00575732` maps to `CGRaidInfo__OnEchoSquelch` (`0x00572610..0x00572687`),
  reading full `u64 GUID` then `u32` state. wowdecomp
  `Ui/RaidInfo.cpp::Packet_SMSG_ECHO_PARTY_SQUELCH` agrees. No matching
  wow_messages body or AzerothCore writer was found in inspected paths.
- **`0x0408 SMSG_RAID_READY_CHECK_ERROR` and `0x0411
  SMSG_GROUPACTION_THROTTLED`, S→C.** Native handlers
  `CGRaidInfo__OnReadyCheckError` (`0x005725A0..0x005725B3`) and
  `OnGroupActionThrottled` (`0x006CBE80..0x006CBE93`) display fixed local UI
  errors and perform no datastore reads. This does not establish empty-body
  validity, packet-boundary behavior, or EOF policy. Bounded no-codec reviews
  below record candidate catalog-only/nonblocking dispositions for both; do not
  add empty-body codecs from these handlers.

## Superseded interim research checkpoint

This section preserves findings from an interim review stage. Its former
"open" and "pending" statements are superseded by the final owner-wide closure
below, archived SPEC-042, and current fixture index. They are not outstanding
evidence or implementation blockers.

- **`0x007D SMSG_GROUP_LIST`.** Native/wowdecomp
  `Packet_SMSG_GROUP_LIST` (`0x006D8870`) reads four leading octets
  (`groupType`, subgroup, assignments, roles); if `groupType & 0x08`, it reads
  `lfgFlags:u8` and `lfgSlot:u32`; then full group GUID, sequence `u32`, member
  count `u32`, member records, and full leader GUID. Each member is bounded
  `CString` into a 48-byte buffer, full GUID, online/subgroup/assignment/role
  octets. If member count is nonzero, tail is loot-method `u8`, master GUID,
  threshold `u8`, dungeon difficulty `u8`, raid difficulty `u8`, and dynamic
  difficulty `u8`. The wow_messages 3.3.5 declaration omits the conditional
  LFG pair. Native storage uses fixed 40-member arrays without a safe wire
  rejection path; do not convert that native memory behavior into an arbitrary
  codec cap. Count feasibility must be checked against input before allocating
  or iterating. Final branch, source, and malformed-input review is recorded in
  archived SPEC-042 and `tests/spec_042.rs`.
- **`0x007E SMSG_PARTY_MEMBER_STATS` and `0x02F2
  SMSG_PARTY_MEMBER_STATS_FULL`.** Native `HandlePartyMemberStats`
  (`0x006CF9B0..0x006CFE61`) confirms each mask bit is tested independently,
  status uses `u16`, zone uses `u16`, both aura blocks use a `u64` mask followed
  by one `u32` and one `u8` for every set bit among 64 positions, and pet name
  is read with an 80-byte destination. `0x02F2` has an additional leading `u8`
  before packed GUID and mask. wowdecomp `Packet_HandlePartyMemberStats`
  (`0x006CF9B0`) agrees on order/widths; AzerothCore
  `Handlers/GroupHandler.cpp::BuildPartyMemberStatsChangedPacket` and full
  response writer agree on status/zone/aura widths. The current candidate
  appendix's status `u8`, zone `u32`, and missing full-response prefix are
  wrong. Native reads pet name into an 80-byte destination, but this does not
  establish a wire maximum; local codec imposes none. Final source comparison
  and branch fixtures are recorded in archived SPEC-042. Exact aura-mask
  boundary fixtures cover zero and all 64 records (`S042-007E-SC-AURA-COUNT-ZERO`,
  `S042-007E-SC-AURA-COUNT-64`).
- **`0x0321 MSG_RAID_TARGET_UPDATE`.** Native receiver
  `Packet_MSG_RAID_TARGET_UPDATE` (`0x005743B0`) reads a leading `u8` mode.
  Nonzero mode clears prior targets and reads zero or more `u8 index + u64 GUID`
  pairs to body end. Zero mode reads a full setter GUID, then zero or more such
  pairs. Native client sender `RaidInfo_Scripts.cpp::Script_SetRaidTarget`
  writes `u8 index + full GUID`; joining a group also sends a one-byte `0xFF`
  reset. Native reader accepts zero entries after either full-list marker or
  partial setter prefix. Final direction-specific native/source comparison is
  recorded in archived SPEC-042 and `ORACLE-042-RAID-TARGET-UPDATE-LAYOUT`;
  the setter-only nine-byte body is covered by
  `S042-0321-SC-PARTIAL-EMPTY`. AzerothCore
  `GroupHandler.cpp::HandleRaidTargetUpdateOpcode` and `Groups/Group.cpp`
  writer findings are recorded there.
- **`0x0322 MSG_RAID_READY_CHECK`.** Native server-to-client reader
  `Packet_MSG_RAID_READY_CHECK` (`0x00574D50`) reads one full GUID; matching
  AzerothCore writer emits only that GUID. Native client sender
  `CGRaidInfo::SendReadyCheck` sends empty body; client answer sender
  `RaidInfo_Scripts.cpp::Script_ConfirmReadyCheck` sends one `u8`. Thus C→S
  has empty-start and one-octet-answer forms. The wow_messages optional S→C
  block proposes zero or nine bytes, but zero conflicts with native's required
  GUID read and neither native nor matching AC writer establishes the 9-byte
  GUID+state form. Implement only the exact 8-byte GUID; retain the 9-byte
  fixture as a rejected source candidate. Native code does not establish
  suffix/EOF behavior.
- **`0x03C6 MSG_RAID_READY_CHECK_FINISHED`.** At this interim checkpoint,
  native client sender `CGRaidInfo::CheckReadyCheckTime` sent an empty body, and
  registered native receiver `Packet_MSG_RAID_READY_CHECK_FINISHED`
  (`0x00572560`) read no fields. Registration establishes S→C direction only.
  The prior catalog-only disposition is superseded by the later explicit user
  approval recorded in the final comparison below: accept AzerothCore's empty
  S→C broadcast under a bounded source exception, without claiming native body
  length, empty-body validity, or EOF behavior.
- **`0x04EB MSG_SET_RAID_DIFFICULTY`.** Native client sender
  `Script_SetRaidDifficulty` writes one `u32`; native shared receiver branch
  reads `u32 difficulty`, `u32 unknown`, `u32 inGroup` for server-originated
  form. Final direction-specific contract and AzerothCore/wow_messages
  comparisons are recorded in archived SPEC-042 and
  `ORACLE-042-SET-RAID-DIFFICULTY-RAW-WORDS`.

## Bounded no-codec disposition: `0x0415 CMSG_EXPIRE_RAID_INSTANCE`

The cached build-12340 handler map has no receiver registration for `0x0415`;
the focused native query has no protocol-context candidate, handler, or related
send call. Its three exact-value immediate hits are all inside
`SStrCmpGetNextTextUpper` (`0x0076E8D0`), a local text-character mapping helper:
`0x0076E9CD` compares a character value against `0x0410..=0x0415`,
`0x0076EA01` returns mapped `0x0415` for two special text-character branches,
and `0x0076EB41` maps a special local character code to that same value.
None is a packet-construction or handler-registration path. This accounts for
all three cached all-literal hits; the other index categories contain no
protocol-context endpoint.

Pinned AzerothCore catalogs the row as `STATUS_NEVER`/`Handle_NULL` and has no
body reader/writer in the inspected game sources. Pinned wow_messages has no
matching declaration. Pinned wowdecomp has the opcode enum value but no client
sender/receiver use. Keep the legacy C→S catalog metadata, no payload codec, and
no empty-body claim. This is a bounded build-12340 no-endpoint disposition;
reopen on concrete sender, receiver, or body evidence.

## Bounded no-codec disposition: `0x0408 SMSG_RAID_READY_CHECK_ERROR`

The native handler map registers `0x0408` at `0x0057570F` to
`CGRaidInfo__OnReadyCheckError` (`0x005725A0..0x005725B3`); the complete
function displays a fixed local UI error and reads no body fields. Shutdown
clears it at `0x00574339`. The 39 exact-value immediate hits are accounted for:
those two registration/clear operands are the protocol-related references;
all other 37 are stack-size, pointer/stride/compression arithmetic, local
bitmask/assertion values, or arguments to non-network graphics/game helpers
(the `0x006959DF..0x0069D442` hits occur in local indirect graphics dispatch).
No other handler registration or client send endpoint is present in the
focused report. AzerothCore catalogs the opcode `STATUS_NEVER` and has no
writer; wow_messages has no declaration; wowdecomp has only the receiver path.
Preserve S→C catalog metadata and add no codec or empty-body claim. Native
instruction trace proves no body reads, not accepted body length, packet
boundary, or EOF behavior.

## Bounded no-codec disposition: `0x0411 SMSG_GROUPACTION_THROTTLED`

The native handler map registers `0x0411` at `0x006E8DD9` to
`OnGroupActionThrottled` (`0x006CBE80..0x006CBE93`); the complete function
only displays a fixed local UI error and reads no body fields. Shutdown clears
the registration at `0x006CEA53`. The third exact-value hit at `0x00412933`
is a local helper returning `0x0411`; it is not a network call. These are all
three all-literal hits. AzerothCore catalogs the opcode `STATUS_NEVER` with no
writer; wow_messages has no declaration; wowdecomp has no sender. Preserve S→C
catalog metadata, add no body codec or empty-body claim, and reopen on concrete
body-layout evidence. This disposition does not establish accepted packet
length or EOF behavior.

## Native-backed party-squelch codecs (partial)

All native evidence below is from the pinned build-12340 image listed above;
all reference checks use wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`
and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.

- **`0x03DD CMSG_PARTY_SILENCE`, C→S.** Native
  `CGPlayer_C::SilencePlayer` is `.text 0x006D45B0..0x006D4631`.
  `0x006D45B9` places opcode `0x03DD`; `0x006D45DB` initializes the datastore;
  `0x006D45E0..0x006D45EB` passes the two halves of the target GUID to
  `CDataStore::PutGuid` (`0x0047B100`), whose implementation writes two
  little-endian dwords/eight bytes (`0x0047B141..0x0047B14E`);
  `0x006D45F0..0x006D45F7` passes the final argument to
  `CDataStore::Put(u8)` (`0x0047AFE0`), which stores one byte and advances by
  one (`0x0047B021..0x0047B027`). It finalizes/sends at `0x006D4603`.
  wowdecomp `Object/ObjectClient/Player_C.cpp::SilencePlayer` at offset
  `0x006D45B0` reconstructs opcode, full GUID and `uint8_t` in this order.
  Pinned wow_messages has no matching declaration or codec. AzerothCore
  `Opcodes.cpp:1120` catalogs `STATUS_NEVER/Handle_NULL`; no body reader exists
  in its game sources. That server disposition does not invalidate the native
  client sender. The codec preserves all octet values; native bool call sites
  do not establish a receiver-side restriction. Fixture
  `S042-03DD-CS-GUID-RAW-OCTET` independently encodes GUID
  `0x0102030405060708` followed by `0xA5`.
- **`0x03DE CMSG_PARTY_UNSILENCE`, C→S.** Native
  `CGPlayer_C::UnSilencePlayer` is `.text 0x006D4640..0x006D46C1` and repeats
  the same full-GUID plus one-byte layout, with opcode `0x03DE` at
  `0x006D4649`. wowdecomp `Object/ObjectClient/Player_C.cpp::UnSilencePlayer`
  agrees. Pinned wow_messages has no matching declaration or codec;
  AzerothCore `Opcodes.cpp:1121` catalogs `STATUS_NEVER/Handle_NULL` and has no
  body reader. Fixture `S042-03DE-CS-GUID-RAW-OCTET` independently uses a
  different full GUID and zero final octet.
- **`0x03DF MSG_NOTIFY_PARTY_SQUELCH`, native S→C receiver only.** Native
  registration at `0x0057571F` maps to
  `CGRaidInfo__OnPlayerSquelched` (`.text 0x005725C0..0x00572602`). The handler
  calls `CDataStore::Get(u32)` at `0x005725CB`; helper `0x0047B3C0` checks and
  reads exactly four bytes (`0x0047B3C6..0x0047B3E6`). Its zero/nonzero branch
  selects a local UI error; this does not imply an enum or boolean wire rule.
  wowdecomp `Ui/RaidInfo.cpp::Packet_MSG_NOTIFY_PARTY_SQUELCH` at
  `0x005725C0` confirms the `u32`. Pinned wow_messages has no declaration or
  codec. AzerothCore `Opcodes.cpp:1122` catalogs `Handle_NULL`, with no body
  reader/writer in inspected game sources.

  All five exact literal hits are classified: `0x0057571A` is the native
  receive-handler registration operand and `0x00574343` its shutdown clear.
  `0x00769402` is passed as byte-fill length to helper `0x0040BB80` after local
  buffer setup. `0x00424BBB` is a scalar argument to local helper `0x0042E3D0`
  from `SFile__OpenEx`; `0x009C5E25` is an argument to local helper `0x004284B0`
  in an unnamed local block. Neither helper call is a packet send, body reader,
  or handler registration; no broader semantic claim is made from the numeric
  collision. The focused reports have no client sender candidate, wow_messages
  has no body declaration/codec, and AzerothCore has no client-body reader or
  server writer in inspected game sources. Close C→S as reviewed
  catalog-only/nonblocking without claiming universal nonexistence or an empty
  body. Fixture `S042-03DF-SC-RAW-U32` encodes raw value `0xA1B2C3D4`.
- **`0x03F6 SMSG_ECHO_PARTY_SQUELCH`, S→C.** Native registration at
  `0x00575732` maps to `CGRaidInfo__OnEchoSquelch`
  (`.text 0x00572610..0x00572687`). It calls `CDataStore::GetGuid`
  (`0x0047B400`) at `0x00572620`, which reads eight bytes, then
  `CDataStore::Get(u32)` (`0x0047B3C0`) at `0x0057262B`, which reads four.
  wowdecomp `Ui/RaidInfo.cpp::Packet_SMSG_ECHO_PARTY_SQUELCH` confirms full GUID
  then `u32`. Pinned wow_messages has no declaration or codec; AzerothCore
  `Opcodes.cpp:1145` catalogs the server opcode but no writer was found in
  inspected game sources. All four exact literals are classified: lifecycle
  registration at `0x0057572D` and shutdown clear at `0x0057434D`; `0x0072CF7A`
  is the `__LINE__` argument in `PetNameChangeHandler`'s object lookup
  (`Unit_C.cpp:557–558`); `0x00936609` is a line-number argument adjacent to
  the same file-path/helper call pattern in an unnamed local block, followed
  by local object-field updates, not packet output. Fixture
  `S042-03F6-SC-GUID-RAW-U32` independently encodes full GUID
  `0x0102030405060708` and raw state `0xA1B2C3D4`.

All four bodies have public complete-body codecs, exact-length checks,
independent synthetic fixtures, strict-prefix/trailing rejection, and
arbitrary-input round-trip checks in `tests/spec_042.rs`. They are not packet
captures and establish no native EOF or frame-boundary policy.

## `0x02CD CMSG_REQUEST_RAID_INFO` native/source comparison and hit review

Native `Script_RequestRaidInfo` at `.text 0x00500BE0..0x00500C7F` writes
`0x02CD` through `CDataStore::Put(u32)` at `0x00500C18..0x00500C25`, then
finalizes/sends without any body write. Pinned wowdecomp
`Ui/ChatFrame_Scripts.cpp::Script_RequestRaidInfo` independently reconstructs
`Put(CMSG_REQUEST_RAID_INFO)`, `Finalize`, and `Send2`. Pinned wow_messages
`world/raid/cmsg_request_raid_info.wowm:2–4` and
`world/shared/cmsg_request_raid_info_vanilla_tbc_wrath.rs` specify an empty
body. Its attached packet fixture includes a Vanilla-only header case
(`versions = "1.12"`), so local `S042-02CD-CS-EMPTY` is separately constructed.
AzerothCore `GroupHandler.cpp::HandleRequestRaidInfoOpcode` at lines 1137–1140
ignores its packet parameter and sends raid info; this is source corroboration,
not proof of native EOF acceptance.

The cached all-literal index reports four exact `0x02CD` hits; all are
classified here. `0x00500C18` in `Script_RequestRaidInfo` is the native opcode
write. `0x0052C529` in `CGPartyInfo__OnChangePlayerDifficultyResult` is passed
to `CGGameUI__DisplayError` (`0x005216F0`) as a local error selector.
`0x005DDF55` in `CGTradeSkillInfo__RefreshList` is passed as the requested
allocation size to `SMemAlloc` (`0x0076E540`) in a local allocation path.
`0x006E3401` in `OnPlayerEvent` is passed to `ClntObjMgrObjectPtr`
(`0x004D4DB0`) as a local object-manager lookup argument; no packet writer,
handler registration, or send call is involved in that use. These latter
three are numeric collisions, not additional `0x02CD` packet endpoints.
The codec is exact-empty and rejects suffixes under the crate's complete-body
contract; static native code does not prove packet boundaries or EOF policy.

## `0x031D CMSG_RESET_INSTANCES` native/source comparison and hit review

Native `Script_ResetInstances` at `.text 0x00515630..0x00515697` writes opcode
`0x031D` at `0x00515639`, initializes the datastore, then finalizes/sends at
`0x00515667` without writing body fields. Pinned wowdecomp
`Ui/GameUI_Scripts.cpp::Script_ResetInstances` independently reconstructs the
opcode-only request. Pinned wow_messages
`world/raid/cmsg_reset_instances.wowm:1–3` and
`world/shared/cmsg_reset_instances_vanilla_tbc_wrath.rs` specify zero body
bytes. AzerothCore `InstancePackets.h::ResetInstances::Read` is empty, and
`MiscHandler.cpp::HandleResetInstancesOpcode` at line 1255 accepts an unused
packet; this does not establish native packet-boundary or EOF behavior.

The cached all-literal index reports two exact-value hits. `0x00515639` is the
native sender opcode write. `0x00575910` in the local `SMemAlloc` call at
`0x0057591C` is the allocation-size argument for a 797-byte local buffer, not
an opcode send/registration/body read. This classifies both indexed hits.
Independent synthetic fixture `S042-031D-CS-EMPTY` is empty; the public test
asserts exact zero length and rejects a suffix.

## `0x007B CMSG_GROUP_DISBAND` native/source comparison (literal closure complete)

Native `CGPlayer_C::LeaveGroup` at `.text 0x006D4540..0x006D45A2` places
opcode `0x007B` at `0x006D4549`, constructs the datastore, then finalizes/sends
at `0x006D4574` without a body write. Pinned wowdecomp
`Object/ObjectClient/Player_C.cpp::LeaveGroup` agrees. Pinned wow_messages
`world/social/cmsg_group_disband.wowm:1–3` and
`world/shared/cmsg_group_disband_vanilla_tbc_wrath.rs` specify an empty body.
AzerothCore `GroupHandler.cpp::HandleGroupDisbandOpcode` at line 490 accepts
an unused packet parameter. This supports the exact empty sender body, but does
not establish native EOF policy.

The cached all-literal index lists 36 exact-value hits; `0x006D4549` is the
protocol sender write. All remaining references are classified in the complete
literal-hit review below. Independent synthetic fixture
`S042-007B-CS-EMPTY` and public exact-empty/suffix rejection test are indexed in
`tests/fixtures/spec_042/README.md`.

## `0x0078 CMSG_GROUP_SET_LEADER` native/source comparison

Native `Script_PromoteToLeader` at `.text 0x00573E10..0x00573EE2` obtains a
player GUID from the selected name, and, on the nonzero-GUID branch, writes
opcode `0x0078` at `0x00573E7B`, then calls `CDataStore::PutGuid`
(`0x0047B100`) at `0x00573EA4`; the helper stores low/high GUID dwords for an
eight-byte little-endian field. It finalizes/sends at `0x00573EB0` and
`0x00573ED4`. Pinned wowdecomp `Ui/RaidInfo_Scripts.cpp::Script_PromoteToLeader`
reconstructs opcode then `guid.m_guid`. Pinned wow_messages
`world/social/cmsg_group_set_leader.wowm:3–5` and generated shared codec use
one `Guid`, whose codec reads/writes eight little-endian bytes. AzerothCore
`GroupHandler.cpp::HandleGroupSetLeaderOpcode` reads `ObjectGuid`; pinned
`ObjectGuid.cpp::operator>>` calls `buf.read<uint64>()`, confirming width and
order. This does not transfer the server's leader-eligibility checks into
wire validity.

The cached all-literal index lists 154 exact-value hits; `0x00573E7B` is the
native sender opcode write. Complete dispositions for all 154 hits are recorded
in the final literal-closure section below. Independent
synthetic fixture `S042-0078-CS-FULL-GUID` encodes raw GUID
`0x0102030405060708`; public tests cover exact bytes, length, truncation,
trailing input, and arbitrary inputs.

## `0x0076 CMSG_GROUP_UNINVITE_GUID` native/source comparison (literal closure complete)

Native `CGPlayer_C::Uninvite` at `.text 0x006D43C0..0x006D443E` writes opcode
`0x0076` at `0x006D43C9`, calls full-GUID writer `0x0047B100` at
`0x006D43F8`, calls string writer `0x0047B300` at `0x006D4404`, finalizes, and
sends. Native `CDataStore::PutString` at `.text 0x0047B300..0x0047B334` computes
`strlen + 1` and copies that NUL-terminated byte sequence; no fixed wire cap is
present in this helper. Pinned wowdecomp `Player_C.cpp::CGPlayer_C::Uninvite`
reconstructs opcode, `guid.m_guid`, then `PutString(name)`. wow_messages
Wrath declaration/generated codec uses Guid plus CString but sets body size
range 9..=264 and converts to UTF-8; the range is a 255-byte name limit not
established by native helper, so codec omits it and preserves raw bytes. AC
`HandleGroupUninviteGuidOpcode` reads `ObjectGuid` then `std::string`; pinned
`ObjectGuid.cpp` reads `uint64`, and `ByteBuffer::ReadCString` stops at NUL but
validates UTF-8 by default. This server policy is not copied into wire validity.

The cached all-literal index lists 25 exact-value hits; `0x006D43C9` is the
native sender opcode write. All 25 hits are classified in the complete-hit
review below. Independent synthetic fixture `S042-0076-CS-FULL-GUID-NAME` and
public tests cover exact bytes, all truncations, missing terminator, trailing
input, and arbitrary inputs.

## `0x0079 SMSG_GROUP_SET_LEADER` native/source comparison (literal closure complete)

Native handler registration is at `.text 0x006E8582` (and teardown at
`0x006CE585`). `Packet_SMSG_GROUP_SET_LEADER` at
`.text 0x006CBD70..0x006CBE10` calls `CDataStore::GetString` at
`0x0047B480` with a 48-byte destination. The helper copies bytes through NUL or
until destination capacity, then advances by bytes copied. This establishes a
native string read and local buffer behavior, not a packet maximum, EOF policy,
or suffix tolerance. Pinned wowdecomp `Player_C.cpp::Packet_SMSG_GROUP_SET_LEADER`
reconstructs it. Pinned wow_messages `smsg_group_set_leader.wowm` and generated
shared codec use CString, but add a 255-byte cap and UTF-8 conversion. AzerothCore
`Group.cpp:810–812` writes the leader name followed by CString terminator. Local
codec preserves raw bytes without importing either native buffer capacity or
reference-codec cap as wire validity.

Cached all-literal index has 15 hits; registration/teardown references and all
13 other numeric collisions are classified in the complete literal-hit review
below. Independent synthetic fixture `S042-0079-SC-NAME` and tests cover exact
bytes, all truncations, missing terminator and suffix.

## `0x007A CMSG_LOOT_METHOD` native/source comparison (literal closure complete)

Native `CGPlayer_C::SetLootMethod` at `.text 0x006D46D0..0x006D4757` writes
opcode `0x007A` at `0x006D46D9`, then raw method `u32`, full GUID via
`CDataStore::PutGuid`, raw threshold `u32`, finalizes, and sends. Pinned
wowdecomp `Player_C.cpp::SetLootMethod` matches. Native enum spells the opcode
`CMSG_SET_LOOT_METHOD`; wow_messages catalog/wire declaration names it
`CMSG_LOOT_METHOD`, same numeric `0x007A`. Pinned wow_messages
`cmsg_loot_method.wowm:17–23` and generated Wrath codec use method enum, Guid,
and item-quality enum; these are numeric wire wrappers, not validity rules.
AzerothCore `GroupHandler.cpp::HandleLootMethodOpcode` reads the same ordered
fields, then applies application/gameplay checks. No such policy is copied.

Cached all-literal index has 33 hits; the native sender and all 32 other
numeric collisions are classified in the complete literal-hit review below.
Independent synthetic fixture `S042-007A-CS-RAW-VALUES` uses unrecognized raw
words and a nontrivial GUID; public tests cover exact 16 bytes, all truncations,
suffix, and arbitrary-input round-trip.

## `0x027F CMSG_REQUEST_PARTY_MEMBER_STATS` native/source comparison and literal closure

Native `CGPartyInfo::EnableMember` `.text 0x0052C760..0x0052C83F` writes
opcode `0x027F` at `0x0052C7D7`, then calls full-GUID writer `0x0047B100` at
`0x0052C7F7`, finalizes, and sends. Other native sends occur in
`CGPartyInfo::AddMember`, `CGRaidInfo::EnableMember`, `CGRaidInfo::UpdateRoster`,
and twice in `CGUnit_C::Disable`. Pinned wowdecomp source and wow_messages
`cmsg_request_party_member_stats.wowm` declare one Guid. AzerothCore
`GroupHandler.cpp::HandleRequestPartyMemberStatsOpcode` reads one `ObjectGuid`;
its helper reads full u64. No application roster or refresh policy is included.

All 21 exact literal hits are classified. Six opcode writes belong to native
senders in `CGPartyInfo::EnableMember`, `CGPartyInfo::AddMember`,
`CGRaidInfo::EnableMember`, `CGRaidInfo::UpdateRoster`, and two
`CGUnit_C::Disable` paths; the focused index shows seven send calls, with the
roster setup feeding two sends. Two pushes in
`CGEquipmentManager::OnEquipmentSetResult` pass a static UI string, boolean-like
mode, and data pointer to local helper `0x0081B530`; neither function has a
send call. The `0x005D4D78` add-immediate is a local pet-field offset in
`CGPetInfo::OnPetSpellChanges`. The remaining twelve `0x0088D...`, `0x00892...`,
and `0x009C32...` compares test an x87 control word on the stack before
floating-point operations/`fldcw`; they are numeric collisions, not opcode
routing. Independent synthetic fixture `S042-027F-CS-FULL-GUID` and public tests
cover exact eight bytes, every truncation, trailing bytes and arbitrary-input
round-trip.

## `0x028E CMSG_GROUP_RAID_CONVERT` native/source comparison

Native `Script_ConvertToRaid` at `.text 0x00574A00..0x00574AA7` writes
opcode `0x028E` at `0x00574A62`, calls datastore finalize at `0x00574A90`, then
sends via native dispatch at `0x00574A9B`; no body writes occur. Pinned
wowdecomp `Ui/RaidInfo_Scripts.cpp::Script_ConvertToRaid` and wow_messages
`cmsg_group_raid_convert.wowm:1–3` plus generated codec agree on empty body.
AzerothCore `GroupHandler.cpp::HandleGroupRaidConvertOpcode` ignores packet
body; this is corroboration, not native EOF evidence. Independent fixture
`S042-028E-CS-EMPTY` covers exact empty-body encoding and suffix rejection.

The all-literal index lists ten hits. `0x00574A62` is the native sender
write; `0x006CC0EC` is a `DisplayError` selector; `0x006F7FDB` passes `0x028E`
to `ClntObjMgrObjectPtr` as a local object-type argument; and
`0x004FEEAD`, `0x005021A3`, `0x0050222E`, `0x00508C85`, `0x00508D0D`,
`0x00509313`, and `0x0050939E` pass it to `FrameScript_SignalEvent` as a local
script-event ID. Only the first hit is a packet endpoint; all ten exact hits
are classified.

## `0x027E CMSG_GROUP_CHANGE_SUB_GROUP` native/source comparison

Native `Script_SetRaidSubgroup` at `.text 0x00573B50..0x00573C8E` writes opcode
`0x027E` at `0x00573C3B`, then CString target name via `CDataStore::PutString`,
subgroup byte via `CDataStore::Put`, finalizes and sends. Pinned wowdecomp
source and wow_messages declaration agree. AzerothCore handler reads CString
then u8 but rejects group numbers >= 8 and applies leadership/capacity policy;
local codec preserves raw u8 without application checks.

The all-literal index has two hits: native sender at `0x00573C3B`, and
`0x005ADDE4` inside `CGEquipmentManager::UseEquipmentSet`, where `0x027E` is
passed as an equipment-set error/report code, not a packet write. Both hits
classified. Independent fixture `S042-027E-CS-RAW-SUBGROUP` covers raw byte
`FE`, with public exact-byte, truncation and suffix tests.

## `0x0280 CMSG_GROUP_SWAP_SUB_GROUP` native/source comparison and literal closure

Native `Script_SwapRaidSubgroup` at `.text 0x00573C90..0x00573E08` writes
opcode `0x0280` at `0x00573DB5`, first CString via `CDataStore::PutString`
`0x0047B300` at `0x00573DC6`, second CString at `0x00573DCF`, then finalizes
and sends. Pinned wowdecomp reconstructs this order. Pinned wow_messages
`cmsg_group_swap_sub_group.wowm:3–6` agrees. AzerothCore
`HandleGroupSwapSubGroupOpcode` reads two strings; later normalization and raid
membership checks are application policy. Independent synthetic fixture
`S042-0280-CS-TWO-NAMES` covers `Ada\0Bo\0`; public tests cover exact bytes,
every truncation, suffix and arbitrary-input round-trip.

All 22 cached exact hits are classified in the additional exhaustive-review
section below; only `0x00573DB5` is a packet endpoint.

## `0x028F CMSG_GROUP_ASSISTANT_LEADER` native/source comparison and literal closure

Native `Script_PromoteToAssistant` at `.text 0x00573EF0..0x00573FCE` writes
opcode `0x028F`, full GUID via `CDataStore::PutGuid`, byte `1`, finalizes and
sends. `Script_DemoteAssistant` at `.text 0x00573FD0..0x005740AF` writes same
opcode/GUID then byte `0`. Pinned wowdecomp and wow_messages
`cmsg_group_assistant_leader.wowm:3–6` agree on Guid + Bool/u8. AzerothCore
`HandleGroupAssistantLeaderOpcode` reads Guid then bool; `ByteBuffer.h` maps
raw `char > 0` to true. Local codec retains u8 raw value. Synthetic
`S042-028F-CS-SET-TRUE/FALSE` fixtures match native senders; `S042-028F-CS-RAW-FF`
is a raw-preservation regression only, not a native sender claim.

All five exact hits, including promote and demote opcode writes, are classified
in the additional exhaustive-review section below. Public tests cover
all fixture bytes, exact nine-byte lengths, truncation, suffix and raw `0xFF`.

## `0x0292 CMSG_SET_SAVED_INSTANCE_EXTEND` native/source comparison

Native `Script_SetSavedInstanceExtend` at `.text 0x0050DC10..0x0050DDBF`
writes opcode `0x0292` at `0x0050DD2C`, then map u32 via `CDataStore::Put`
`0x0047B0A0`, difficulty u32 via same writer, and toggle u8 via
`0x0047AFE0`; it finalizes and sends. Pinned wowdecomp source agrees. AC
`CalendarHandler.cpp::HandleSetSavedInstanceExtend` reads `uint32 mapId`,
`uint32 difficulty`, `uint8 toggleExtendOn`. wow_messages generated Wrath
codec instead reads map u32, `RaidDifficulty` u8, bool u8 (6-byte body), a
material width error recorded as `ORACLE-042-SAVED-INSTANCE-EXTEND-DIFFICULTY-WIDTH`.
Local nine-byte codec preserves raw words and toggle. Three synthetic fixtures
cover native toggle values 0/1 plus raw `0xFF`; the last is not claimed as
native output.

Both cached literal hits are classified: native sender opcode at `0x0050DD2C`
and `0x006CC212` in `OnGroupCommandResult`, where `0x0292` is passed to local
error-display helper `0x005216F0`, not packet construction.

## `0x013F CMSG_INSTANCE_LOCK_RESPONSE` native/source comparison and literal closure

Native `Script_RespondInstanceLock` at `.text 0x00613ED0..0x00613F8C` writes
opcode `0x013F` at `0x00613F1A`, then acceptance byte via one-byte writer
`0x0047AFE0` at `0x00613F2B`, finalizes at `0x00613F37`, and dispatches send.
Pinned wowdecomp and wow_messages declaration agree on one Bool/u8. AzerothCore
`InstancePackets.cpp::InstanceLockResponse::Read` reads `Accept` as uint8. Raw
codec preserves all octets; synthetic `0xFF` is not claimed as native sender
output. Independent true/false fixtures and public exact/truncation/suffix tests
are indexed in `tests/fixtures/spec_042/README.md`.

All six literal hits are classified in the additional exhaustive-review
section below; only `0x00613F1A` is a packet endpoint.

## `0x0286 SMSG_RAID_GROUP_ONLY` native/source comparison

Native `Packet_Group_9` begins `.text 0x006E2E90`; switch dispatch for opcode
`0x0286` reaches `.text 0x006E3BBA`. Branch calls u32 reader `0x0047B3C0` twice
at `0x006E3BC0` and `0x006E3BCE`, then directly handles reason values 1–4.
Pinned wowdecomp `Player_C.cpp` switch and AzerothCore
`PlayerUpdates.cpp:1409–1412,1432–1435` agree on timer u32 + reason u32.
wow_messages enum omits 0/3/4, recorded as
`ORACLE-042-RAID-GROUP-ONLY-REASON-CATALOG`. Codec preserves raw words; three
independent fixtures and public exact-byte/truncation/suffix tests indexed in
`tests/fixtures/spec_042/README.md`. Native static branch does not establish
body EOF behavior. All five exact literal hits are classified: registration
`0x006E8BE9`, shutdown clear `0x006CE935`, local `FrameScript_SignalEvent`
argument `0x0054B735`, local `ClntObjMgrObjectPtr` argument `0x0057555A`, and
`DisplayError` argument `0x006CC0C0`. Only lifecycle references are protocol
routing; the other three are local helper arguments, not packet writes.

## `0x0397 SMSG_REAL_GROUP_UPDATE` native/source comparison

Native handler `Packet_SMSG_REAL_GROUP_UPDATE` is registered at `.text
0x006E85B6` with handler `.text 0x006CC300`. The handler reads raw flags u8
through `0x0047B340` at `0x006CC310`, count u32 through `0x0047B3C0` at
`0x006CC31B`, and full GUID through `0x0047B400` at `0x006CC326`. All reads
precede the `flags & 0x02` branch at `0x006CC32B`; branch affects roster update
semantics, not body layout. Pinned wowdecomp `Player_C.cpp:5101–5122` matches.
Pinned wow_messages checkout has no `SMSG_REAL_GROUP_UPDATE` declaration, codec,
or test. AzerothCore catalogs opcode as `STATUS_NEVER` and has no packet writer.
Native receive trace establishes body: flags u8, count u32, full GUID u64, exactly
13 bytes under local complete-body contract; it does not establish native EOF
behavior. Independent synthetic fixtures cover flags 0, 2 and raw `0xFF`, count,
and GUID. Public tests cover exact bytes, every truncation point, suffixes and
arbitrary input. The two exact literal hits are the native handler lifecycle
operands: initialization registration at `0x006E85BD` and shutdown clear at
`0x006CE5A1`; both are classified.

## `0x0321 MSG_RAID_TARGET_UPDATE` native/source comparison

Native `Packet_MSG_RAID_TARGET_UPDATE` at `.text 0x005743B0..0x005744E3`
reads marker u8, optionally full setter GUID when marker is zero, then loops
until `IsRead`, reading index u8 plus full GUID. Native GUID reader
`0x0047B400` validates an eight-byte region and copies two dwords. Native
`Script_SetRaidTarget` at `.text 0x00574AB0` writes index u8 + full GUID;
roster sender at `.text 0x0057562B` writes only `0xFF` request sentinel.

Pinned wow_messages `raid_target.wowm` and generated client/server codecs use
closed enums and a fixed eight-entry FULL branch. AzerothCore reads request vs
set by `0xFF`; `Group::SendTargetIconList` emits only nonempty entries, zero to
eight, and `Group::SetTargetIcon` emits marker 0 + setter + one pair. See
`ORACLE-042-RAID-TARGET-UPDATE-LAYOUT`. Codecs preserve raw markers/indices and
all complete repeated pairs; no arbitrary roster cap. Client `Set` stores its
index in validated `RaidTargetIndex`, retaining raw values `0..=0xFE` while
making request sentinel `0xFF` unrepresentable in that variant, so reported size
and encoding cannot disagree. Independent fixtures in
`tests/fixtures/spec_042/README.md` cover both directions, all branches, eight
entries, raw values, every truncation point and malformed remainders.

## `0x0322 MSG_RAID_READY_CHECK` native/source comparison

Native `CGRaidInfo::SendReadyCheck` `.text 0x005732B0..0x0057338E` writes
opcode `0x0322`, finalizes and sends without body. Native receiver
`Packet_MSG_RAID_READY_CHECK` `.text 0x00574D50..0x00574F06` calls full-GUID
reader `0x0047B400` once at `0x00574D5D`. AzerothCore start-check writer sends
initiator GUID only; its handler accepts empty request or one raw response
byte. Pinned wow_messages declares optional response byte C→S and
`optional state_check { Guid; u8 state; }` S→C (zero or nine body bytes).
Native receiver unconditionally reads full GUID; AC writer emits exactly the
8-byte GUID. Implement the native/AC 8-byte GUID only: zero conflicts with the
required GUID read, while neither native nor matching AC writer establishes the
9-byte GUID+state branch. The 9-byte fixture is retained as a rejected source
candidate and test requires trailing-byte rejection. Native handler's lack of
state read does not establish suffix/EOF behavior. See
`ORACLE-042-RAID-READY-CHECK-OPTIONAL-BLOCK`; fixture and test are indexed in
`tests/fixtures/spec_042/README.md`. All five exact opcode-literal
hits are classified: `0x00573331` and `0x00574110` are the native request and
answer senders; `0x0057431B` is shutdown clear; `0x005756DA` is receive-handler
registration; `0x0092BB27` is an immediate in an `AssertAndCrash`-range local
diagnostic dispatch followed by static-string/helper arguments, not packet
construction or a send.

## `0x03AE MSG_RAID_READY_CHECK_CONFIRM` native/source comparison

Native `Packet_MSG_RAID_READY_CHECK_CONFIRM` at `.text
0x005744F0..0x005747CD` reads full GUID through `0x0047B400`, checks `IsRead`,
and conditionally reads one u8 through `0x0047B340`. AzerothCore `GroupHandler.cpp`
and `Group.cpp` broadcast GUID + state. Pinned wow_messages server declaration
requires state; native accepts its absence, so codec supports both 8-byte and
9-byte bodies, retaining state raw. Pinned wow_messages `wow_message_parser/wowm/world/raid/msg_raid_ready_check_confirm.wowm:1–5`
and generated client codec
`wow_world_messages/src/world/shared/msg_raid_ready_check_confirm_client_tbc_wrath.rs`
declare optional `state: u8`; that source proposal is not native admission.
Native response sender uses a different opcode: `Script_ConfirmReadyCheck`
(`.text 0x005740C0..0x0057417E`) writes opcode `0x0322` at `0x00574110`,
then writes its state byte at `0x0057413A..0x00574141` through
`CDataStore::Put(u8)` and sends through `ClientServices::Send` at `0x0057414D`.
`CGRaidInfo::SendReadyCheck` (`0x005732B0..0x0057338E`) also sends `0x0322`
for the empty request. Client ready-check answer therefore belongs to
`MSG_RAID_READY_CHECK` (`0x0322`), not `0x03AE`.

AzerothCore `GroupHandler.cpp::HandleRaidReadyCheckOpcode` (`:760–800`)
reads the C→S request/answer on opcode `0x0322`; answer body is one u8, and its
server output for ready-check confirmation is GUID+u8 on `0x03AE` (`:797–800`).
`Opcodes.cpp:1073` maps C→S `0x03AE` to `STATUS_NEVER/Handle_NULL`. Thus AC's
server writer corroborates only S→C contract, not native C→S emission.

All four exact `0x03AE` hits are classified: `0x00574325` is shutdown clear,
`0x005756EA` is initialization/handler registration, and `0x0091286F` plus
`0x0092AAAB` pass the value to local helpers `0x008CFFF0` and `0x008CFF30`.
Caller context stores returned pointers in object fields; neither path contains
a datastore writer, message finalization, `ClientServices::Send`, or handler
registration. These literals are not packet-path evidence. AzerothCore
`Opcodes.cpp:1073` is `STATUS_NEVER/Handle_NULL`; its actual request/answer
reader is for `0x0322`, while its `0x03AE` writers are server broadcasts. Close
C→S as reviewed catalog-only/nonblocking. wow_messages' CMSG declaration is a
source discrepancy, not native admission; no C→S body or empty-body claim is
made.

## `0x031F SMSG_INSTANCE_RESET_FAILED` native/source comparison

Native `CGChat::OnInstanceResetFailed` at `.text
0x0050CDA0..0x0050CEDB` calls the datastore u32 reader twice, reason then map
ID. Native application code range-checks reason and looks up map after reads;
these are not codec checks. Owner-wide literal index has four hits: initialize
registration `0x0050F2B0`, shutdown clear `0x005075E0`, allocation line number
`0x031F` passed to `SMemAlloc` at `0x0057593E`, and a source-file/line argument
in `Script_SetLootPortrait`'s object lookup at `0x00588F2F`; latter two are not
packet paths. AzerothCore `InstanceResetFailed::Write` emits reason then map
as u32s. Pinned wow_messages uses reason and Map enums; generated decoder
narrows/rejects both. Preserve raw u32 words. Independent zero/max fixtures
cover exact bytes and boundary; no native EOF policy claim.

## `0x031E SMSG_INSTANCE_RESET` native/source comparison

Native `CGChat::OnInstanceReset` at `.text 0x0050CCD0..0x0050CD9D` calls
the u32 datastore reader once for map ID. The literal index has two hits:
initialize registration at `0x0050F2A0` and shutdown clear at `0x005075D6`.
AzerothCore `InstancePackets.cpp::InstanceReset::Write` emits raw `MapId` u32.
Pinned wow_messages declares `Map` enum and generated reader applies
`TryFrom`; native reads the raw word before application map lookup. Keep map ID
raw and do not apply catalog membership as wire validity. Independent zero/max
fixtures cover exact bytes and boundary; no native EOF policy claim.

## `0x033B SMSG_INSTANCE_DIFFICULTY` native/source comparison

Native `CGGameUI::MessageHandler` dispatches `0x033B` to `.text 0x00526BAC`,
which calls the datastore u32 reader twice and stores both raw words. The
owner-wide literal index has three hits: dispatch compare at `0x00526B59`,
shutdown clear at `0x00529490`, and initialize registration at `0x0052B66F`.
AzerothCore `Player.cpp:11778–11784` writes map difficulty and bool-derived
dynamic-difficulty as two u32s. Pinned wow_messages declares a second
`Bool32`; generated `read_bool_u32` panics for values outside 0/1. Preserve
both words raw. Independent fixtures cover AC-shaped values and both words at
`u32::MAX`; no native server output beyond source corroboration is claimed.

## `0x032B SMSG_UPDATE_INSTANCE_OWNERSHIP` native/source comparison

Native `CGChat::OnUpdateInstanceOwnership` at `.text
0x004FB990..0x004FB9B5` calls the u32 reader once and passes the result to
`UpdateInstanceOwnershipPacket`. Registration at `0x0050F2D8` maps opcode to
that handler. The owner-wide literal index has only two hits: initialize
registration at `0x0050F2D3` and shutdown clear at `0x005075F4`. AzerothCore
`PlayerStorage.cpp:6722–6724` writes `uint32(hasBeenSaved)`. Pinned wow_messages
`Bool32` generated reader calls `read_bool_u32`, which panics unless word is
0 or 1; local codec preserves raw u32. Fixtures cover zero, one, arbitrary raw
and `u32::MAX`; no client-side native server emission claim.

## `0x04EB MSG_SET_RAID_DIFFICULTY` native/source comparison

Native `Script_SetRaidDifficulty` at `.text 0x005261A0..0x005262C4` writes
opcode `0x04EB`, then one raw `u32` difficulty, and sends. Native
`CGGameUI::MessageHandler` begins at `0x00526530`; switch case `0x04EB` maps to
`.text 0x00526CB0`, where three consecutive `CDataStore::Get(u32)` calls read
difficulty, unknown, and in-group words. Pinned wow_messages
`wow_message_parser/wowm/world/raid/msg_set_raid_difficulty.wowm:1–14` declares
enum difficulty and `Bool32` in-group; generated Wrath readers narrow the
u32 difficulty to u8/enum and decode in-group as bool. AzerothCore
`InstancePackets.cpp:56–68` reads one u32 and writes three u32s. Its handler
range check is
application policy. The owner-wide literal index has four hits: sender at
`0x0052625F`, initialize/shutdown handler registration at `0x0052B692` and
`0x005294A4`, and lifecycle clear at `0x0052BC1A`; only sender and dispatch
handler are wire paths. Local codecs preserve raw words, including
noncanonical boolean values; independent client/server fixtures cover exact
bytes, truncation and suffix rejection. See
`ORACLE-042-SET-RAID-DIFFICULTY-RAW-WORDS`.

## `0x03C6 MSG_RAID_READY_CHECK_FINISHED` native/source comparison

Native `CGRaidInfo::CheckReadyCheckTime` writes opcode `0x03C6` at
`.text 0x00573612`, finalizes and sends without payload. Native
`CGRaidInfo::InitializeGame` registers receive handler `0x00572560` at
`0x005756FF`; handler itself reads no body. This establishes S→C direction but
not S→C body length, packet boundary, or EOF behavior.

Under the user's explicit bounded approval, implement the S→C empty body that
pinned AzerothCore writes in
`src/server/game/Handlers/GroupHandler.cpp::HandleRaidReadyCheckFinishedOpcode`
(revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`). The handler constructs
`WorldPacket(MSG_RAID_READY_CHECK_FINISHED)` without writes and broadcasts it;
`WorldPacket` reserves capacity without writing bytes, `ByteBuffer` starts with
read/write positions zero, and `Group::BroadcastPacket` passes packet to
sessions. This proves AzerothCore's empty output only. It does not establish
native client empty-body validation, suffix rejection, captures, or full
compatibility. Pinned wow_messages 3.3.5 source declares C→S only and explicitly
omits SMSG. The accepted exception is body-layout-specific, not source
consensus and does not alter native-evidence priority. See
`ORACLE-042-RAID-READY-CHECK-FINISHED-SERVER-DIRECTION`.

Independent fixtures `S042-03C6-CS-EMPTY` and
`S042-03C6-SC-EMPTY-ACORE-EXCEPTION` cover the two directions. All five literal
hits are classified: `0x00573612` is native client sender, `0x0057432F` is
shutdown clear, and `0x005756FA` is handler registration; `0x0073F476` in
`StandStateUpdateHandler` passes `0x03C6` as a local object lookup/source-location
argument (wowdecomp `Unit_C.cpp::StandStateUpdateHandler`), and `0x0092AB51`
passes it to local diagnostic helper `0x008CFF30` with a static string and zero
argument inside the `AssertAndCrash` symbol range. Neither local hit contains
packet construction, handler registration, or send calls.

## `0x007F SMSG_PARTY_COMMAND_RESULT` native/source comparison

Native registration at `.text 0x006E85A0` maps opcode `0x007F` to
`OnGroupCommandResult` (`0x006CBEC0..0x006CC285`). The handler reads operation
u32 through `CDataStore::Get(u32)` at `0x006CBED3`, a NUL-terminated member
string through `GetString` at `0x006CBEE0`, result u32 at `0x006CBEEB`, and a
fourth u32 at `0x006CBEF6`. The `Get(u32)` helper is `0x0047B3C0`; native code
establishes order and widths, not exact EOF behavior. The 48-byte local string
buffer is not adopted as a wire cap.

Pinned wowdecomp `WoW/Source/Object/ObjectClient/Player_C.cpp::Packet_SMSG_PARTY_COMMAND_RESULT`
reconstructs the same reads. AzerothCore
`src/server/game/Handlers/GroupHandler.cpp::WorldSession::SendPartyResult`
(lines 53–61) writes operation u32, member CString, result u32, and `val` u32;
its `val = 0` default is not a codec rule. Pinned wow_messages
`wow_message_parser/wowm/world/social/smsg_party_command_result.wowm:49–57`
and `wow_world_messages/src/world/wrath/smsg_party_command_result.rs` omit the
fourth word and narrow enum fields/convert the CString to UTF-8. Native evidence
controls; see `ORACLE-042-PARTY-COMMAND-RESULT-FOURTH-WORD`.

Independent synthetic literal `S042-007F-SC-FOUR-WORDS` uses asymmetric raw
words and a non-UTF-8 member byte. Public tests compare independently decoded
fields and separately constructed output, exact length, every strict prefix,
trailing rejection, and arbitrary-input round trips. No capture or native EOF
claim. Codec: `src/world/messages/group/party_command_result.rs`.

## `0x0214 SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` native/source discrepancy

Native registration at `.text 0x005EDEE0..0x005EDEE5` binds opcode `0x0214`
to handler `0x005EDDD0`. The handler reads selector u32 at `0x005EDDE0` and
uses jump table `0x005EDEB0`; original instructions directly establish payload
reads: selector 0 reads packed `SmartGUID` plus u8; selector 1 reads u8;
selector 2 reads two u8s; selectors 3/4/6 read one u8; selector 5 reads two
u8s; selector 7 reads no fields; values above 7 return without field reads.
The packed-GUID helper at `0x0076DC20` reads a mask and selected octets in
ascending byte order. Retained instruction windows under
`.upstream/native-12340/spec-042/instruction-windows/` are
`0214-EncounterHandler.asm`, `0214-EncounterRegistration.asm`, and
`0214-SmartGuidReader.asm`. The extractor retains the exact 46-hit literal report; all hits are classified
in the final literal-closure section below.

Pinned wow_messages `smsg_update_instance_encounter_unit.wowm:15–36` and its
Wrath codec, pinned wowdecomp `Ui/InstanceEncounter_C.cpp:251–286`, and
AzerothCore `InstanceScript.cpp::SendEncounterUnit` all encode selectors 0/1/2
as packed GUID plus u8. This disagrees with original-client reads for selectors
1 and 2. Native instructions control; the codec preserves selector-2's two
raw bytes without applying source-derived meaning. No message-specific
independent packet fixture was found in the pinned wow_messages checkout.
Selector values above 7 have no established body layout, so decoder reports
typed unsupported-frame error rather than assuming an empty body. Native
instructions establish no EOF or packet-boundary policy.

Independent synthetic fixtures `S042-0214-SC-FRAME-0` through
`S042-0214-SC-FRAME-7` cover every native-known selector. Tests cover expected
fields and exact bytes, every prefix, trailing bytes, arbitrary inputs, and
noncanonical selected-zero GUID octets. Codec:
`src/world/messages/group/instance_encounter.rs`. All 46 literal hits are classified in the final literal-closure section; the
source selector discrepancy and lack of independent pinned packet fixture
remain documented.

## `0x02CB SMSG_INSTANCE_SAVE_CREATED` native/source comparison and literal closure

Native registration is nonlocal: `CGPartyInfo::InitializeGame` at
`.text 0x0052D0E0..0x0052D1AF` pushes null user data, callback
`0x0052BB10`, and opcode `0x02CB` at `0x0052D0EB`; the subsequent
`ClientServices::SetMessageHandler` call at `0x0052D1AA` consumes those saved
arguments. `Packet_SMSG_INSTANCE_SAVE_CREATED` reads one `u32` at
`0x0052BB20`; later branches test `0` and `1` only for local UI behavior.
This establishes one raw word, not EOF policy. wowdecomp
`Ui/PartyFrame.cpp:251–266,573` reconstructs the same reader and registration.

Pinned wow_messages `world/raid/smsg_instance_save_created.wowm:3–6` declares
one `u32 unknown`; generated `world/shared/smsg_instance_save_created_vanilla_tbc_wrath.rs`
checks four body bytes and reads that word. AzerothCore `Maps/Map.cpp:2278–2282`
and `Entities/Player/PlayerStorage.cpp:6660–6662` each write one `u32(0)`.
No message-specific independent packet fixture was found in pinned wow_messages
beyond its generated reader. The codec preserves arbitrary raw values. Synthetic fixture
`S042-02CB-SC-RAW-U32` uses `D4 C3 B2 A1`.

All five exhaustive exact-value hits are classified: `0x0052D0EB` registration,
`0x0052BC24` shutdown clear, `0x0052C4FB` local display-error selector,
`0x00539AB4` Battlenet setting-change script-event ID, and `0x007543DA` local
object-type argument to `ClntObjMgrObjectPtr`. Retained instruction windows are
`spec-042/instruction-windows/02CB-PartyInfoRegistration.asm` and
`02CB-InstanceSaveCreatedHandler.asm`; all report/checksum artifacts are
listed in the native-cache manifest. Public tests cover exact bytes, all
truncations, suffix rejection, and catalog direction/status. Codec:
`src/world/messages/group/instance_save_created.rs`.

## `0x047C SMSG_SET_PHASE_SHIFT` native/source comparison and literal closure

Native handler registration at `.text 0x0052B6B7` binds `0x047C` to shared
`CGGameUI::MessageHandler` (`0x00526530`). Dispatcher range branch at
`0x00526C55..0x00526C6C` subtracts base `0x0413`, maps index `0x69` through
the selector table byte at `0x00527099` (`0x04`), then jumps through entry
`0x00527014` (`0x00526CF4`). The selected instructions at
`0x00526CF4..0x00526D17` call `CDataStore::Get(u32)` once and pass its raw word
to the phase updater. This proves one raw little-endian `u32`; it does not
establish packet EOF behavior. All windows/table bytes are retained under
`.upstream/native-12340/spec-042/instruction-windows/`.

Pinned wowdecomp `WoW/Source/Ui/GameUI.cpp::CGGameUI::MessageHandler` case
`SMSG_PHASE_SHIFT_CHANGE` reads `uint32_t phase` and calls `SetPhaseShift`.
Pinned wow_messages `world/raid/smsg_set_phase_shift.wowm:1–4` declares one
`u32 new_phase`; pinned AzerothCore
`src/server/game/Handlers/MiscHandler.cpp::WorldSession::SendSetPhaseShift`
writes the same one-word body. Source names differ, opcode and body agree.

All three exact literal hits are classified: `0x0052B6B2` registration,
`0x005294B8` shutdown clear, and `0x0071690A` passes `0x047C` to
`ClntObjMgrObjectPtr` as a local object-type argument in `TargetChangeHandler`,
not a packet path. Independent fixture `S042-047C-SC-RAW-U32` contains
`D4 C3 B2 A1`; public test checks raw field, exact bytes/length, all strict
prefixes, suffix, and implemented server catalog status. Codec:
`src/world/messages/group/phase_shift.rs`.

## `0x0371 CMSG_LFD_PARTY_LOCK_INFO_REQUEST` native/source comparison and literal closure

Original build-12340 disassembly at `.text 0x00555A00..0x00555A66`
(`CGLookingForGroup::RequestLFGPartyInfo`) pushes opcode `0x0371` at
`0x00555A09`, initializes the datastore, calls the `u32` writer with that
opcode, finalizes, and sends at `0x00555A37`; no body-field writes occur.
Pinned wowdecomp `WoW/Source/Ui/LFGInfo.cpp::CGLookingForGroup::RequestLFGPartyInfo`
reconstructs `Put(CMSG_LFG_PARTY_LOCK_INFO_REQUEST)`, `Finalize`, then `Send2`.
Pinned wow_messages `wow_message_parser/wowm/world/lfg/cmsg_lfd_party_lock_info_request.wowm:1–3`
and generated Wrath `cmsg_lfd_party_lock_info_request.rs` specify exact empty
body and opcode `0x0371`. Pinned AzerothCore
`src/server/game/Handlers/LFGHandler.cpp::HandleLfgPartyLockInfoRequestOpcode`
ignores `recvData`; this is corroboration, not native EOF evidence. No native
receiver registration exists for this CMSG direction.

The exhaustive cached literal corpus contains one exact `0x0371` hit:
`0x00555A09`, the opcode immediate in the traced native sender. The focused
report's single function-name overlap (`Script_RequestLFDPartyLockInfo` at
`0x00556A50`) is only a UI caller; its call to
`CGLookingForGroup::RequestLFGPartyInfo` reaches the sender above. Focused
report contains no handler registration; direct sender-call correlation is
recorded. This closes the indexed hit for this row, not the 58-row corpus.

Independent empty-body fixture `S042-0371-CS-EMPTY` is checked in
`tests/fixtures/spec_042/lfd-party-lock-info-request-empty.hex`; public test
`lfd_party_lock_info_request_is_native_empty_client_body` verifies opcode
catalog status, zero body size, encoding, decoding, and suffix rejection.
Native sender instruction does not establish frame boundary or EOF behavior.

## Bounded no-codec disposition: `0x0396 SMSG_RESET_FAILED_NOTIFY`

Native registration at `0x0050F308` maps `0x0396` to
`CGChat::OnResetFailedNotify` (`0x0050CEE0..0x0050CF1C`); shutdown clears it at
`0x00507612`. The complete native callback only displays a fixed localized
message and reads no datastore fields. Pinned wowdecomp
`WoW/Source/Ui/ChatFrame.cpp::CGChat::OnResetFailedNotify` reconstructs the same
body-agnostic handler. This establishes native S→C callback existence, not
body length or empty-body validity.

Pinned wow_messages `world/raid/smsg_reset_failed_notify.wowm:1–5` declares a
`Map` u32. Pinned AzerothCore `InstancePackets.cpp::ResetFailedNotify::Write`
emits `MapId` as u32, and `PlayerMisc.cpp::SendResetFailedNotify` supplies it.
These source candidates do not substitute for native body-layout evidence.
Both exact immediate hits (`0x0050F303` initialization and `0x00507612`
shutdown) are handler lifecycle references; no native sender/body read was
found in the focused and exhaustive reports. Preserve S→C catalog metadata as
reviewed catalog-only/nonblocking: no codec and no empty-body claim. Reopen on
native instruction evidence that establishes the body contract. Source paths
and pins are recorded above.

## Bounded no-codec disposition: `0x0506 SMSG_CORPSE_NOT_IN_INSTANCE`

Native registration at `0x0052B601` maps the slot to shared
`CGGameUI::MessageHandler` (`0x00526530`); shutdown clears it at `0x00529447`.
The dispatcher uses `0x0506 - 0x0413 = 0xF3`, reads selector byte
`0x00527123 = 0x09`, and jumps through table entry `0x00527028` to local
branch `0x00526C97`, which calls the fixed corpse-instance error display and reads no message fields.
This establishes a native receive callback but not accepted body length or
empty-body validity. Pinned wowdecomp uses numeric `0x0506` under alternate
catalog name `SMSG_AREA_TRIGGER_NO_CORPSE` and reconstructs the same no-read
error branch. Pinned wow_messages `world/raid/smsg_corpse_not_in_instance.wowm`
declares an empty body; AzerothCore `Maps/MapMgr.cpp` sends this opcode with
zero initial body capacity. Those candidates do not establish native exact
body length.

All five cached exact-value hits are classified: registration `0x0052B5FC`,
shutdown `0x00529447`, `CGTooltip__SetObject` passes `0x0506` to
`ClntObjMgrObjectPtr` as a local object-type argument (`0x0062673F`), and the
two `0x008689CF`/`0x00868B40` comparisons are inside local zlib
`_inflate_table`. Preserve S→C catalog metadata as reviewed
catalog-only/nonblocking; no codec or empty-body claim. Reopen on native body
contract evidence.

## Newly implemented codecs and bounded dispositions

### `0x02CC SMSG_RAID_INSTANCE_INFO` (S→C)

Native registration at `0x0050F285` selects `CGChat::OnRaidInstanceInfo`
(`0x00501030..0x00501133`). The native handler reads `count:u32`, then repeats
one record per count: `map:u32`, `difficulty:u32`, `instance:u64`, `expired:u8`,
`extended:u8`, `time_until_reset:u32`. The field readers at `0x0050107A`,
`0x00501091`, `0x005010A3`, `0x005010B8`, `0x005010DF`, and `0x005010FE`
establish offsets and 22-byte wire records; native 32-byte client storage stride
is not wire stride. Pinned wowdecomp `Ui/ChatFrame.cpp::OnRaidInstanceInfo`
(`0x00501030`, lines 5068–5088) agrees. Pinned wow_messages
`smsg_raid_instance_info.wowm` and generated codec also give count plus 22-byte
records; generated allocation cap and enum wrappers are not imported. AzerothCore
`PlayerStorage.cpp::SendRaidInfo` (lines 6670 onward) writes count and same
fields. Its comment says `expired = 0` while writer emits `uint8(1)`; this is a
source comment/value discrepancy, not a codec restriction. All fields remain
raw. Count feasibility against remaining input precedes allocation. Independent
fixtures `S042-02CC-SC-EMPTY` and `S042-02CC-SC-TWO-RAW-RECORDS` cover zero and
two records; tests cover every strict prefix, hostile count, suffix, exact size,
and encoding.

### `0x007D SMSG_GROUP_LIST` (S→C)

Native `Packet_SMSG_GROUP_LIST` at `.text 0x006D8870` reads four header octets;
`groupType & 0x08` at `0x006D88C0` gates `lfgFlags:u8` and `lfgSlot:u32` before
full group GUID and sequence u32. Member count u32 is read through helper
`0x0047B3C0` at `0x006D8A0C`; `0x006D8B5A–0x006D8CDE` loops over that count,
then `0x006D8CE4` reads the full leader GUID. Native reloads member count at
`0x006D8F18` and tests it at `0x006D8F30`; zero branches past the tail to
`0x006D8FD6`.
The nonzero branch reads loot method u8, master-looter GUID, then threshold,
dungeon difficulty, raid difficulty, and dynamic difficulty u8s via helpers
`0x0047B340`/`0x0047B400` at `0x006D8F3C–0x006D8F75`. Thus the loot-tail
selector is roster member count, not `groupType`. Each member is a NUL-terminated
name, full GUID, and four raw octets. Pinned wowdecomp
`Object/ObjectClient/Player_C.cpp::Packet_SMSG_GROUP_LIST` agrees. Pinned
wow_messages 3.3.5 `smsg_group_list.wowm` omits the conditional LFG pair and its
generated reader selects optional loot from remaining body size rather than an
explicit member-count check; that parser strategy does not change native
selector evidence. Pinned AzerothCore `Group.cpp:1888–1932` writes the LFG pair
and selects loot on `GetMembersCount() - 1`, matching roster count. AC's fixed
group capacity and gameplay-derived values are not wire caps or codec
validation. Minimum-record/suffix feasibility is checked before
reserve/iteration; no 40-member cap is imposed. Independent fixtures
`S042-007D-SC-EMPTY-ROSTER`, `S042-007D-SC-LFG-MEMBER-LOOT`, and
`S042-007D-SC-LFG-TWO-MEMBERS-LOOT` cover no-LFG/zero-member, LFG/single-member,
and two distinct GUID members with loot. Tests exercise all fixture prefixes,
trailing bytes, count infeasibility, and encode-size agreement. The named
regression `group_list_loot_mismatch_reports_member_count_selector` checks both
zero-member and nonzero-member constructor failures report the roster count as
the loot-tail selector; `group_type` selects only the separate LFG pair.

### `0x007E SMSG_PARTY_MEMBER_STATS` and `0x02F2 SMSG_PARTY_MEMBER_STATS_FULL` (S→C)

Native `HandlePartyMemberStats` at `.text 0x006CF9B0..0x006CFE61` dispatches
fields independently on every mask bit. It reads status u16, health/power/level
and zone widths from their individual native calls, position words, 64-bit aura
masks followed by `(spell:u32, flags:u8)` for each set bit, pet values/name, and
vehicle-seat word. Full `0x02F2` consumes an extra leading raw u8 before packed
GUID/mask. Native pet-name destination is local storage, not a wire limit.
Pinned wowdecomp `Player_C.cpp::Packet_HandlePartyMemberStats` agrees on field
order. AzerothCore `GroupHandler.cpp::BuildPartyMemberStatsChangedPacket` and
full-response writer agree on selected-field order/widths and leading byte.
Pinned wow_messages 3.3.5 codecs disagree on status/zone widths and omit the
full-response prefix; preserve the native/client-observed layout, not generated
wrappers. Unknown mask bits remain in original mask; known selected values are
parsed independently. Aura masks are bounded by their native 64 bits, and input
feasibility is checked before iterating. Fixture IDs `S042-007E-SC-MASK-*`,
`S042-007E-SC-ALL-FIELDS-UNKNOWN-MASK`, and
`S042-02F2-SC-LEADING-BYTE-ALL-FIELDS` cover each known single bit, all fields,
unknown bits, and the full prefix. Public tests cover every fixture prefix,
aura/mask mismatch, unknown bits, and round trips. Native passes an 80-byte
pet-name destination to `CDataStore::GetString` (`0x0047B480`). That helper
copies through NUL or fills the destination; at capacity without NUL, it attempts
one extra byte read and advances the datastore cursor, while caller does not
validate the resulting string. This is local-buffer/truncation behavior, not an
established wire maximum or rejected-wire rule. The codec models terminated raw
CString bytes without a guessed cap; over-cap native string handling is not
normalized into protocol validity. All five exact `0x02F2` literal hits are
classified: handler registration `0x006E88DD`, shutdown clear `0x006CE773`,
variant dispatch comparisons inside `HandlePartyMemberStats` at `0x006CF9B9`
and `0x006CFA48`, and `0x0092B9A1`, a local argument in an
`AssertAndCrash`-range helper path, not packet construction.

### Other newly admitted rows

- `0x01D5 MSG_MINIMAP_PING`: native outgoing `CGMinimapFrame_PingLocation`
  (`0x0057ED70..0x0057EFDE`) writes two f32 coordinates; native registered
  `Packet_Group_9` branch reads full GUID then two f32 coordinates. Pinned
  wowdecomp `MinimapFrame_Scripts.cpp` and `Player_C.cpp` agree. Pinned
  wow_messages has separate client/server declarations; AC `MiscPackets.h`
  writer/read paths agree on direction-specific layouts. Fixtures
  `S042-01D5-CS-COORDINATES` and `S042-01D5-SC-GUID-COORDINATES` cover both.
- `0x02E8 SMSG_GROUP_JOINED_BATTLEGROUND`: native receive handler branches on
  raw result and conditionally reads a full GUID for `-11`/`-12`; preserves
  other selector values without enum narrowing. AC `BattlegroundMgr.cpp:248–253`
  writes result and appends GUID for timed-out/failed results. Three independent
  fixtures cover neither GUID and each GUID-bearing selector.
- `0x02FA SMSG_RAID_INSTANCE_MESSAGE`: native `CGChat::OnRaidInstanceMessage`
  (`0x0050CA80..0x0050CCB9`) reads four raw u32s and only for selector `4` reads
  two raw bytes. Pinned wowdecomp `ChatFrame.cpp::OnRaidInstanceMessage`,
  wow_messages `smsg_raid_instance_message.wowm`, and AC `Player.cpp` writer
  branch reviewed. Selector-4 and non-4 fixtures; unknown selectors preserved.
- `0x0320 SMSG_UPDATE_LAST_INSTANCE`: native `CGChat::OnUpdateInstance`
  (`0x004FE100..`) reads one raw u32; wowdecomp and wow_messages agree, and AC
  `PlayerStorage.cpp:6736` writes the map identifier. `S042-0320-SC-MAP-MAX`
  preserves an unrecognized maximum word.
- `0x038E MSG_PARTY_ASSIGNMENT`: native client set/clear senders
  `0x006D7200..0x006D731D` establish role byte, apply byte, full GUID; no native
  server-direction reader/writer established. Pinned wowdecomp sender and
  wow_messages client definition agree; AC provides no body path. Fixture
  `S042-038E-CS-RAW-ASSIGNMENT` preserves unknown raw octets. The two exact
literal hits are the native set/clear sender opcode writes at `0x006D7209` and
`0x006D7299`; both are classified.

### Group candidate dispositions and source comparisons

- `0x0070 CMSG_GROUP_CANCEL` is reviewed catalog-only/nonblocking. Focused
  native reports have no sender, handler-map row, registration,
  protocol-context literal candidate, or correlated `ClientServices::Send` call.
  The `OnGroupCancel` name overlap (`0x006CBD10`) belongs to S→C `0x0071`.
  Its 192 exact immediate hits classify as 114 arithmetic, 25 compare, 19 move,
  29 push, and 5 other instruction uses; arithmetic hits are scalar/stack
  operations, comparisons are local predicates, and moves/pushes are local
  constants/arguments, not datastore writes. Wow_messages
  `world/social/cmsg_group_cancel.wowm` and generated
  `world/shared/cmsg_group_cancel_tbc_wrath.rs` declare/write empty body, while
  AzerothCore `Opcodes.cpp:243` maps the CMSG to `Handle_NULL`; neither
  establishes native client direction/body. Keep catalog metadata with no codec/body claim.
- `0x0075 CMSG_GROUP_UNINVITE` is reviewed catalog-only/nonblocking. Focused
  native report has no sender, handler-map row, registration,
  protocol-context candidate, or correlated send call. The 46 exact hits
  classify as 30 comparisons, two arithmetic, nine moves, four pushes, and one
  other. The `0x75` in `OnGuildEvent` at `0x006D9400` is a local guild-event
  selector; `0x756BB1/0x756BB9` lie in the post-return local table area; and
  `0x92756B` is an `AssertAndCrash` diagnostic argument. Remaining comparisons,
  moves, arithmetic and call arguments are local parser/state uses, not native
  packet construction. Pinned wow_messages
  `world/social/cmsg_group_uninvite.wowm` and generated
  `world/shared/cmsg_group_uninvite_vanilla_tbc_wrath.rs` declare CString; its
  reader narrows size to 1..=256 and UTF-8. AzerothCore
  `HandleGroupUninviteOpcode` reads CString, but sources do not establish native
  client emission. No codec/body claim.
- `0x0077 SMSG_GROUP_UNINVITE` remains reviewed catalog-only/nonblocking, with
  no codec or body claim. Native registration `0x006E8576` maps to
  `OnGroupUninvite` (`0x006CBE10..0x006CBE38`), which reads no payload fields;
  this establishes direction but not empty-body validity or packet boundary.
  Pinned wow_messages `world/social/smsg_group_uninvite.wowm` and generated
  `world/shared/smsg_group_uninvite_vanilla_tbc_wrath.rs` declare/encode empty;
  AzerothCore `Group.cpp:673–675` constructs and sends a zero-byte
  `WorldPacket`. These are lower-priority source candidates, not native body
  proof. The 21 exact hits comprise nine comparisons, two arithmetic
  operations, three moves, four pushes and three other instructions. Pushes at
  `0x006E8574` and `0x006CE57E` are handler registration/teardown;
  `0x006CC70B` is a local guild-result display key and `0x0074B59B` a
  movement-helper argument. Character tests, shifts and data constants are
  local uses. No native sender/body writer is established.
- `0x007C SMSG_GROUP_DESTROYED` remains reviewed catalog-only/nonblocking, with
  no codec or body claim. Native registration `0x006E8592` maps to
  `OnGroupDestroy` (`0x006CBE40..0x006CBE74`), which reads no payload fields;
  this establishes direction but not empty-body validity or packet boundary.
  Pinned wow_messages `world/social/smsg_group_destroyed.wowm` and generated
  `world/shared/smsg_group_destroyed_vanilla_tbc_wrath.rs` declare/encode empty;
  AzerothCore `Group.cpp:862–866` constructs and sends a zero-byte
  `WorldPacket`. These are lower-priority source candidates, not native body
  proof. Its 128 exact hits comprise 48 arithmetic, 40 comparison, 12 move and
  28 push immediates. Pushes at `0x006E8590` and `0x006CE58C` are
  registration/teardown; `Script_SendChatMessage` uses `0x7C` in local markup
  delimiter processing, `OnGuildCommandResult` passes it to a local display
  helper, and mail/DBC occurrences are record strides or local arguments. Other
  text/parser, stack, arithmetic and comparison uses are not packet endpoints.
  No native sender/body writer is established.

This paragraph records a historical checkpoint only. Later sections close
owner-wide literal accounting and per-row native/source review; see
“Final owner-wide native/source closure” at end of this dossier.

## Additional exhaustive literal reviews

The following seven complete opcode corpora add 52 individually classified
references to the earlier 492-hit checkpoint. Reproducer reports and exact
instruction lines are retained in `.upstream/native-12340/spec-042/`; artifact
checksums pass with `(cd .upstream/native-12340 && sha256sum -c spec-042/SHA256SUMS)`.
These classifications are static instruction-context review, not captures or
packet-boundary evidence.

- **`0x013F CMSG_INSTANCE_LOCK_RESPONSE` (6 hits).** `0x00613F1A` is the
  `Script_RespondInstanceLock` opcode write preceding the one-byte response.
  `0x00597ACA` passes `0x013F` as an object-type argument to
  `ClntObjMgrObjectPtr` (`0x004D4DB0`). `0x00633D64` is an operand in
  `StaticDBLoadAll`'s indirect database-loader call sequence. `0x006CEF5E` and
  `0x006D1C01` pass `0x013F` to `FrameScript_SignalEvent` with script strings,
  not to datastore or network helpers. `0x006DB3B8` passes it to
  `CGGameUI__DisplayError` after tabard-save failure. Thus only the first hit
  is a packet endpoint; all six are accounted for.
- **`0x0280 CMSG_GROUP_SWAP_SUB_GROUP` (22 hits).** `0x00573DB5` is the native
  opcode write in `Script_SwapRaidSubgroup`, followed by the two CString writes
  already traced above. `0x00504847` supplies `0x280` bytes to the local
  fill helper `0x0040BB80`; `0x0050486D` is the loop's byte bound (entries
  advance by `0x20`). `0x0050F14F` is a 0x280-byte zero-fill in
  `CGChat__InitializeGame`. `0x0054E53B` is the event-code argument to `FrameScript_SignalEvent` in
  `CGBattlefieldInfo__OnBattlefieldList`. `0x0054F0C4`, `0x0068A515`,
  `0x0076A2E4`, `0x00769E9A`, `0x0076A359`, `0x009CD823`, `0x009CD903`, and
  `0x009CD963` are graphics/display-mode dimensions or resolution records;
  surrounding constants include 640-by-480 dimensions. `0x005BFEA4`,
  `0x005BFEEC`, `0x005C1163`, `0x005C12BA`, and `0x005C1348` test local
  calendar-event flag masks. `0x0082F7A8` and `0x00834225` test model/render
  state masks. `0x00896C95` supplies a 0x280-byte local buffer length to a helper in
  `_SPIRIT_IP_MR_V3_NAME_192`; `0x00981516` supplies 0x280 to local helper
  `0x0076E540` in `CPlaneParticleEmitter__Clone`. These contexts contain no
  datastore opcode write, handler registration, or network send. All 22 hits
  are classified.
- **`0x028F CMSG_GROUP_ASSISTANT_LEADER` (5 hits).** `0x00573F5B` and
  `0x0057403B` are the native promote/demote opcode writes. `0x004DA680`
  passes `0x028F` as an argument to local helper `0x0076E540` in
  `CGlueMgr__Resume`; `0x005AD583` passes it as the event-code argument to
  `FrameScript_SignalEvent` alongside a script string; `0x006CC1A4` passes it to local display-error
  helper `0x005216F0` in `OnGroupCommandResult`. No other packet endpoint.
- **`0x0292 CMSG_SET_SAVED_INSTANCE_EXTEND` (2 hits).** `0x0050DD2C` is the
  native sender opcode write. `0x006CC212` is a local error selector passed
  by `OnGroupCommandResult` to `0x005216F0`. Both exact hits are classified.
- **`0x02E8 SMSG_GROUP_JOINED_BATTLEGROUND` (7 hits).** `0x0054E23F` is
  lifecycle shutdown and `0x0054E760` is initialization/receive registration.
  `0x0072BC73`, `0x0073E843`, and `0x0088ABD3` adjust local stack frames;
  `0x007FDAF7` is an array-offset adjustment in spell-modifier code.
  `0x008F8D45` passes `0x02E8` to local helper `0x008CFF30` with a string and
  object context, not to datastore or network code. All seven references are
  classified; only the lifecycle pair participates in handler registration or
  teardown.
- **`0x02FA SMSG_RAID_INSTANCE_MESSAGE` (2 hits).** `0x005075CC` is handler
  shutdown and `0x0050F290` is receive registration in `CGChat`; the handler
  body layout is separately traced in its native reader. No other references.
- **`0x0321 MSG_RAID_TARGET_UPDATE` (8 hits).** `0x00574311` is handler
  shutdown-clear; `0x005756CA` is receive registration. `0x00574C7E` is the
  native target-set sender. `0x0057562B` begins the roster reset entry; its
  `0xFF` marker byte is written before `ClientServices::Send` at `0x0057565E`.
  The unlabelled block at `0x006D909F` also constructs marker `0xFF`, calls the
  byte writer with it, then calls `ClientServices::Send` at `0x006D90D6`; it is
  a second reset sender, not a guessed body from its literal alone.
  `0x004DFE15` initializes a local `ComponentData` field-offset table;
  `0x004EDA45` and `0x004EDAD9` add `0x321` to local character-component
  addresses. These three are not packet paths. All eight hits are classified.

The additional corpus count is 52 (6 + 22 + 5 + 2 + 7 + 2 + 8); cumulative
reviewed count at this historical checkpoint was 544/1,561 across 25 opcode
corpora. This checkpoint is superseded by the final 1,561/1,561 literal and
per-row source/native closure recorded at end of this dossier.

### `0x0076 CMSG_GROUP_UNINVITE_GUID` complete literal-hit review (25 hits)

The exhaustive identity-pinned cross-reference contains 25 exact `0x0076`
immediate hits. `0x006D43C9` is the only protocol endpoint: native
`CGPlayer_C::Uninvite` writes this opcode, full GUID, and target CString, as
traced above. The other 24 hits are classified by address and instruction
context:

- `0x005300E0` is a local byte-field store in an unlabelled region following
  `CGBarberShop::EnterWorld`; it is not a datastore write or send.
- `0x00530367`, `0x0053041D`, `0x005B2011`, `0x005B38AC`, `0x005E02B5`, and
  `0x005E6624` store local tags/bytes in tutorial, achievement-tracking, and
  quest-tracking save/load routines. These are local persistence buffers, not
  packet serialization.
- `0x005B07B0` and `0x005B0BB3` use `0x76` as a local currency-list lookup
  value in `Script_GetCurrencyListInfo` and `Script_GetBackpackCurrencyInfo`.
  `0x006306F5` and `0x006308AB` use it in local currency-token tooltip paths.
- `0x005CF2F8` is an error selector passed to `CGGameUI::DisplayError` in
  `Script_OfferPetition`. That function's separate `ClientServices::Send` path
  writes opcode `0x01C3` at `0x005CF3BB`; the send-call correlation is not a
  `0x0076` packet path.
- `0x0062E10F` is a local equipment-slot range comparison in
  `CGTooltip_SetInventoryItem`; `0x0071D57E` is a local value comparison in an
  unlabelled function block. Neither reaches a message helper.
- `0x006CC777` passes `0x76` to `CGGameUI::DisplayError` from
  `OnGuildCommandResult`, not to a serializer.
- `0x00766F8C` compares a character in local integer-list parser
  `CVarIntListWrapper::GetNextValue`; this is text parsing, not network framing.
- `0x007697E4`, `0x0076B289`, `0x0076B295`, `0x0076B29D`, and `0x0093CA65`
  lie in unlabelled/misaligned linear-disassembly regions whose bytes decode as
  nonsensical arithmetic/control data (including `enter`/`adcb` forms), not
  calls or datastore operations. These exact-value matches are not wire
  endpoints; linear decoding does not establish code semantics for these bytes.
- `0x007D9700` adds `0x76` to a local array index in `PolyClipper::Clip`.
- `0x0085A9D8` pushes local qsort element count `0x76` before calling
  `qsort` (`0x0040BE50`), with element stride `0x14`; this is not a packet
  count or send.
- `0x008E4C87` passes `0x76` to local `AssertAndCrash` diagnostics with a
  static string/object context; no datastore or send path follows.

The native sender and every remaining exact hit are accounted for. This closes
only this row's literal corpus; no additional client direction or layout is
inferred. The full hit list is reproducible from
`.upstream/native-12340/spec-042/0076-CMSG_GROUP_UNINVITE_GUID-all-literals.txt`
and `.upstream/native-12340/spec-042/all-literal-crossrefs.tsv`.

### `0x0079 SMSG_GROUP_SET_LEADER` complete literal-hit review (15 hits)

The 15-hit corpus has two lifecycle references: `0x006E8582` is receiver
registration and `0x006CE585` is shutdown clear. `0x006CC79F` passes `0x79` to
`CGGameUI::DisplayError` from `OnGuildCommandResult`. The other twelve hits
are local code/data references, not message endpoints: `0x00417D38` is a local
switch-produced byte followed by a local branch; `0x00481DF6` is a language
rule comparison; `0x004F7A3C` lies immediately after the bounded
`CGWorldFrame::PerformDefaultAction` function; `0x007221BC` compares a local
wound-animation selector; `0x007380A3`, `0x0073BD46`, and `0x0073C023` are
local unit/animation state comparisons; `0x0076B2DA` compares text while
writing a local execution log; `0x008678B8` is an immediate in the local
`compress_block` routine; `0x009179C3` is inside an `AssertAndCrash`-range
local branch; and `0x0079E689`/`0x0079EFD5` are linear-decoder `inl`/far-jump
forms in unlabelled data-like regions, not `ClientServices` or datastore
calls. All 15 exact hits are accounted for; there is no native client sender
or additional body contract. Full native receive/source contract remains the
one CString documented above. Literal report:
`.upstream/native-12340/spec-042/0079-SMSG_GROUP_SET_LEADER-all-literals.txt`.

### `0x007A CMSG_LOOT_METHOD` complete literal-hit review (33 hits)

`0x006D46D9` is the native `SetLootMethod` opcode write; `0x006CC7B7` passes
`0x7A` to `CGGameUI::DisplayError` from `OnGuildCommandResult`. The remaining
31 hits are unrelated local text, rendering, parsing, or numeric operations:
`0x00415DE0`, `0x004628CA`, `0x004819CD`, `0x00481B3F`, `0x0050F9E0`,
`0x005F57F5`, `0x005F59A4`, `0x0076E8A6`, `0x0076EA0E`, `0x0077ED69`,
`0x0077ED82`, `0x0077EDAC`, `0x0077EE00`, `0x007E0F48`, `0x007E20AA`,
`0x0088E409`, `0x0088E594`, `0x008D23E7`, `0x00916F4D`, and `0x00918A2E`
are character/letter comparisons in text, language, console-key, addon-name,
Latin-1, or name-case routines (many test ASCII `z`); `0x0086B637` is a local
processor-frequency parser comparison. `0x008344FE`, `0x009BD1E5`, and
`0x009BD3ED` are local arithmetic/state comparisons in rendering code;
`0x009C3E44` is a local Battlenet object-construction comparison.
`0x00877CB8` and `0x00877CBC` are local byte-register immediates outside a
packet path; `0x008E6633` is a local pushed scalar; `0x008C407B`, `0x008C40D7`, and
`0x0092D489` are local scalar comparisons. No non-endpoint reference reaches a
datastore field helper, message finalizer, handler registration, or
`ClientServices::Send`. All 33 exact hits are classified. The codec's source
comparison and 16-byte contract remain as documented above. Literal report:
`.upstream/native-12340/spec-042/007A-CMSG_LOOT_METHOD-all-literals.txt`.

### `0x007B CMSG_GROUP_DISBAND` complete literal-hit review (36 hits)

`0x006D4549` is the opcode write in native `CGPlayer_C::LeaveGroup`, traced
above as an opcode-only send. The other 35 exact hits are non-network local
uses. `0x004AC14A` initializes a JPEG error-structure field in
`jpeg_std_error`; `0x004F52C5`/`0x004F52EC` are local field-count arithmetic
and comparison in `CGUnit::TotalFieldsSaved`; `0x00579CA3`, `0x00579DF4`, and
`0x00579E63` are spell-text parser token/brace operations. `0x006C0358` is a local array-length comparison in
`TSGrowableArray_C3Vector::ReallocAndClearData`; `0x006CC7CF` is a local
`CGGameUI::DisplayError` selector in `OnGuildCommandResult`.
`0x007B12A4` and `0x00857C8C` are misaligned linear-disassembly `adcb`/`outl`
forms in unlabelled regions, not packet calls. `0x008083AD` compares a local
spell-failure result. `0x0083E5C6`, `0x0083E769`, `0x0083F37D`, `0x00841A67`,
`0x00841B5A`, `0x008420CD`, `0x008421FC`, and `0x008424F5` belong to local
spell/script parser token and branch handling. `0x0085F8A0`, `0x0085F8A6`, `0x0085FA32`, and `0x0085FD6C` are local
comparisons/pushed scalar in the LCD/layout parser region, not world message
code. `0x0086BF53` is a local OS-path byte immediate;
`0x00876F33` is shader-effect parser token handling;
`0x0088FD83`/`0x0089013A` are local BSN primitive-copy comparisons;
`0x008D1D1D` is in local Grunt/client-library code. `0x0099FAA8`,
`0x0099FE01`, and `0x0099FE91` are local parser character comparisons;
`0x009325A4` is a local pushed scalar in an unlabelled block;
`0x009CABD7` and `0x009D5EB7` are local scalar/immediate references outside
message routines. `0x004AB41A` is a local immediate in the JPEG processing
region. These and the remaining local compare/move sites contain no datastore
helper, network finalizer, or send call. All 36 references are accounted for;
only the native
sender is a packet endpoint. Literal report:
`.upstream/native-12340/spec-042/007B-CMSG_GROUP_DISBAND-all-literals.txt`.

### `0x007D SMSG_GROUP_LIST` complete literal-hit review (35 hits)

Native handler registration and shutdown clear are `0x006E85AF` and
`0x006CE59A`; `0x006CC818` passes the value to local `DisplayError` from
`OnGuildCommandResult`. The other 32 references are unrelated local code/data:
`0x0046EF3B`, `0x006A0395`, `0x00818175`, `0x00922397`, and
`0x009B7574` are standalone local scalar operations; `0x00579CB9`,
`0x00579DF9`, and `0x00579E68` are spell-text parser brace/token handling;
`0x007568C7` is a local `OnUnitCombatEvent` callback argument;
`0x007CF7CF` is a local map-chunk cleanup argument. `0x0083CC58` and
`0x0083DC70` initialize local rendering/sequence fields. Regex/parser work
accounts for `0x0083E625`, `0x0083E790`, `0x0083E7AB`, `0x0083E7C4`,
`0x0083E8A3`, `0x0083E8B8`, `0x0083E8F1`, `0x0083E935`, and `0x0083E960`.
`0x0085F8D0`/`0x0085FA34` are in the local LCD/layout parser region;
`0x00876F43` is shader parser token handling. `0x009014D3`, `0x00906386`,
`0x00909431`, and `0x0090C0B9` store local scalar `0x7D` at object offset
`0x468`; they do not call a message writer or endpoint. `0x0093CA69` is an
unlabelled linear-decoder `enter` form, while `0x0099FAE9`, `0x0099FE06`, and
`0x0099FE96` are local parser character constants. No non-endpoint hit reaches
message registration, datastore helpers, finalization, or `ClientServices::Send`.
All 35 hits are accounted for. This does not alter the already documented
branching group-list contract. Literal report:
`.upstream/native-12340/spec-042/007D-SMSG_GROUP_LIST-all-literals.txt`.

### `0x007E SMSG_PARTY_MEMBER_STATS` complete literal-hit review (31 hits)

Native handler registration and shutdown clear are `0x006E88CF` and
`0x006CE76C`; `0x006CC82C` passes `0x7E` to local `DisplayError` from
`OnGuildCommandResult`. The remaining 28 references are unrelated local
operations: `0x004012C5`, `0x004F82AF`, `0x00542222`, `0x0068D1EE`,
`0x006E3964`, `0x008036B0`, `0x008036CB`, `0x008036E6`, `0x0080374F`,
`0x00803764`, `0x00803813`, `0x0086C5F6`, and `0x00951D36` are scalar or
character comparisons in local file/object, world-frame, spellbook, graphics,
event, or script paths. `0x004BA220` initializes a local async-file object;
`0x004D3C49` is a local `IncTypeId` comparison; `0x005C66F9`,
`0x00922352` are local pushed scalars. `0x0069C469`, `0x006B0746`,
`0x006B4E9E`, `0x0071DBFD`, and `0x007241DF` are local arithmetic operations.
`0x004F7FE8` and `0x008D8978`, `0x008D897C`, `0x008D8980`,
`0x008D8984` are isolated linear-decoder arithmetic forms outside message
routines; `0x0085E9BE` is a local immediate load. None of these other hits
reaches a message registration, datastore helper, finalizer, or
`ClientServices::Send`. All 31 exact hits are classified. The previously
traced native mask-conditioned receiver contract remains unchanged. Literal
report: `.upstream/native-12340/spec-042/007E-SMSG_PARTY_MEMBER_STATS-all-literals.txt`.

### `0x01D5 MSG_MINIMAP_PING` complete literal-hit review (13 hits)

`0x0057EF45` is the native client sender opcode write;
`0x006E898D`/`0x006CE7DA` are receiver registration/teardown. Eight exact hits
(`0x005528B4`, `0x00558C3C`, `0x00558F0E`, `0x0055900E`, `0x0055B75A`,
`0x0055BDA0`, `0x0055D291`, `0x0055D30D`) pass `0x01D5` to
`FrameScript_SignalEvent` as local LFG script-event IDs.
`0x0063475A` is a local `StaticDBLoadAll` indirect-callback argument;
`0x007166A4` passes the value to `ClntObjMgrObjectPtr` as a local object-type
argument in `CGUnit_C::ShouldFadeIn`. These are not packet endpoints. All 13
literal hits are classified; source/native wire contract remains documented
above. Literal report:
`.upstream/native-12340/spec-042/01D5-MSG_MINIMAP_PING-all-literals.txt`.

### `0x02CC SMSG_RAID_INSTANCE_INFO` complete literal-hit review (16 hits)

`0x0050F280`/`0x005075C2` are handler registration/teardown. The other 14
exact hits are local uses: `0x0052C512` is a `DisplayError` selector;
`0x0056843C` and `0x0056BB83` pass the value to `FrameScript_SignalEvent`;
`0x0051C453`, `0x005A9E23`, `0x005AA5C6`, `0x006D3DF3`, `0x00734FD3`,
`0x00768666`, and `0x008020C3` are local stack-frame size arithmetic;
`0x0077D9D4` and `0x0077DC0A` are local stack-trace buffer/parser arguments;
`0x007DA586` is a local allocator/report argument; `0x009D2C32` is a local
`AssertAndCrash` diagnostic argument. None is a message writer, body reader,
handler registration, or `ClientServices::Send`. All 16 exact hits are
classified; the 16-byte counted-record codec contract remains unchanged.
Literal report:
`.upstream/native-12340/spec-042/02CC-SMSG_RAID_INSTANCE_INFO-all-literals.txt`.

### `0x0320 SMSG_UPDATE_LAST_INSTANCE` complete literal-hit review (27 hits)

`0x0050F2C0`/`0x005075EA` are native handler registration/teardown. The other
25 exact hits are local numeric uses: `0x00424298` and `0x0061BFF8` are stack-size arithmetic; `0x00466080`,
`0x004F9CB5`, `0x004FADDA`, `0x005E69F3`, `0x005E71A7`, `0x0061C034`,
`0x006272F7`, `0x006B31CA`, `0x006B31DC`, `0x006B7E44`, `0x006B7E5F`,
`0x009D2790` are local allocation, callback, or helper arguments;
`0x004A8FEB`, `0x006E6382`, `0x0095E413`, and `0x00993836` are local scalar
dispatch/comparison operations; `0x0054F141`, `0x00769E86`, `0x0076A373`,
`0x0076ACBE`, `0x009CD863`, `0x009CD933`, and `0x009CD993` are local stored
constants or buffer-size fields. No non-lifecycle hit reaches datastore
read/write helpers, finalization, handler registration, or `ClientServices::Send`.
All 27 exact hits are classified; the one-u32 receiver and source comparison
remain unchanged. Literal report:
`.upstream/native-12340/spec-042/0320-SMSG_UPDATE_LAST_INSTANCE-all-literals.txt`.

### `0x006F SMSG_GROUP_INVITE` complete literal-hit review (31 hits)

`0x006E8547`/`0x006CE569` are native handler registration/teardown. The 29
remaining exact references are local operations: `0x004105D1`, `0x004107DF`,
`0x004161B1`, `0x004163C3`, `0x0057A165`, `0x007E1340`, `0x007E1353`,
`0x007E146C`, `0x0088FCF0`, `0x0088FDC4`, `0x0089045F`, `0x00890559`,
`0x009B63F1`, `0x009B640E`, `0x009B9B28`, `0x009B9B69`, `0x009BCB07`, and
`0x009BCB48` are local character/parser/scalar comparisons (including ASCII
`o` tests). `0x00814D96` is a local XML-tree helper argument;
`0x004AD82E`, `0x008E8A32`, and `0x009A6B35` are local pushed scalar arguments.
`0x006F18AE`, `0x00715032`, `0x0073B8AE`, `0x0080361D`, `0x0086930E`, and
`0x00890345` are local scalar stores/immediate loads; `0x0083685D` is local arithmetic.
No non-lifecycle reference reaches datastore helpers, message finalization,
handler registration, or `ClientServices::Send`. All 31 exact hits are
classified; the S→C receiver contract remains as documented above. Literal
report: `.upstream/native-12340/spec-042/006F-SMSG_GROUP_INVITE-all-literals.txt`.

### `0x0071 SMSG_GROUP_CANCEL` complete literal-hit review (31 hits)

`0x006E8558`/`0x006CE570` are handler registration/teardown. The other 29
exact references are local: `0x004DF5E8`, `0x0058C5B0`, `0x00575771`,
`0x006B7B36`, `0x00711A88`, `0x0071B551`, `0x0071B55D`, `0x0071B561`,
`0x0071B569`, `0x0071B571`, `0x0071B7D5`, `0x0071B7DD`, `0x0071B7E1`,
`0x0071B7E9`, `0x0071D3CC`, `0x0071D49D`, `0x0071D98C`, `0x0071EC8D`,
`0x00863B7A`, `0x00863BEC`, `0x00863E73`, `0x00863EF4`, `0x00864D72`,
`0x008697C7`, `0x0086A0BE`, `0x0086A29C`, `0x0094D8B6`, `0x009B63E1`,
`0x009B9AFC`, and `0x009BCADC`. These are local allocation/helper arguments,
state values, arithmetic, deflate routines, OS-input routines, or parser/code
data immediates; no non-lifecycle hit reaches message read/write helpers,
registration, finalization, or `ClientServices::Send`. All 31 exact hits are
classified. Literal report:
`.upstream/native-12340/spec-042/0071-SMSG_GROUP_CANCEL-all-literals.txt`.

### `0x0072 CMSG_GROUP_ACCEPT` complete literal-hit review (24 hits)

`0x006D4459` is the native sender opcode write. The other 23 references are
local: `0x0046CE90`, `0x00575771`, `0x005987C1`, `0x006CCA72`, `0x006D988B`,
`0x0071E29A`, `0x00763D8C`, `0x00764439`, `0x0077CCF5`, `0x00818585`,
`0x008908E9`, `0x009669EB`, and `0x0099FF10` are local helper/event arguments,
state values, or text/parser operations; `0x00575771` is an `SMemAlloc`
metadata argument, not a packet opcode. `0x00476CC3`/`0x00478A2E` are BZ2
compression/decompression values; `0x004FCF72`, `0x00579089`, and
`0x008908E9` are local text/scalar comparisons; `0x0072B47D`, `0x0072B491`,
`0x0072B495`, `0x0072B499`, and `0x0072B645` are local register immediates;
`0x006CC66D` is a `DisplayError` selector. `0x00575771` and all other local
uses have no datastore writer, finalizer, or send path. All 24 exact hits are
classified. Literal report:
`.upstream/native-12340/spec-042/0072-CMSG_GROUP_ACCEPT-all-literals.txt`.

### `0x0073 CMSG_GROUP_DECLINE` complete literal-hit review (37 hits)

`0x006D44D9` is the native sender opcode write. The other 36 exact references
are local text, audio, rendering, or parser operations: `0x00410943`,
`0x00416521`, `0x00481DB4`, `0x00481DCF`, `0x004AC0CE`, `0x004CF25B`,
`0x004CF2B8`, `0x005780C5`, `0x005780EC`, `0x00604EE8`, `0x006D93A2`,
`0x00730C51`, `0x00730C9D`, `0x0073B11D`, `0x0073B121`, `0x0073B125`,
`0x0073B70D`, `0x0073BA81`, `0x0073BAA9`, `0x0073BAB1`, `0x0073BAC5`,
`0x0073D2A4`, `0x0073D2A9`, `0x0073D2AD`, `0x007E1529`, `0x0083452E`,
`0x00890122`, `0x008FE701`, `0x008FE70B`, `0x0096D3DA`, `0x0099B56F`,
`0x0099FF45`, `0x009AFF82`, `0x009B6413`, `0x009B9B77`, and `0x009BCB56`.
They are local arithmetic/immediates, text-character parsing, footstep/audio
state, or guild-event selection; none reaches network datastore, finalization,
handler registration, or `ClientServices::Send`. All 37 exact hits are
classified. Literal report:
`.upstream/native-12340/spec-042/0073-CMSG_GROUP_DECLINE-all-literals.txt`.

### `0x006E CMSG_GROUP_INVITE` complete literal-hit review (65 hits)

`0x006D4345` is the native sender opcode write; `0x006CC733` is a local
`DisplayError` selector. The other 63 exact hits are unrelated local uses:
`0x004107DA`, `0x004163BE`, `0x006E43F8`, `0x006E4445`, `0x006E44D5`,
`0x0071DA49`, `0x0071DACE`, `0x00733208`, `0x00733A2A`, `0x00734013`,
`0x0088FD76`, `0x0088FDF7`, and `0x00890671` are
local character/scalar comparisons; `0x0045F73B`, `0x0045F791`, `0x006DA35A`,
`0x006F7BE8`, `0x006F9BE4`, `0x00702A1E`, `0x0073AA15`, `0x0073B86D`,
`0x00803680`, `0x0086931A` are local state/constant stores; `0x0045F74D`,
`0x0045F7A3`, `0x00756B4C`, and `0x00819C61` are local helper arguments.
Sound/effect locals account for `0x004CFCE1`, `0x004D0626`, `0x004D06E7`,
`0x004D0774`, `0x004D0823`, `0x004D086A`, `0x006F7F75`, `0x00746793`,
`0x00746A63`, `0x00746F54`, `0x0074714F`, `0x00747438`,
`0x0074765D`, and `0x007632D7`. `0x0069C465`, `0x006E41AD`, `0x006E41C9`, and `0x008D882C` are local
arithmetic operations; the exact-hit
set's text/parser references are `0x0076B2B7`, `0x00772C99`, `0x00772DD2`,
`0x007E148D`, `0x007E164A`, `0x00818597`, `0x0096D3FE`, `0x0096D415`,
`0x0099531D`, `0x0099F535`, and `0x009AFF7C`. Remaining isolated linear
`aam`/`aad`/`inl` forms are `0x006ED76D`, `0x006ED785`, `0x006ED789`,
`0x006ED791`, `0x006ED795`, `0x006ED7AD`, and `0x008D8830`; none is a packet
call. All 65 exact hits are classified; no non-endpoint reference reaches a
message reader/writer, registration, finalizer, or `ClientServices::Send`.
Literal report:
`.upstream/native-12340/spec-042/006E-CMSG_GROUP_INVITE-all-literals.txt`.

### `0x0214 SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` complete literal-hit review (46 hits)

`0x005EDEE0` is native handler registration. The other 45 references are
local: 35 arithmetic-immediate operations at `0x004E48E3`, `0x00570753`,
`0x0058A690`, `0x0058A6A7`, `0x0058A780`, `0x0058A797`, `0x0058A826`,
`0x0058B107`, `0x0058B193`, `0x0058B372`, `0x0058B778`, `0x0058B99B`,
`0x0058B9DD`, `0x0058BA0B`, `0x0058BA4D`, `0x0058BCBE`, `0x0058BE7A`,
`0x0058BF1D`, `0x0058BFBA`, `0x0058C05A`, `0x0058CC5B`, `0x0058CCF1`,
`0x0058D3BA`, `0x0058D46A`, `0x0058D983`, `0x0058DC0E`, `0x0058DC78`,
`0x0058DCD8`, `0x005C4B63`, `0x005C5163`, `0x005CBAE3`, `0x00818F63`,
`0x00851C33`, `0x0087E023`, and `0x0094DAB8` are local stack-size, record
stride/index, or buffer arithmetic in UI, quest, gossip, guild, script, and
voice code. The two comparisons `0x0068D203` and `0x006A05BE` are local graphics
parameter tests. Of nine pushes, `0x005EDEE0` is the sole protocol lifecycle
reference; `0x004958B9` is `CSimpleTop::RegisterForEvent`, `0x006CCD35` is a
`DisplayError` selector, `0x00869A06` is an OS-input helper argument, and
`0x0040DF33`, `0x0040E261`, `0x005EDB19`, `0x00773413`, and `0x0088C6B9` are
local scalar/helper arguments outside message writer/reader paths. No hit is a
native sender or additional body branch. All 46 exact hits are classified;
the selector-body source discrepancy remains documented above. Literal report:
`.upstream/native-12340/spec-042/0214-SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT-all-literals.txt`.

### `0x0074 SMSG_GROUP_DECLINE` complete literal-hit review (84 hits)

`0x006E8566`/`0x006CE577` are native handler registration/teardown. The other
82 references are local operations: 49 arithmetic immediates at
`0x004192F7`, `0x0042C48E`, `0x0044BD68`, `0x00452B9E`, `0x00465783`,
`0x00465873`, `0x004945A3`, `0x004ED6D3`, `0x004ED903`, `0x004F47B3`,
`0x005AE863`, `0x005DF20B`, `0x00695DC3`, `0x0069C479`, `0x006C1713`,
`0x006DB513`, `0x006F5FB6`, `0x006F7236`, `0x006FF6D3`, `0x00740CE1`,
`0x00740CE5`, `0x00740CED`, `0x00740CF5`, `0x00740CFD`, `0x007483E4`,
`0x0075BC53`, `0x0077E2CD`, `0x007C2E73`, `0x007C6153`, `0x007D4AB3`,
`0x007E6AC3`, `0x0082241B`, `0x00822462`, `0x008225C2`, `0x008227DC`,
`0x0088D21C`, `0x0088D23E`, `0x00892796`, `0x008927B9`, `0x008B93F3`,
`0x008D889C`, `0x0092ADB3`, `0x0095AD3D`, `0x00980B73`, `0x00999F93`,
`0x009A558F`, `0x009C5956`, `0x009C64CC`, and `0x009C65E1` are stack,
structure-offset, buffer, or rendering arithmetic. Seventeen comparisons at
`0x00579128`, `0x00645C81`, `0x006BD761`, `0x006C0F54`, `0x0076BED9`,
`0x007E0B47`, `0x007E174C`, `0x0080F791`, `0x00817B5B`, `0x0084C308`,
`0x0099FF0B`, `0x009B63F6`, `0x009B643A`, `0x009B9B3E`, `0x009B9BB7`,
`0x009BCB1D`, and `0x009BCB97` are local text/scalar tests. Twelve moves at
`0x00427A4E`, `0x00434EC0`, `0x00455695`, `0x004B78B6`, `0x0061B53C`,
`0x0061B555`, `0x006D93AC`, `0x0091510B`, `0x00915238`, `0x009158DB`,
`0x00915A08`, and `0x00986AF1` store local string/state values. The two
remaining pushes `0x00645C86` and `0x009CFFA2` are local helper arguments;
`0x007416DD`/`0x00749C11` are isolated linear-decoder arithmetic/far-call
forms in unlabelled code/data. No non-lifecycle reference reaches packet
reader/writer helpers, finalization, or `ClientServices::Send`. All 84 exact
hits are classified. Literal report:
`.upstream/native-12340/spec-042/0074-SMSG_GROUP_DECLINE-all-literals.txt`.

### `0x0078 CMSG_GROUP_SET_LEADER` complete literal-hit review (154 hits)

The cached corpus has 54 compare, 53 arithmetic, 36 push, and 11 move
immediates. `0x00573E7B` is the sole native sender opcode write;
`0x006CC78B` passes `0x78` to `DisplayError`. All other compare/arithmetic/move
hits are local character/scalar comparisons, stack/record offsets, object and
geometry calculations, or local string/data stores. Among the other pushes,
`0x0041CD49`, `0x0041CD57`, `0x0041CD94`, `0x0041CD9F`, `0x0041CDAC`,
`0x0041CDF8`, `0x0041CE95`, `0x0041CEA2`, `0x0041D02F`, `0x0041D03C`,
`0x0041D042`, `0x0041D048`, `0x004293C4`, `0x0042942C`, and `0x0042949C` are
local Win32/Godot error/API arguments. `0x00554571`, `0x0055B15E`,
`0x0055C535`, `0x0055C8B1`, and `0x0055D52C` are `memset` size arguments for
local LFG state records, not datastore writes. `0x006CEF72`, `0x006D1C15`, and
`0x006E1F06` are local `FrameScript_SignalEvent` IDs; `0x00770D5D` is an
allocator argument; `0x00932584` is a local diagnostic argument. Remaining
pushes are local DB-load, joystick, exception, or map-event helper arguments.
`0x00435435`, `0x00552852`, `0x005F98F8`, `0x0063DD36`, `0x0064D7B6`,
`0x0077282A`, `0x007BD803`, `0x00991335`, and `0x00991343` are local helper,
DB-load, joystick, exception, or map-event arguments. No other hit reaches a
datastore writer, message finalizer, handler registration, or
`ClientServices::Send`. All 154 exact hits are classified;
the sole packet endpoint and full-GUID body remain as documented above.
Literal report: `.upstream/native-12340/spec-042/0078-CMSG_GROUP_SET_LEADER-all-literals.txt`.

### `0x007F SMSG_PARTY_COMMAND_RESULT` complete literal-hit review (260 hits)

Native registration `0x006E859E` and shutdown clear `0x006CE593` are the only
protocol-related literal uses; handler body/source comparison is documented
above. The exhaustive 260-hit corpus classifies as 81 arithmetic-immediate,
73 compare-immediate, 40 push-immediate, 39 move-immediate, and 27 other
instruction uses. Arithmetic hits are local 7-bit masks, stack sizes, offsets,
and compression/connection utility operations; comparisons and moves are local
scalar, string, UI, or data-structure tests/stores. The push corpus consists of
local Win32/API failure arguments, UI/script helpers, allocator/diagnostic
arguments, and the two lifecycle operands; no additional datastore writer,
message finalizer, or `ClientServices::Send` call appears. The 27 other forms
are isolated `int $0x7f`, `aam`, `adc`, and related linear-decoder forms in
unlabelled/data-like regions, not packet endpoints. No literal hit outside the
two lifecycle operands reaches native message dispatch or construction. All 260
exact hits are classified. Literal report:
`.upstream/native-12340/spec-042/007F-SMSG_PARTY_COMMAND_RESULT-all-literals.txt`.

## Final owner-wide native/source closure

The cached reports under `.upstream/native-12340/spec-042/` were used as
navigation aids, then each row's endpoint/control flow was reviewed against the
pinned build-12340 `.text` disassembly. All exact literal hits across the 58-row
inventory are adjudicated (1,561 total; per-row counts and dispositions are
listed above). Literal values alone were not treated as endpoint or body proof.
The [scope matrix and reviewed contracts](../../specs/implemented/SPEC-042-groups-and-raids.md)
and [coverage ledger](../../specs/COVERAGE.md) resolve each row/direction as a
codec contract or a bounded no-codec disposition. Native/source disagreement
and controlling rationale are recorded in the row notes and
[`KNOWN-ORACLE-BUGS.md`](../../specs/KNOWN-ORACLE-BUGS.md).

Source comparison used wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Matching declarations, generated
codecs, helper reads/writes, and AC packet readers/writers are cited per row.
The pinned wow_messages checkout has no packet-specific test/fixture corpus for
these bodies; `ember_output` is schema output, not expected wire bytes. No
upstream test fixture was used as an independent oracle. The pinned AzerothCore
`src/test` tree has no matching group/raid protocol packet tests; packet
readers/writers and their helpers were inspected directly. AzerothCore output
is corroboration only; policy and canonical-value choices are not imported as
wire validity. Missing source declarations/readers/writers are recorded as
source gaps, not agreement or proof of native absence.

Focused source comparison for the disputed empty candidates:

- Native disassembly is controlling. `0x0077` registration at `0x006E8576`
  targets `OnGroupUninvite` (`0x006CBE10..0x006CBE38`); `0x007C` registration
  at `0x006E8592` targets `OnGroupDestroy` (`0x006CBE40..0x006CBE74`). Neither
  body performs datastore reads. The pinned wowdecomp reconstruction in
  `Object/ObjectClient/Player_C.cpp` defines matching
  `Packet_SMSG_GROUP_UNINVITE` and `Packet_SMSG_GROUP_DESTROYED` handlers with
  no message reads; this locates/reconstructs those callbacks, not server body
  layout. Native handler registration and all opcode-literal contexts are
  retained in `.upstream/native-12340/message-handler-excerpts/` and
  `.upstream/native-12340/spec-042/`.
- Pinned wow_messages declarations `world/social/smsg_group_uninvite.wowm:3`
  and `smsg_group_destroyed.wowm:3` have no fields. Generated shared codecs'
  `read_inner` reject nonzero declared body sizes, `size_without_header` returns
  zero, and `write_into_vec` writes no bytes. Those generated parser/serializer
  rules directly express the source schema; they do not raise its evidence
  above native disassembly. No message-specific checked-in packet test/capture
  fixture was found; generated `to_test_case_string` is dynamic schema output,
  not an independent expected-byte fixture.
- Pinned AzerothCore `Groups/Group.cpp` constructs `SMSG_GROUP_UNINVITE` with
  `data.Initialize(SMSG_GROUP_UNINVITE, 0)` in `Group::RemoveMember` and sends
  it; `SMSG_GROUP_DESTROYED` similarly uses `Initialize(..., 0)` before
  `SendDirectMessage`. `WorldPacket::Initialize` calls `clear` and `reserve`;
  `ByteBuffer::clear` zeroes read/write positions, while `ByteBuffer::size`
  reports storage length, so these AC writes have zero bytes. There are no
  matching AC group/raid packet tests in pinned `src/test`. This establishes AC
  output only. The client binary provides no server-side writer to inspect;
  reviewed native body evidence is receiver-only, so both slots remain
  catalog-only without body claims.
- For `0x03C6`, native `CGRaidInfo::CheckReadyCheckTime` writes opcode at
  `0x00573612` and sends without payload. Native `InitializeGame` registers
  `Packet_MSG_RAID_READY_CHECK_FINISHED` at `0x005756FF`; the
  `0x00572560..0x00572598` callback consumes no body fields. wowdecomp
  `Ui/RaidInfo.cpp` reconstructs both functions and handler. wow_messages
  `world/raid/msg_raid_ready_check_finished.wowm:7` and generated
  `world/wrath/msg_raid_ready_check_finished_client.rs` define only the C→S
  empty message and explicitly note no SMSG. Its generated `read_inner` checks
  `body_size == 0`, `size_without_header` returns zero, and `write_into_vec`
  writes no bytes; no wow_messages S→C codec or fixture was found. AzerothCore
  `Handlers/GroupHandler.cpp::HandleRaidReadyCheckFinishedOpcode` does not read
  the incoming packet, constructs `WorldPacket(MSG_RAID_READY_CHECK_FINISHED)`,
  and broadcasts through `Group::BroadcastPacket` without writes; constructor/
  `ByteBuffer` helpers above confirm AC body length zero. No matching AC
  protocol test exists. Native registration establishes S→C direction, not
  native body validity. The user's bounded exception accepts AzerothCore's
  zero-byte S→C output as the body codec; native validity and EOF remain
  unproven.

Implementation resolves 49 opcode slots into 54 direction-specific codecs
with 118 independent synthetic fixtures and 71 public integration tests,
including zero/all-64 aura-mask and zero-entry partial raid-target boundaries.
The nine no-codec opcode slots are `0x0070`, `0x0075`, `0x0077`, `0x007C`,
`0x0396`, `0x0408`, `0x0411`, `0x0415`, and `0x0506`; two additional
no-codec directions are C→S `0x03AE` and C→S `0x03DF`. S→C `0x03C6` has an
empty codec only under the bounded user-approved AzerothCore exception. The
remaining catalog-only dispositions claim no body where native evidence
establishes only a no-read callback or lacks an endpoint. Source-only candidates
are rejected or kept catalog-only where native direction/layout evidence is
absent.

Known limits remain explicit, not open implementation gates: static disassembly
is not a capture and generally does not prove packet boundaries/EOF policy;
complete local decoders enforce exact-body EOF as crate policy. Bounded native
`GetString` destinations (48-byte group names, 80-byte pet name) are local
receiver behavior, not inferred wire maxima; over-cap cursor effects are not
modeled as protocol validity. No hosted CI, live-client captures, or fuzz
infrastructure is available. Local `make check` passes; no complete
compatibility claim is made beyond reviewed contracts.
