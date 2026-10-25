# SPEC-071 client-settings body review checkpoint

Historical checkpoint for rows first delivered provisionally under SPEC-056.
Scope: `CMSG_REPOP_REQUEST` (`0x015A`), `CMSG_DELETEEQUIPMENT_SET`
(`0x013E`), `CMSG_SET_SHEATHED` (`0x01E0`), `CMSG_SET_ACTION_BUTTON`
(`0x0128`), `SMSG_ACTION_BUTTONS` (`0x0129`), `CMSG_SET_ACTIONBAR_TOGGLES`
(`0x02BF`), tutorial requests (`0x00FE`, `0x00FF`, `0x0100`), and
`CMSG_ZONEUPDATE` (`0x01F4`). Canonical SPEC-056 completion and final
four-source dispositions are recorded in [its owner dossier](spec-056-review.md).

## Pinned inputs

- Native build 12340 SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  reviewed cached text artifact:
  [`client-12340.text.disassembly.txt`](../../.upstream/native-12340/client-12340.text.disassembly.txt).
- AzerothCore revision:
  `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- `wow_messages` revision:
  `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Supplemental build-12340 reconstruction: `wowdecomp` revision
  `b1c71b8bd108823bca952f16c6f83a7ad33b9648`; `// OFFSET` source locations
  were checked against the pinned client instructions below.

## `CMSG_REPOP_REQUEST`

- Native `CGPlayer_C__HandleRepopRequest`, `0x006D2950..0x006D29DF`, constructs
  opcode `0x015A` at `0x006D2978`; at `0x006D299B..0x006D29A5`, compares its
  byte argument with zero, normalizes it to `0`/`1`, and passes that byte to
  native buffer helper `0x0047AFE0`. The helper stores one byte at
  `0x0047B021..0x0047B027`. It sends at `0x006D29B1`, performs local cleanup,
  and returns at `0x006D29DF` with no further body writes. This proves
  one emitted octet, normalized from a boolean argument; it does not establish
  the argument's semantic name.
- AzerothCore `WorldSession::HandleRepopRequestOpcode` in
  `src/server/game/Handlers/MiscHandler.cpp:59–64` calls
  `recv_data.read_skip<uint8>()`, independently establishing one consumed
  octet, without interpreting it.
- Pinned `wow_messages` declaration at
  `wow_message_parser/wowm/world/client_set/cmsg_repop_request.wowm:3–5` and
  generated `wow_world_messages/src/world/shared/cmsg_repop_request_vanilla_tbc_wrath.rs`
  require an empty body. That declaration is contradicted by native and
  AzerothCore; do not copy it.
- Contract: one raw `u8`, preserving decoder input. Stock native sender emits
  only 0/1; codec does not invent a semantic interpretation or reject other
  byte values. Independent fixtures `S056-015A-REPOP-ZERO/ONE/RAW`; public
  test `repop_request_equipment_set_delete_and_sheathed_match_independent_bodies`.

## `CMSG_DELETEEQUIPMENT_SET`

- Native `CGEquipmentManager__DeleteEquipmentSet`,
  `0x005AE260..0x005AE37A`, constructs opcode `0x013E` at
  `0x005AE2F4..0x005AE2FC`, passes the set's two 32-bit halves to
  `0x0076DD00`, then sends the resulting message at `0x005AE31E`, performs local event and
  cleanup work, and returns at `0x005AE37A` without further packet-body
  writes.
- The helper path `0x0076DD00 -> 0x0076DC80` iterates eight byte positions,
  tests each GUID octet, builds a mask, emits selected bytes, then emits the
  mask (`0x0076DCA2..0x0076DCE5`); this is packed-GUID encoding, not a full u64.
- AzerothCore `WorldSession::HandleEquipmentSetDelete` in
  `src/server/game/Handlers/CharacterHandler.cpp:1854–1859` reads
  `recvData.readPackGUID(setGuid)`.
- Pinned `wow_messages` declaration and Wrath codec use one `PackedGuid`,
  matching both exercised paths.
- Contract: one packed GUID; decoder accepts noncanonical selected zero bytes
  per shared GUID behavior and rejects truncation/trailing bytes. Independent
  fixtures `S056-013E-DELETE-GUID-ZERO/MIXED`; public test
  `repop_request_equipment_set_delete_and_sheathed_match_independent_bodies`.

## `CMSG_SET_SHEATHED`

- Native `CGUnit_C__SetSheatheState`, `0x00736D30..0x007370CA`, constructs
  opcode `0x01E0` at `0x0073704A`; loads the state word from object offset
  `0xB5C`, passes it through native four-byte buffer helper `0x0047B0A0` at
  `0x00737071..0x00737087`, and sends the message at `0x00737087`.
- `0x0047B0A0` stores four bytes at `0x0047B0DE..0x0047B0E7`. After send, the
  handler performs local state updates and returns at `0x007370BB` or
  `0x007370C8`; neither path writes further body fields.
- AzerothCore `WorldPackets::Combat::SetSheathed::Read` in
  `src/server/game/Server/Packets/CombatPackets.cpp:20–23` reads
  `CurrentSheathState` as `uint32`.
- Pinned `wow_messages` declaration `cmsg_setsheathed.wowm:12–16` specifies
  `(u32)SheathState`; its generated Wrath/TBC/Vanilla codec is four bytes.
- Contract: raw little-endian `u32`, preserving all values rather than
  enforcing generated enum variants. Independent fixtures
  `S056-01E0-SHEATH-ZERO/RAW`; public test
  `repop_request_equipment_set_delete_and_sheathed_match_independent_bodies`.

## `CMSG_SET_ACTION_BUTTON`

- Native `CGActionBar__SlotChanged`, `0x005AA390..0x005AA466`, constructs
  opcode `0x0128` at `0x005AA3D4`; calls `CDataStore::Put(u8)` at
  `0x005AA3FF` with the slot and `CDataStore::Put(u32)` at `0x005AA40F` with
  the raw action-bar word, then sends through `0x006B0B50`. Helper signatures
  are pinned in `.upstream/native-12340/binana-profile/symbol/datastore/func.sym`.
  After send and local notification/cleanup, the handler returns at
  `0x005AA465` with no further body writes. Native also range-checks local slot
  indices against 144; this is client application behavior, not added as a
  codec restriction.
- AzerothCore `WorldSession::HandleSetActionButtonOpcode`,
  `src/server/game/Handlers/MiscHandler.cpp:899–903`, reads `button:u8` then
  `packetData:u32`. `Player.h:235–236` defines action as low 24 bits and type
  as high byte. Pinned wowm `cmsg_set_action_button.wowm:1–8` splits this same
  little-endian word as `action:u16, misc:u8, action_type:u8`. Generated Wrath
  codec `wow_world_messages/src/world/shared/cmsg_set_action_button_vanilla_tbc_wrath.rs`
  enforces five bytes and reads/writes those widths; no wowm `test` fixture is
  attached to the declaration.
- Contract: exact five-byte body, one slot byte and one raw packed u32.
  Independent fixture `S056-0128-ACTION-BUTTON-PACKED` uses bytes
  `2A 34 12 56 78`; public test `action_button_request_matches_native_packed_word_literal`.

## `SMSG_ACTION_BUTTONS`

- Native registration at `0x006E853B` binds opcode `0x0129` to
  `OnActionButtons`, `0x006D8750..0x006D886F`; retained handler excerpt:
  [`0x006D8750_OnActionButtons.asm`](../../.upstream/native-12340/message-handler-excerpts/0x006D8750_OnActionButtons.asm).
  It reads behavior as u8 at `0x006D8761`. Behavior 2 exits without array
  reads; behaviors 0 and 1 enter a 144-iteration loop (`0x006D87B9..0x006D87D1`)
  using `CDataStore::Get(u32)` at `0x006D87C6`. Other values return before
  reading records (`0x006D87B3`). The loop passes raw words to
  `CGActionBar__SetAction` at `0x006D883C`. Behavior 2 reaches handled return
  at `0x006D87AA` without array reads; values 0/1 complete the 144-word path and
  return at `0x006D886E`; other values return at that same epilog before array
  reads. No path reads further body fields after its listed layout.
- AzerothCore `Player::SendActionButtons`,
  `src/server/game/Entities/Player/Player.cpp:5717–5744`, writes behavior u8
  and, for its documented states 0/1, 144 raw `packedData` u32 words; state 2
  writes only the behavior. Its generic `state != 2` branch would append words
  for other values, unlike native's no-read path; no exercised out-of-domain
  sender value was found. Calls include `MiscHandler.cpp:587` (state 1) and
  `Player.cpp:15507,15697` (states 2/1). Do not claim agreement for unknown
  selectors.
- Pinned wowm `smsg_action_buttons.wowm:13–36` describes behaviors 0/1/2 and
  144 four-byte records, but its `ActionButton` field order is
  `action:u16, action_type:u8, misc:u8`. This disagrees with AzerothCore's raw
  packed word, whose type occupies the high byte, and native's raw-u32 read.
  Generated wrapper `wow_world_messages/src/world/wrath/smsg_action_buttons.rs`
  enum-converts behavior, reads/writes 144 records for `Initial`/`Set`, and
  omits data for `Clear`; shared `world/wrath/action_button.rs` implements the
  disputed split. The wowm declaration has no attached `test` fixture. Local
  codec preserves each word as `u32`; recorded as
  [ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT](../../specs/KNOWN-ORACLE-BUGS.md#oracle-056-action-buttons-raw-layout).
- Contract for known behaviors: 0/1 => behavior u8 + 144 little-endian u32
  words (577 bytes); 2 => behavior u8 only (1 byte). Other behavior octets are
  preserved with no array, following native's branch, but native handler
  packet EOF/trailing-byte trace remains untraced. Complete-body
  codec rejects trailing bytes. Independent fixtures
  `S056-0129-ACTION-BUTTONS-CLEAR`, `S056-0129-ACTION-BUTTONS-SET-144`, and
  `S056-0129-ACTION-BUTTONS-UNKNOWN`; public test
  `action_button_update_preserves_raw_words_and_conditional_layout` checks
  behavior 1, array truncation points, raw first/last words, unknown selector,
  and trailers. Final SPEC-056 owner review adds independent behavior-0 fixture
  `S056-0129-ACTION-BUTTONS-INITIAL-144` and test
  `initial_action_buttons_use_independent_behavior_zero_fixture`.

## `CMSG_SET_ACTIONBAR_TOGGLES`

- Native `Script_SetActionBarToggles`, `0x005A8290..0x005A832F`, constructs
  opcode `0x02BF` at `0x005A82CF`, computes four client UI toggle bits, writes
  one byte through `CDataStore::Put(u8)` at `0x005A82F5`, then sends through
  `0x006B0B50`. Native construction only shows this UI path's values; codec
  does not enforce a low-four-bit mask. After send and cleanup, it returns at
  `0x005A832E` without further body writes.
- AzerothCore `WorldSession::HandleSetActionBarToggles`,
  `MiscHandler.cpp:952–966`, reads `u8` and stores raw value. Pinned wowm
  `cmsg_set_actionbar_toggles.wowm:3–6` and generated shared codec
  `wow_world_messages/src/world/shared/cmsg_set_actionbar_toggles_vanilla_tbc_wrath.rs`
  also use exactly one u8; no independent wowm `test` fixture is attached.
- Contract: one raw octet. Fixtures `S056-02BF-ACTIONBAR-TOGGLES-ZERO/RAW`;
  test `actionbar_toggle_and_tutorial_requests_match_independent_bodies`.

## Tutorial requests

- `CMSG_TUTORIAL_FLAG` (`0x00FE`): native `CGTutorial__FlagTutorial`,
  `0x00530450..0x00530503`, writes opcode at `0x0053049C`, writes its raw u32
  argument with `CDataStore::Put(u32)` at `0x005304C7`, and sends at
  `0x005304D3`. AzerothCore `HandleTutorialFlag`,
  `CharacterHandler.cpp:1310–1323`, reads u32; pinned wowm and generated
  `wow_world_messages/src/world/shared/cmsg_tutorial_flag_vanilla_tbc_wrath.rs`
  agree on width. No wowm `test` fixture is attached. The handler's tutorial
  indexing is application policy. Changed flags send and return at
  `0x00530502` with no further body writes; the already-flagged branch exits
  without sending. Exact body: one little-endian u32; fixtures
  `S056-00FE-TUTORIAL-FLAG-ZERO/RAW/MAX`.
- `CMSG_TUTORIAL_CLEAR` (`0x00FF`): native `CGTutorial__ClearTutorials`,
  `0x00530510..0x00530622`, constructs opcode at `0x005305D0`, calls the u32
  helper for opcode metadata at `0x005305EA`, then sends at `0x005305F6` with no
  body-field writes. AzerothCore `HandleTutorialClear`,
  `CharacterHandler.cpp:1326–1328`, ignores body; wowm and generated
  `wow_world_messages/src/world/shared/cmsg_tutorial_clear_vanilla_tbc_wrath.rs`
  declare an empty body. After send and cleanup, it returns at `0x00530621`
  without further body writes. No wowm `test` fixture is attached.
- `CMSG_TUTORIAL_RESET` (`0x0100`): native `CGTutorial__ResetTutorials`,
  `0x00530630..0x005306F3`, constructs opcode at `0x00530696`, calls the u32
  helper at `0x005306B8`, then sends at `0x005306C4` with no body-field writes.
  AzerothCore `HandleTutorialReset`, `CharacterHandler.cpp:1332–1334`, ignores
  body; wowm and generated
  `wow_world_messages/src/world/shared/cmsg_tutorial_reset_vanilla_tbc_wrath.rs`
  declare an empty body. After send and cleanup, it returns at `0x005306F2`
  without further body writes. No wowm `test` fixture is attached.
- Each empty-request declaration has no attached wowm `test` fixture. Local
  complete-body decoders require zero bytes and reject trailing data; native EOF
  policy remains untraced. Fixtures
  `S056-00FF-TUTORIAL-CLEAR-EMPTY` and
  `S056-0100-TUTORIAL-RESET-EMPTY` freeze the independent empty literals.

## `CMSG_ZONEUPDATE`

- Native `AreaListSendZoneUpdate` (`0x0078EE30..0x0078EEA2`) checks its zone
  argument at `0x0078EE39..0x0078EE3B`; zero returns without sending. For
  nonzero values, it pushes opcode `0x01F4` at `0x0078EE3D` and calls native
  `CDataStore::Put(u32)` helper `0x0047B0A0` at `0x0078EE5F`. It then pushes
  the zone argument and calls the same four-byte writer at `0x0078EE68`, sends
  through `ClientServices::Send` (`0x006B0B50`) at `0x0078EE74`, and returns at
  `0x0078EEA2`. The helper's native instructions write one dword and advance
  the datastore cursor by four. Caller `AreaListUpdateReverbForLocation`
  (`0x0078EEB0..0x0078F01C`) passes `zoneId` at `0x0078F00F` and returns
  normally. This establishes a C→S body of one raw little-endian u32; zero
  argument is a sender-side no-send condition, not a decoder validity rule.
- Pinned `wowdecomp` `WoW/Source/WorldClient/AreaList.cpp` tags both functions
  with matching `// OFFSET` values and reconstructs the same conditional,
  opcode, zone-ID write, send, and caller. This source corroborates the native
  trace; original instructions control.
- AzerothCore `WorldSession::HandleZoneUpdateOpcode`,
  `MiscHandler.cpp:521–533`, reads one `uint32` into `newZone`. Its later
  handling is application behavior, not codec validation.
- Pinned wowm `world/client_set/cmsg_zoneupdate.wowm:3–7` declares one
  `Area` field for 3.3.5, but attached test cases are explicitly 1.12 and are
  not build-12340 expected-byte fixtures. Generated Wrath code reads four
  bytes but enum-converts the value; preserve unknown values as raw u32.
- Independent fixtures `S056-01F4-ZONE-ZERO/RAW/MAX` and test
  `zone_update_preserves_raw_u32_and_body_boundaries` cover exact bytes, every
  strict prefix, and trailing-byte rejection. Native client sender/body trace
  is complete. Server-side native receive behavior and EOF/trailing-byte policy
  remain unestablished.

## Limits

Findings establish these body reads/writes from static code, not packet
captures, handler-registration runtime, native EOF policy, or full client
compatibility. SPEC-116 source-binding inventory remains incomplete. All ten
SPEC-071 rows are now integrated into canonical SPEC-056, whose full 19-row
four-source review is in [`spec-056-review.md`](spec-056-review.md).
