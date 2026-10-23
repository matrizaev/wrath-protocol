# SPEC-071 catalog-reference disassembly triage

Pins: native build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Native evidence below comes from
reviewed cached artifacts under `.upstream/native-12340/`; it is static code-path
evidence, not packet capture or runtime-registration proof beyond the cited
registration tables. This review now accompanies provisional codecs for three
SPEC-044 chat rows and `SMSG_PETGODMODE`; these do not complete canonical owner
specs or establish captures, server production, or native EOF behavior.

## Chat and emote owner backlog

### `SMSG_CHAT_NOT_IN_PARTY` (`0x0299`, S→C)

- Native `OnPlayerEvent` (`0x006E2E90..0x006E418F`) is registered for `0x0299`
  at `0x006E8AA2`. Dispatch arithmetic maps `0x0299 - 0x021B = 0x7E` to byte
  `0x04` at `0x006E43F6`; jump-table slot 4 at `0x006E4370` targets
  `0x006E397B`. That branch reads one u32 through `0x0047B3C0`, compares raw
  values 2, 51, 3, 39, and 40 for UI handling, then returns without another
  message-data read. This establishes one raw u32, not native EOF policy.
- AzerothCore has only the `STATUS_NEVER` server catalog entry at
  `Server/Protocol/Opcodes.cpp:796`; no writer was found in searched game
  sources. Pinned wowm has no declaration.
- AzerothCore catalog comment at `Opcodes.h:695` names a u32 and documents
  several error codes; no writer was found. Pinned wowm has no declaration.
  Native controls the body: one raw u32. Provisional codec
  `SmsgChatNotInParty` and fixtures `S044-0299-SC-CHAT-NOT-IN-PARTY-ZERO/RAW/MAX`
  are delivered; `chat_not_in_party_preserves_native_raw_error_word` covers
  exact bytes, all prefixes, and trailing data. Native EOF trace remains untraced.

### `CMSG_CHAT_FILTERED` (`0x0331`, C→S)

- Native `CGChat__AddChatMessage` (`0x00509DD0..0x0050B00B`) has a guarded
  branch for chat type 7 and a nonzero two-word target at
  `0x0050A6C4..0x0050A6D3`. It initializes a datastore, writes opcode
  `0x0331`, writes the target's low/high words with `0x0047B100`, and submits
  it at `0x0050A718` through the cached send-call-site row. Thus observed body
  is one full u64 GUID on this branch. This does not prove any other send path.
- AzerothCore catalog maps it to `STATUS_NEVER/Handle_NULL`
  (`Opcodes.cpp:948`); no wowm declaration or ACore body reader was found.
- Native send path establishes one full little-endian u64 GUID body on the
  guarded type-7 branch. Provisional codec `CmsgChatFiltered` and zero/raw/max
  fixtures `S044-0331-CS-CHAT-FILTERED-*` are delivered; public test
  `chat_filtered_preserves_full_target_guid` covers exact bytes and boundaries.
  ACore's null handler and wowm absence remain recorded; no chat eligibility
  policy is added.

### `SMSG_EXPECTED_SPAM_RECORDS` (`0x0332`, S→C)

- Registered native receiver `CGChat__ClientExpectedSpamRecordsHandler`
  (`0x00501C70..0x00501DA5`, registration at `0x0050F2E8`) reads an initial
  u32 count, then loops calling the NUL-string reader `0x0047B480` only when
  signed count is positive (`test`/`jle`; loop uses signed `jl`). High-bit u32
  values take the no-string branch. The function uses a local 512-byte buffer
  per string; this is implementation detail, not a native wire maximum. Static
  EOF/trailing-byte trace remains untraced.
- Pinned wowm declares the same u32 count plus counted `CString` list only for
  version 1.12 (`world/chat/smsg_expected_spam_records.wowm:1–8`), explicitly
  noting absence in Wrath/TBC emulators. AzerothCore has a server catalog entry
  (`Opcodes.cpp:949`) but no writer was found.
- Native receiver establishes raw u32 count; signed `jle` skips the string loop
  for zero and high-bit counts. Positive counts read that many CStrings using
  `0x0047B480` with destination capacity `0x200`. Reviewed helper code requires
  a NUL within the supplied capacity and invalidates the cursor when capacity
  is exhausted, establishing a 512-byte maximum wire span per string (511
  content bytes plus NUL), not a guessed application cap. Decoder checks at
  least one remaining byte per positive-count record before reserving. ACore
  has catalog metadata but no writer; pinned wowm's definition is explicitly
  1.12-only. The provisional codec preserves raw count and arbitrary string
  bytes, with high-bit count/no-record behavior. Fixtures
  `S044-0332-SC-EXPECTED-SPAM-RECORDS-*` and tests
  `expected_spam_records_preserve_signed_count_branch_and_strings` and
  `expected_spam_records_check_feasibility_and_native_string_capacity` cover
  exact layouts, signed boundaries, per-string capacity, truncation, and trailing
  bytes. Native EOF trace remains untraced.

### `CMSG_GM_WHISPER` (`0x03B2`, C→S)

- AzerothCore has `STATUS_NEVER/Handle_NULL` catalog metadata
  (`Opcodes.cpp:1077`); pinned wowm has no declaration. Native candidate search
  found name overlaps `Script_BNSendWhisper` (`0x0053A030..0x0053A14F`) and
  `CGLCD__OnWhisper` (`0x0084A530..0x0084A567`), but neither establishes a
  `0x03B2` packet sender; the reviewed `ClientServices::Send` inventory has no
  matching opcode construction.
- Retain audit/catalog row as reviewed catalog-only and nonblocking for build
  12340. Do not infer an empty body or universal nonexistence; reopen on native
  sender/body evidence.

## Pet and stable owner backlog

### `SMSG_PETGODMODE` (`0x001D`, S→C)

- `OnPlayerEvent` registration includes `0x001D` (`0x006E8A28`). Opcode
  comparisons select `0x006E2F00`; this calls helper `0x00401140`, which calls
  one-byte reader `0x0047B340` and stores one octet. The branch tests that
  octet against zero for UI handling and performs no further message reads.
  Native establishes one raw u8, not a boolean restriction or EOF policy.
- AzerothCore has only `STATUS_NEVER` server catalog metadata
  (`Opcodes.cpp:160`); no writer or pinned wowm declaration was found.
- Native layout is one raw octet. Provisional codec is
  `src/world/messages/pet/godmode.rs`; independent zero, nonzero, and maximum
  fixtures `S049-001D-SC-PET-GODMODE-ZERO-READ`,
   `S049-001D-SC-PET-GODMODE-RAW-READ`, and
   `S049-001D-SC-PET-GODMODE-MAX-READ`, plus public test
  `pet_godmode_preserves_native_raw_octet` cover exact bytes, truncation, and
  trailing data. AzerothCore has catalog metadata only and wowm no body
  declaration; no cross-source agreement or native EOF claim.

### `CMSG_PETGODMODE` (`0x001C`), `CMSG_STABLE_REVIVE_PET` (`0x0274`),
### `CMSG_PET_UNLEARN_TALENTS` (`0x047B`)

- AzerothCore maps `0x001C` and `0x047B` to `STATUS_NEVER/Handle_NULL`
  (`Opcodes.cpp:159,1278`). `0x0274` maps to
  `HandleStableRevivePet` (`Opcodes.cpp:759`), whose implementation accepts an
  unused packet argument and logs “Not implemented” (`NPCHandler.cpp:641–644`);
  this is not an empty-body contract. Pinned wowm has no declaration for any of
  these rows.
- Reviewed native candidate search found no sender construction/body path for
  the three opcodes. For `0x001C`, apparent `0x1C` occurrences include stack
  adjustments; `Script_RemoveGlyphFromSocket` sends opcode `0x048A`, not
  `0x001C`. No opcode-specific sender appears in the cached send-call inventory.
- Retain all three rows as reviewed no-native-sender/body, nonblocking
  dispositions for build 12340. ACore's `Handle_NULL` entries for `0x001C` and
  `0x047B`, and the `0x0274` not-implemented handler stub, remain recorded but
  establish no native client body contract. Catalog metadata uses
  `ReviewedCatalogOnly`; do not infer empty bodies or universal nonexistence.
  Reopen on native sender/body evidence.

## Quest reference rows

### `SMSG_QUESTUPDATE_ADD_ITEM` (`0x019A`, S→C)

- Native handler map has no receiver entry for `0x019A`. Reviewed immediate
  references are non-packet contexts: `Script_RespondMailLockSendItem`
  (`0x0056F410`) signals a frame-script event; `CGGossipInfo__OnGossipMessage`
  (`0x0058B1B0`) uses the value in local UI/string processing;
  `StaticDBLoadAll` (`0x006337D0`, hit at `0x0063436F`) registers a static data
  descriptor; `ClientConnection__HandleLogoutResponse` (`0x006B08B0`, hit at
  `0x006B08E2`) passes it as a local display-error code; and
  `LoadItemCacheCallback` (`0x0070AE90`, hit at `0x0070AED0`) passes it to a
  local object lookup. These disambiguations do not establish native packet
  parsing, acceptance, or EOF policy.
- AzerothCore `QuestUpdateAddItem` (`QuestPackets.h:117–121`) writes no body;
  `PlayerQuest.cpp:2517–2524` sends it empty and comments that payload is not
  required by the 3.3.5 client. Pinned wowm
  (`world/quest/smsg_questupdate_add_item.wowm:3–8`) declares two u32s.
- AzerothCore's empty writer is the higher-priority non-native research
  candidate; wowm's two-u32 declaration is a lower-priority conflicting hint.
  Native disassembly establishes no receiver or body layout, so neither source
  establishes a native contract. This row is deferred from SPEC-071 by
  user-approved scope amendment, not declared absent; canonical SPEC-040
  ownership remains. The existing public API remains provisional and is not
  accepted as a verified build-12340 codec. No runtime change was authorized.

### `CMSG_START_QUEST` (`0x0489`, C→S)

- AzerothCore names the catalog row `CMSG_START_QUEST` and marks it
  `STATUS_NEVER/Handle_NULL` (`Opcodes.cpp:1292`). The cached native header
  `binana-profile/include/net/message.h:1168` instead names `0x0489`
  `CMSG_QUERY_QUEST_COMPLETION_NPCS`; Rustshire's audit names `CMSG_START_QUEST`.
  Pinned wowm lookup returned `ENOENT` for
  `world/quest/cmsg_start_quest.wowm`. Native
  `CGGameObject_C_Type_QuestGiver__StartInteraction` (`0x0070FE10`) does not
  establish packet construction or a body.
- Reviewed bounded disposition: retain the audit row as catalog-only and
  nonblocking for build 12340. AzerothCore has `STATUS_NEVER/Handle_NULL`,
  pinned wowm has no declaration, and the reviewed native candidate
  `CGGameObject_C_Type_QuestGiver__StartInteraction`
  (`0x0070FE10..0x0070FF16`) performs quest-interaction state work without a
  `ClientServices::Send` call. The native header alias and function name do not
  establish message construction. This does not claim universal nonexistence or
  an empty body; reopen on new native sender/body evidence.

## Other audit-named catalog-only row

### `SMSG_NPC_WONT_TALK` (`0x0181`, S→C)

- AzerothCore has server catalog metadata only (`Opcodes.cpp:516`); pinned
  wowm has no declaration. Reviewed cached native registrations and numeric
  references did not establish a receiver, sender, or body.
- Retain audit/catalog row as reviewed catalog-only and nonblocking for build
  12340. The complete native handler map has no `0x0181` receiver registration;
  focused opcode evidence search finds no native packet-context reference.
  AzerothCore has catalog metadata only (`STATUS_NEVER/server`) and no writer;
  wowm has no declaration. Final SPEC-041 review adjudicated all six material
  native immediate hits and retains this as reviewed catalog-only/nonblocking;
  see the [final dossier](spec-041-gossip-review.md). This is not an empty-body
  codec or proof of universal nonexistence. Reopen if new native endpoint or
  complete selected-source layout evidence appears.

## Disposition

These findings include provisional codecs under canonical owners SPEC-044 and
SPEC-049 for `0x0299`, `0x0331`, `0x0332`, and `0x001D`; they do not complete the
owner specs, establish packet captures, prove Rustshire runtime bindings, or
change SPEC-071's provisional delivery status. The other four owner-backlog
rows now have reviewed catalog-only/nonblocking dispositions, not body codecs;
canonical-owner promotion remains separate.