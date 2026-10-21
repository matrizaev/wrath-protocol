# SPEC-071 gossip/NPC-text review

**Scope:** required SPEC-041 codecs added provisionally for SPEC-071:
`CMSG_GOSSIP_SELECT_OPTION` (`0x017C`), `SMSG_GOSSIP_MESSAGE` (`0x017D`),
`SMSG_NPC_TEXT_UPDATE` (`0x0180`), `SMSG_GOSSIP_POI` (`0x0224`), and
`SMSG_PLAYERBINDERROR` (`0x01B6`). This is message-level evidence only; it does
not resolve the complete SPEC-116 source-binding inventory. The retained
`SMSG_NPC_WONT_TALK` audit row now has a reviewed catalog-only disposition.

## Pinned sources and native artifact

- AzerothCore WotLK: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Native client: build 12340, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Reused cache: `.upstream/native-12340/client-12340.text.disassembly.txt`,
  `.upstream/native-12340/message-handler-excerpts/`, and
  `.upstream/native-12340/extract-message-evidence.py`. Cache identity is in
  `.upstream/native-12340/manifest.json`. Static disassembly proves code paths,
  not captures, packet boundaries, or native EOF policy.

## `CMSG_GOSSIP_SELECT_OPTION`, `0x017C`, C→S

- Native sender `CGGossipInfo__SelectGossipOption`,
  `0x0058AF10..0x0058B067`: opcode selector `0x017C` at `0x0058AFE3`; writes
  full source GUID using `CDataStore::Put(u64)` at `0x0058AFFB`, then two u32
  values at `0x0058B000` and `0x0058B00F`; the second is selected option ID
  from the gossip-option structure. Under the client model/order, first u32 is
  menu ID and second is option/list ID. If option's coded flag is set, calls
  string writer `0x0047B300` at `0x0058B030`; otherwise no tail. Sender path
  establishes optionality from the selected option's coded flag, not an
  independent presence bit.
- AzerothCore registration: `Opcodes.cpp:511`; receiver
  `WorldSession::HandleGossipSelectOptionOpcode`, `Handlers/MiscHandler.cpp:89`
  reads GUID, menu ID, list ID, then conditionally reads `code` for a coded
  option. The server-side option check is gameplay policy, not wire validity.
- wow_messages `cmsg_gossip_select_option.wowm` declares full GUID, menu ID,
  list ID, and optional CString. Its generated 3.3.5 body codec agrees on these
  fields, but its serializer asserts on a trailing-NUL string; this implementation
  instead uses validated `WireCString`.
- Contract: 16-byte fixed prefix; optional CString consumes all remaining body
  bytes. Empty body tail means absent; a present empty CString is distinct and
  represented as `Some(empty)`.

## `SMSG_GOSSIP_MESSAGE`, `0x017D`, S→C

- Native registration at `0x0058B6EC` selects
  `CGGossipInfo__OnGossipMessage`, `0x0058B1B0..0x0058B395`. The handler reads
  source GUID, menu ID, title text ID, and u32 option count; per option it reads
  u32 ID, u8 icon, u8 coded, u32 money, two CStrings. It then reads u32 quest
  count and per quest four u32 fields, u8 repeatable, CString title. Calls at
  `0x0058B1C3`, `0x0058B1E2`, `0x0058B1ED`, `0x0058B1F8`, option loop
  `0x0058B224..0x0058B300`, quest count at `0x0058B306`, and quest loop
  `0x0058B320..0x0058B37B` establish order and widths using cached Binana
  `CDataStore` helper mapping. Native clamps option processing to 32 at
  `0x0058B200..0x0058B20A`; this codec does not turn client storage/UI
  behavior into a native message count cap. Every declared record must fit the
  complete input before vector allocation/iteration.
- AzerothCore `PlayerMenu::SendGossipMenu`,
  `Entities/Creature/GossipDef.cpp:197`, writes GUID, menu ID, title ID,
  u32 option count, option fields, u32 quest count, and quest fields in the same
  order. `CMSG` receiver is covered above. Count comments are application
  expectations, not a protocol cap.
- wow_messages `smsg_gossip_message.wowm` declares the same Wrath order and
  records. Its count range annotations concern reference expectations; codec
  does not narrow u32 counts to those ranges.
- Contract minimums: option record 12 bytes (fixed 10 plus two empty CString
  terminators), quest record 18 bytes (fixed 17 plus title terminator), and
  four-byte quest-count suffix after options. Fixture IDs:
  `S041-017D-SC-SMSG_GOSSIP_MESSAGE-MIXED-OPTIONS-QUESTS` and
  `S041-017D-SC-SMSG_GOSSIP_MESSAGE-EMPTY`.

## `SMSG_NPC_TEXT_UPDATE`, `0x0180`, S→C

- AzerothCore `WorldSession::HandleNpcTextQueryOpcode`,
  `Handlers/QueryHandler.cpp:286..357`, writes text ID, exactly eight records,
  each with f32 probability, two CStrings, `GossipTextOption::Language` declared
  `uint32` in `Handlers/NPCHandler.h:32..39`, then three `(u32 delay,u32 emote)`
  pairs. Missing-text fallback follows same body shape.
- Native `ReceiveNPCText` (`0x00635210..0x0063522A`) passes its input buffer to
  `DBCache__NPCText__AddItems` (`0x0067D270..0x0067D464`) with single-record mode
  enabled. `AddItems` reads the text ID as u32 at `0x0067D2A6..0x0067D2B1`, then
  calls `NPCText__Unpack` (`0x0098E2C0..0x0098E3E9`) on the remaining input at
  `0x0067D390..0x0067D39E`. `NPCText__Unpack` loops eight records. Each reads
  probability through four-byte float helper `0x0047B440`, two NUL strings
  through `0x0047B480`, then a four-byte word through `0x0047B3C0` at
  `0x0098E39D..0x0098E3A8`, followed by three pairs of four-byte words at
  `0x0098E3AB..0x0098E3D3`. Matching `NPCText__Pack` order at
  `0x0098E226..0x0098E29B` emits the corresponding u32 between the two strings
  and three emote pairs. AzerothCore's field order identifies that word as
  `Language`; together these paths establish `Language:u32` in this incoming
  packet. The native read helper `0x0047B3C0` checks four remaining bytes,
  loads a u32, and advances by four (`0x0047B3C0..0x0047B3EE`). It does not
  establish packet EOF/trailing-byte policy.
- wow_messages `smsg_npc_text_update.wowm` declares eight records with
  `Language`; generated Wrath `NpcTextUpdate::read` in
  `world/wrath/npc_text_update.rs` reads Language as u8. This is contradicted
  by native `NPCText__Unpack` and AzerothCore's exercised u32 writer. Contract
  uses raw u32 and preserves all values.
- Body minimum is 276 bytes: u32 text ID plus eight records of 32 numeric bytes
  and two minimum one-byte CStrings. `F32Bits` preserves all probability bits;
  language values are raw u32; strings are raw bytes. Fixture ID:
  `S041-0180-SC-SMSG_NPC_TEXT_UPDATE-EIGHT-RECORDS`.

## `SMSG_GOSSIP_POI`, `0x0224`, S→C

- Native registration at `0x0058B70E` selects
  `CGGossipInfo__OnGossipPOI`, `0x0058A870..0x0058A8F2`. Calls read u32 flags
  (`0x0058A880`), f32 x/y (`0x0058A88B`, `0x0058A896`), u32 icon/data
  (`0x0058A8A1`, `0x0058A8AC`), then a fixed-capacity name string
  (`0x0058A8B7`). This establishes field order and widths; native's local
  string buffer is not adopted as a protocol output cap.
- AzerothCore `PlayerMenu::SendPointOfInterest`,
  `Entities/Creature/GossipDef.cpp:261`, writes flags, float x/y, icon,
  importance/data, and name CString in the same order. wow_messages
  `smsg_gossip_poi.wowm` declares the same body.
- Contract minimum is 21 bytes: 20 fixed bytes plus empty CString terminator.
  Flags and coordinates retain raw bits. Fixture ID:
  `S041-0224-SC-SMSG_GOSSIP_POI-ASYMMETRIC-COORDINATES`.

## `SMSG_NPC_WONT_TALK`, `0x0181` — reviewed catalog-only

- Audit requires this row despite its original conditional source-binding note.
  AzerothCore `Opcodes.h:415` and `Opcodes.cpp:516` provide catalog name and
  `STATUS_NEVER/server`, but no writer occurs in searched AzerothCore game
  sources. Pinned wow_messages has no declaration, codec, or test.
- Native build-12340 handler map and registrations contain no inbound handler
  for `0x0181`; `OnPlayerEvent` registrations include `0x01B6` but not `0x0181`.
  Cached native references were reviewed rather than treated as packet evidence:
  `0x0046E980` is inside `_book_unquantize`; `0x005AD323`, `0x005AD3EB`, and
  `0x005AD452` pass `0x0181` to `FrameScript_SignalEvent` as UI event values;
  `0x006341C6` registers catalog metadata in `StaticDBLoadAll`; and
  `0x00711632` writes `0x0181` to a local output slot in
  `CGGameObject_C_TypeBase__CanUseNow`. These are reference observations, not a complete endpoint trace. Native
direction/body status remains untraced; local output-value use also remains
untraced.
- Bounded disposition: retain the audit/catalog row, but treat it as
  nonblocking catalog-only for build 12340 pending complete trace. Native
  endpoint trace remains untraced; ACore has catalog metadata only with
  `STATUS_NEVER`, and wowm has no declaration. No nonexistence or empty-body
  conclusion is made, and no body codec is added.

## `SMSG_PLAYERBINDERROR`, `0x01B6`, S→C

- Native registration at `0x006E8890` maps `0x01B6` to `OnPlayerEvent`
  (`0x006E2E90..0x006E418F`). Dispatch subtracts base `0x0112`, giving index
  `0xA4`; selector byte `0x0E` at `0x006E4298` selects jump-table target
  `0x006E3492`. That branch calls local-event helper `0x005216F0` with event
  `0x014A` and returns handled at `0x006E34AA`. No datastore read occurs on
  this path. Native receiver consumes no body fields; EOF/trailing-byte policy
  is not established.
- AzerothCore `Opcodes.h:468` and `Opcodes.cpp:569` establish catalog name and
  server direction only. Full searched game-source tree contains no writer.
  Pinned wow_messages has no declaration, codec, or test for this row. No
  cross-source body confirmation exists; native trace only establishes that
  this receiver path consumes no fields.
- Native receiver path is traced through return and consumes no message-data
  fields. AzerothCore has no writer in reviewed sources and wowm has no
  declaration. Existing empty-body codec and fixture remain provisional: the
  receiver trace does not establish native packet EOF or reject trailing bytes.

## Disposition

Five required codecs delivered provisionally under canonical owner SPEC-041.
All fixtures are independent synthetic literals, not client captures. Native
body-path review establishes NPC-text `Language:u32`, correcting wow_messages'
u8 field, and that the `SMSG_PLAYERBINDERROR` receiver consumes no body fields.
Static disassembly does not prove captures, body EOF, or trailing-byte policy. `SMSG_NPC_WONT_TALK` remains retained as a
reviewed catalog-only, nonblocking audit row.
