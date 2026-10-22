# SPEC-071 emote source review

Pins: native build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## SPEC-044 chat owner-backlog rows delivered under SPEC-071

### `SMSG_CHAT_NOT_IN_PARTY` (`0x0299`, S→C)

- Native registration at `0x006E8AA2` selects shared `OnPlayerEvent`
  (`0x006E2E90..0x006E418F`). Dispatch computes index `0x0299 - 0x021B =
  0x7E`; table byte `0x04` at `0x006E43F6` selects jump slot 4 at
  `0x006E4370`, target `0x006E397B`. That branch reads one u32 through
  `0x0047B3C0`, compares raw values 2, 51, 3, 39, and 40 for local UI handling,
  then returns without another message-data read. This proves one raw u32 body,
  not EOF policy.
- Pinned AzerothCore `Opcodes.h:695` comments a u32 and lists error codes;
  `Opcodes.cpp:796` is catalog-only and no writer was found. Pinned wowm has no
  declaration. Native sets selected layout; source agreement is not claimed.
- Contract: preserve one little-endian raw u32. Fixtures
  `S044-0299-SC-CHAT-NOT-IN-PARTY-ZERO/RAW/MAX`; test
  `chat_not_in_party_preserves_native_raw_error_word` covers exact bytes, every
  strict prefix, and trailing data. Complete-body trailing rejection is codec
  policy; no capture or native EOF claim.

### `CMSG_CHAT_FILTERED` (`0x0331`, C→S)

- Native `CGChat__AddChatMessage` (`0x00509DD0..0x0050B00B`) takes the guarded
  chat-type-7 branch at `0x0050A6C4`; after checking its two-word target is
  nonzero, it initializes a datastore, writes opcode `0x0331` at
  `0x0050A6E4`, writes both target u32 halves through `0x0047B100` at
  `0x0050A6F4..0x0050A702`, and sends at `0x0050A718`. The helper writes eight
  contiguous bytes. This establishes one full little-endian u64 GUID body on
  this sender branch, not all client paths or EOF policy.
- AzerothCore `Opcodes.cpp:948` is `STATUS_NEVER/Handle_NULL`; no body reader
  exists. Pinned wowm has no declaration. Native sender evidence controls.
- Contract: preserve the full GUID; no target-presence/gameplay restrictions
  are imposed on the body value. Fixtures
  `S044-0331-CS-CHAT-FILTERED-ZERO/RAW/MAX`; test
  `chat_filtered_preserves_full_target_guid` covers exact bytes, every strict
  prefix, and trailing data. No capture or Rustshire invocation claim.

### `SMSG_EXPECTED_SPAM_RECORDS` (`0x0332`, S→C)

- Native handler `CGChat__ClientExpectedSpamRecordsHandler`
  (`0x00501C70..0x00501DA5`, registration `0x0050F2E8`) reads raw u32 count
  through `0x0047B3C0`. Signed `jle` skips the list for zero and high-bit
  counts; positive counts loop once per string through `0x0047B480` with
  destination capacity `0x200`.
- Helper `0x0047B480..0x0047B55D` was inspected directly: it copies through
  the first NUL only when the terminator occurs within supplied capacity and
  invalidates the cursor if capacity is exhausted. The native contract therefore
  bounds each record to 512 wire bytes including NUL (511 content bytes), while
  imposing no independent count cap. Codec checks count feasibility using at
  least one byte per record before reserving storage, then uses the shared
  bounded C-string reader. Local complete-body trailing rejection is not native
  EOF evidence.
- AzerothCore `Opcodes.cpp:949` has catalog metadata and no writer was found.
  Pinned wowm `world/chat/smsg_expected_spam_records.wowm:1–8` is explicitly
  `#tag_all versions "1.12"` and says not implemented in Wrath/TBC emulators;
  it is not adopted as Wrath evidence. Native layout is selected without
  two-source agreement.
- Contract: preserve raw count; interpret its signed i32 branch only for record
  cardinality, with nonpositive counts selecting no strings. Preserve arbitrary
  string bytes, requiring NUL within 512-byte wire span. Fixtures
  `S044-0332-SC-EXPECTED-SPAM-RECORDS-*`; tests
  `expected_spam_records_preserve_signed_count_branch_and_strings` and
  `expected_spam_records_check_feasibility_and_native_string_capacity` cover
  exact layouts, signed/count feasibility boundaries, native string boundary,
  strict prefixes, trailing bytes, and arbitrary input. No capture or EOF claim.

## `CMSG_EMOTE` (`0x0102`, C→S)

- Native sender trace: `CGAuctionHouse__OnAuctionCommandResult`
  (`0x0059FFB0..0x005A0440`) initializes opcode `0x0102` at `0x005A019D`,
  writes raw u32 value `3` through `Put(u32)` helper `0x0047B0A0` at
  `0x005A01C4..0x005A01C9`, and calls `ClientServices::Send` at `0x005A01D5`.
  It destroys the datastore and returns at `0x005A01F0`. Native body evidence:
  one u32, four bytes. The distinct
  `CGPlayer_C__SendTextEmote` path (`0x006DD9E0`) sends opcode `0x0104`, not
  `0x0102`. Static code proves this sender path, not captures or EOF policy.
- AzerothCore `Server/Packets/ChatPackets.h:39–48` defines `EmoteClient` with
  one `uint32 EmoteID`; `ChatPackets.cpp:28–32` reads only that word. The
  session handler `Handlers/ChatHandler.cpp:664–680` applies gameplay
  restrictions after packet decoding; those restrictions are not wire rules.
- Pinned wowm `wow_message_parser/wowm/world/chat/cmsg_emote.wowm:1–5`
  declares one `Emote` value. The generated Wrath codec
  `wow_world_messages/src/world/wrath/cmsg_emote.rs` requires a four-byte body,
  reads one little-endian u32, then converts it to its enum. AzerothCore's
  wire reader plus wowm agree on width/order; native sender confirms that
  width/order, while generated enum narrowing is not copied.
- Contract: preserve exactly one raw little-endian u32 emote ID; no emote
  catalog, alive-state, spectator, or application eligibility validation.
  Native client sender confirms outbound shape; server-side EOF policy and
  accepted-value domain remain untraced. Canonical SPEC-044 adopts this row
  after owner-level native/source review; no full compatibility claim is made.
- Fixtures `S044-0102-CS-EMOTE-ZERO/RAW/MAX`; test
  `emote_request_preserves_raw_u32_and_exact_body` checks exact bytes, all
  strict prefixes, trailing bytes, and arbitrary input.

## `SMSG_MESSAGECHAT` (`0x0096`, S→C) — native body path traced

- Native `CGChat__OnMessageChat` (`0x0050EBA0..0x0050EBB3`, cached excerpt
  `message-handler-excerpts/0x0050EBA0_CGChat__OnMessageChat.asm`) delegates to
  `CGChat__ChatMessageReceived` (`0x0050BE70..0x0050C3BE`). The latter is in
  cached full disassembly `client-12340.text.disassembly.txt:414755–415247`;
  function index row is `function-symbol-index.tsv:2849`. Reader calls
  establish common prefix `u8 chat_type; u32 language; u64 sender_guid;
  u32 flags` at `0x0050BEDF..0x0050BF00`; helpers `0x0047B340`,
  `0x0047B3C0`, and `0x0047B400` consume 1, 4, and 8 bytes.
- Native branches: monster types `0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x29, 0x2A,
  0x2F` read counted sender name, full target GUID, then a conditional counted
  target name; `0x08` reads counted sender name then full GUID; `0x11` reads
  channel CString then full GUID; `0x24..=0x26` read target GUID and
  conditional counted name; `0x30..=0x31` read one GUID. All branches then
  read counted message bytes and one tag byte before calling `0x00509DD0`.
  Other raw types take generic full-GUID branch. The type `0x11` channel route
  passes capacity 128 to native `GetString`, so its CString permits at most 127
  content bytes plus NUL. The codec enforces this bound for both message-chat
  opcodes.
- Native target-name conditions are instruction-observed, not inferred from
  names/catalogs. For target `g`, let `lo = g & 0xFFFF_FFFF` and `hi = g >> 32`.
  Battleground types read a counted name iff `g != 0` and either
  `hi & 0xF000_0000 != 0` or `((hi & 0xF07F_FFFF) | lo) == 0`. Monster types
  additionally suppress the name when `hi & 0xF0F0_0000 == 0xF040_0000`.
  Native calls a u32 reader then the counted-byte reader for these names.
- AzerothCore `ChatHandler::BuildChatPacket` (`Chat.cpp:273–350`) writes
  counted conditional target names. Its monster predicate omits player and pet
  GUIDs; battleground predicate omits player GUIDs. These common cases agree
  with native masks; native also suppresses monster names for high-GUID mask
  `0xF0400000`, a case AzerothCore's generic non-player/non-pet predicate
  includes. Pinned wowm `world/chat/smsg_messagechat.wowm:116–164` uses
  `NamedGuid`; manual `NamedGuid::read`
  (`manual/shared/tbc_wrath_named_guid.rs:39–51`) reads a NUL-terminated name
  for any nonzero GUID and has no u32 name length. Native instructions control
  target-name selection and encoding; do not copy either reference abstraction
  where it differs.
- Both AzerothCore and wowm append `u32 achievement_id` after tag for types
  `0x30..=0x31`. Full native disassembly trace confirms this suffix: those types
  branch at `0x0050BFE8..0x0050BFF2`, read the counted message and tag, then read
  one u32 at `0x0050C207` before joining common handling at `0x0050C1A7`.
  Other branches do not take this read. The parser reaches handled returns at
  `0x0050C36C` or `0x0050C3BD`; no later datastore reads occur. Native body
  layout, including suffix condition, is traced. `OnGMMessageChat`
  (`0x0050EBC0..0x0050EBD3`, registered at `0x0050F318`) calls this parser with
  `isGM=true`. In native `ChatMessageReceived` (`0x0050BE70..0x0050C3BE`),
  foreign whisper branches at `0x0050BF48..0x0050BF4A`, battleground types
  `0x24..=0x26` branch at `0x0050BFD0..0x0050BFE2`, and achievement types
  `0x30..=0x31` branch at `0x0050BFE8..0x0050BFF2`, all before the default-route
  GM test at `0x0050BFF8..0x0050C020`. Only that default branch checks the
  `isGM` argument and, when true, reads a u32 count plus that counted span at
  `0x0050C000..0x0050C017`; specialized routes do not consume an additional GM
  sender-name span. Achievement cases still read their u32 ID after tag at
  `0x0050C207`. AzerothCore `ChatHandler::BuildChatPacket`
  (`Chat.cpp:273–350`) follows the same route-first structure and appends the
  achievement ID after tag; pinned Wrath wowm `smsg_gm_messagechat.wowm:40–75`
  likewise defines these specialized cases separately from default `sender_name`.
  EOF/trailing-byte behavior remains untraced; no capture claim.
- The six independent GM route fixtures are `S044-03B3-SC-GM-FOREIGN-WHISPER`,
  `S044-03B3-SC-GM-BATTLEGROUND-24-NAMED`,
  `S044-03B3-SC-GM-BATTLEGROUND-25-UNNAMED`,
  `S044-03B3-SC-GM-BATTLEGROUND-26-NAMED`,
  `S044-03B3-SC-GM-ACHIEVEMENT-30`, and
  `S044-03B3-SC-GM-ACHIEVEMENT-31`. Public regressions
  `gm_message_chat_foreign_whisper_and_battleground_routes_omit_gm_name` and
  `gm_message_chat_achievement_routes_omit_gm_name_and_keep_tail` check decoded
  fields, independently constructed encodings, lengths, every strict prefix, and
  trailing-byte rejection across all six.
- Implementation/tests: `src/world/messages/chat/server_message.rs`; synthetic
  fixtures `S044-0096-SC-MESSAGECHAT-*`; tests
  `server_message_chat_matches_*`,
  `server_message_chat_preserves_conditional_target_name_predicates`,
  `server_message_chat_achievement_suffix_matches_sources`, and
  `server_message_chat_checks_counted_text_before_allocation`. The independent
  fixtures remain synthetic expected bytes, not captures.

## `CMSG_MESSAGECHAT` (`0x0095`, C→S)

- Native direct sender `Script_SendChatMessage`
  (`0x0050D170..0x0050D8A0`) builds opcode at `0x0050D824`, writes raw type
  and language u32s at `0x0050D831` and `0x0050D83A`, writes target CString only
  for types 7/17 (`0x0050D846..0x0050D857`), then message CString and sends at
  `0x0050D870`. But exhaustive opcode-reference correlation also finds
  `CGChat::ProcessThrottledChat` (`0x005098B0..0x00509A47`): it builds opcode
  at `0x0050999C`, writes type/language, then unconditionally writes target and
  message CStrings at `0x005099DB..0x005099F2` and sends at `0x005099FA`.
  `Script_SendChatMessage` routes types 7, 17, and 47 through the throttled
  path (`0x0050D74A..0x0050D767`); thus type 47/Battle.net has both native
  message-only direct form and target-plus-message queued form. Type 7/17 have
  target on both paths. `Script_SendAddonMessage` also uses `0x0095`, with
  target only for type 7; ClearAFK/SetAFK use type 23 and message-only bodies.
  NUL writes use `strlen + 1`. This corrects the earlier incomplete direct-path
  comparison; native EOF policy remains untraced.
- Pinned wowdecomp independently shows the same direct/queued distinction in
  `Ui/ChatFrame_Scripts.cpp:42–~260`, `Ui/ChatFrame.cpp:868–~915`, and
  `Object/ObjectClient/Player_C.cpp:2761–2777,14311–14332`. AzerothCore
  `Handlers/ChatHandler.cpp:64–70,254–282` and pinned wowm
  `world/chat/cmsg_messagechat.wowm:30–46` corroborate raw type/language,
  type-7/17 target, and message order but do not model the native queued type-47
  target. Native direct and throttled instructions control; generated Rust
  u8-enum narrowing and 9..520 body-size range are not adopted.
- Contract: preserve raw u32 type/language and arbitrary non-NUL string bytes;
  target is mandatory for 7/17, optional for 47, and absent for other types.
  Type-47 decoder chooses target-plus-message when a second CString follows the
  first; one CString is message-only. A queued-form prefix ending immediately
  after target is byte-identical to a valid direct one-string message, so it is
  inherently ambiguous and decodes message-only. Independent fixtures include
  `S044-0095-CS-MESSAGECHAT-BATTLENET-DIRECT` and
  `S044-0095-CS-MESSAGECHAT-BATTLENET-THROTTLED`; named regression
  `client_message_chat_battlenet_accepts_direct_and_throttled_layouts` covers
  exact bytes and this ambiguity. Other literals cover say/whisper/channel,
  empty whisper, unknown type, strict suffixes, truncation, and arbitrary input.
  Rustshire invocation trace remains untraced.

## `CMSG_TEXT_EMOTE` (`0x0104`, C→S)

- Native `CGPlayer_C__SendTextEmote` (`0x006DD9E0..0x006DDBAF`; cached send
  call-site row 396) builds opcode `0x0104` at `0x006DDB03`. It writes the
  first u32 at `0x006DDB30`, a second computed u32 at `0x006DDB72`, then calls
  datastore helper `0x0047B100` at `0x006DDB86`; that helper writes its two
  u32 arguments contiguously and advances by eight bytes. Send occurs at
  `0x006DDB96`. This establishes fixed body order `u32, u32, full 8-byte GUID`
  (16 bytes) on the reviewed sender path. Native use of the second word is
  application detail; codec preserves it raw.
- AzerothCore `Handlers/ChatHandler.cpp:714–749` reads text-emote u32, then
  emote-number u32 and `ObjectGuid` on the normal path. Its special
  ready-emote redirect branch is AzerothCore behavior and is not copied as a
  wire conditional. Pinned wowm
  `wow_message_parser/wowm/world/chat/cmsg_text_emote.wowm:3–10` and generated
  Wrath codec agree on two u32 words plus a full GUID; generated enum narrowing
  for `TextEmote` is not copied.
- Contract: preserve raw `text_emote` and `emote` u32 words and full GUID in an
  exact 16-byte body. Fixtures `S044-0104-CS-TEXT-EMOTE-ZERO/RAW/MAX`; test
  `text_emote_request_preserves_two_raw_words_and_full_guid` checks exact
  values, all strict prefixes, trailing bytes, and arbitrary input. The
  `CMSG_EMOTE` native sender gap above does not apply to this separately
  established request. Native EOF trace remains untraced.

## `SMSG_EMOTE` (`0x0103`, S→C)

- Native registered receiver `OnPlayEmote` (`0x006CFE70..0x006CFEE3`, cached
  excerpt `message-handler-excerpts/0x006CFE70_OnPlayEmote.asm`) reads one u32
  at `0x006CFE80`, then one full u64 GUID at `0x006CFE8B`; registration is at
  `0x006E886B`. Gameplay checks after these reads are not codec validity rules.
- AzerothCore `Server/Packets/ChatPackets.cpp:20–25` writes `EmoteID` followed
  by `Guid`; packet fields are declared in `ChatPackets.h:31–35`. Pinned wowm
  `world/chat/smsg_emote.wowm:1–6` and generated Wrath codec agree on u32 then
  full GUID, exact 12-byte body. Generated enum narrowing is not copied.
- Contract: preserve raw u32 emote ID followed by full little-endian u64 GUID;
  no emote-catalog validation. Fixtures
  `S044-0103-SC-SERVER-EMOTE-ZERO/RAW/MAX`; test
  `server_emote_preserves_raw_u32_and_full_guid` covers exact fields, strict
  prefixes, trailing bytes, and arbitrary input. Native EOF and Rustshire invocation traces remain untraced.

## `SMSG_TEXT_EMOTE` (`0x0105`, S→C)

- Native registered `CGChat__OnTextEmote`
  (`0x00504070..0x0050412E`, cached excerpt
  `message-handler-excerpts/0x00504070_CGChat__OnTextEmote.asm`) reads one full
  GUID via `0x0047B400`, three u32 values via `0x0047B3C0`, then exactly the
  third value's byte count through `0x0047B6B0` at `0x005040B0`. Reviewed helper
  `0x0047B6B0` advances by the supplied count and returns a pointer to its first
  byte; handler passes that pointer to name-cache/display code. It does not
  inspect whether the final counted byte is NUL and shows no message-EOF check.
- AzerothCore `Handlers/ChatHandler.cpp:688–710` writes GUID, text-emote u32,
  emote u32, then `namlen = name.size()` as u32. For names longer than one byte,
  `ByteBuffer::operator<<(std::string_view)` at
  `server/shared/Packets/ByteBuffer.h:212–218` writes name bytes plus NUL, so
  ordinary names use a content-byte count followed by NUL. Its zero/one-byte
  special case writes one NUL byte; that application branch is not a native
  wire restriction.
- Pinned wowm `world/chat/smsg_text_emote.wowm:1–8` declares `SizedCString`;
  generated Wrath codec writes count = UTF-8 byte length + 1 and includes the
  final NUL in that count, and imposes a 21..8020 body-size range. The generated
  cap and UTF-8 conversion are not copied.
- Contract: accept both source-evidenced count conventions. Native consumes
  exactly the count and passes the same pointer onward without checking the
  count/NUL boundary, so count-excludes-NUL (AzerothCore ordinary output) and
  count-includes-NUL (wowm output) both present the same NUL-terminated name.
  `SmsgTextEmote` preserves which convention was decoded and lets encoders
  select either explicitly; strings remain raw bytes with no global cap. The
  complete-body API consumes/validates the NUL and rejects trailing bytes, but
  this strict boundary is our codec contract, not a claim about native EOF
  policy.
- Independent synthetic fixtures `S044-0105-SC-TEXT-EMOTE-CONTENT-COUNT`,
  `...-INCLUSIVE-COUNT`, and both empty-name forms. Test
  `server_text_emote_accepts_both_native_name_count_forms` covers exact bytes,
  both modes, all truncation points, and trailing bytes; named regressions cover
  invalid external NUL and `u32::MAX` declared length. No capture claim.
