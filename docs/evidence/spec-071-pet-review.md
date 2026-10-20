# SPEC-071 provisional pet-message review

Native addresses below use cached `.upstream/native-12340/client-12340.text.disassembly.txt`; reviewed receiver excerpts are in `.upstream/native-12340/message-handler-excerpts/`. The cache README/manifest identifies pinned-image checksums; these artifacts are static evidence, not captures.

## `SMSG_PETGODMODE` (`0x001D`, S→C)

- Native registration at `0x006E8A28` selects shared receiver `OnPlayerEvent`
  (`0x006E2E90..0x006E418F`). Its opcode-comparison path sends `0x001D` to
  `0x006E2F00`; this calls helper `0x00401140`, which calls `CDataStore` u8
  reader `0x0047B340` and stores one byte. The branch compares that byte with
  zero for UI handling and performs no further message reads. This establishes
  one raw u8 body; it does not establish an exact EOF policy or semantic boolean.
- Pinned AzerothCore `Opcodes.h:59` / `Opcodes.cpp:160` provide catalog metadata
  only; no writer was found. Pinned wowm has no declaration or test. No
  cross-source layout agreement is claimed.
- Contract: exactly one raw octet; preserve all values, including nonzero
  values beyond 1. The public complete-body codec rejects trailing bytes as
  local policy. Independent fixtures `S049-001D-PET-GODMODE-ZERO/RAW/MAX` and
  test `pet_godmode_preserves_native_raw_octet` cover exact bytes, truncation,
  and trailing data. No capture claim.

## `CMSG_REQUEST_PET_INFO` (`0x0279`, C→S)

- Native `CGPetInfo__EnterWorld`, `0x005D6E60..0x005D6F0A`, pushes opcode
  `0x0279` at `0x005D6EA8`, constructs the message buffer, appends the opcode
  through `CDataStore::Put(u32)` at `0x005D6ECA`, then sends at `0x005D6ED6`.
  No other body-field writes occur before send. This proves native sender body
  construction, not packet capture or native EOF policy.
- AzerothCore `WorldPackets::Pet::RequestPetInfo::Read` in
  `Server/Packets/PetPackets.h:94` is empty; handler
  `MiscHandler.cpp:1560–1573` consumes no fields. wowm
  `world/pet/cmsg_request_pet_info.wowm:1–5` declares an empty message for all
  versions; no attached wowm `test` fixture. Generated shared codec
  `wow_world_messages/src/world/shared/cmsg_request_pet_info_vanilla_tbc_wrath.rs`
  requires size zero and writes no body fields.
- Contract: empty body. Fixture `S049-0279-REQUEST-PET-INFO-EMPTY`; integration
  test `request_pet_info_matches_native_empty_body_literal` checks exact body,
  encoded length and trailing-byte rejection.

## `CMSG_PET_SPELL_AUTOCAST` (`0x02F3`, C→S)

- Native `CGPetInfo__SetSpellAutocast`, `0x005D5E10..0x005D6014`, sender block
  `0x005D5F6E..0x005D5FDC` writes opcode, full u64 pet GUID through
  `0x0047B100`, raw u32 spell ID through `0x0047B0A0`, then one boolean octet
  through `0x0047AFE0`, and sends. Native construction normalizes boolean to
  0/1; no EOF policy claim.
- AzerothCore `PetSpellAutocast::Read`, `Server/Packets/PetPackets.cpp:35–40`,
  reads ObjectGuid, u32 spell ID, and bool; packet fields are in
  `PetPackets.h:59–68`.
- Pinned wowm `world/pet/cmsg_pet_spell_autocast.wowm:1–8` declares Guid, Spell,
  and `Bool`; generated shared codec requires 13 bytes and accepts only 0/1
  through `read_bool_u8`, but panics on other octets. Our codec maps malformed
  bool to typed `PetError::InvalidBoolean` and propagates no panic.
- Contract: full u64 GUID, raw u32 spell ID, Bool u8 constrained to 0/1; exactly
  13 bytes. Fixtures `S049-02F3-PET-SPELL-AUTOCAST-FALSE/TRUE/MAX` and invalid
  bool 2; test `pet_spell_autocast_preserves_layout_and_checks_boolean_octet`
  checks exact bytes, all strict prefixes, invalid value, and trailing bytes.

## `CMSG_PET_SET_ACTION` (`0x0174`, C→S)

- Native `CGPetInfo__SetAction`, `0x005D5AD0..0x005D5D1A`, sends opcode
  `0x0174`, full pet GUID, and one slot/data pair; another sender branch emits
  an additional pair conditionally before the always-emitted pair. Both layouts
  are 16 or 24 bytes total. Field write order is preserved as transmitted; no
  action-slot policy or EOF claim.
- AzerothCore `WorldSession::HandlePetSetAction`,
  `Handlers/PetHandler.cpp:675–704`, reads full GUID, derives one versus two
  updates from body size 16 versus 24, then reads each u32 position/data pair.
  Position validation and action interpretation are handler policy.
- Pinned wowm `world/pet/cmsg_pet_set_action.wowm:3–11` declares GUID, first
  position/data pair, and optional second pair. Generated codec agrees on widths;
  it permits intermediate body sizes, but native sender and ACore count branch
  establish only 16/24-byte forms. Complete codec rejects partial optional pair
  and any trailing bytes.
- Contract: u64 GUID, one required pair of u32 words, optional second pair;
  exactly 16 or 24 bytes. Fixtures
  `S049-0174-PET-SET-ACTION-SINGLE-ZERO/SINGLE-RAW/DOUBLE-RAW/DOUBLE-MAX`; test
  `pet_set_action_preserves_single_and_optional_pair_layouts` checks exact
  bytes, both conditional forms, all truncation points, and trailing data.

## `CMSG_PET_ACTION` (`0x0175`, C→S)

- Native `CGPetInfo__SendPetAction`, `0x005D4210..0x005D45F1`, sender block
  `0x005D455E..0x005D45C5` constructs opcode `0x0175`, writes current pet full
  u64 GUID, u32 action-data word from argument, full u64 target GUID, then sends.
  The `Put(u64/u32)` helpers and call order establish the fixed 20-byte body;
  no native EOF claim.
- AzerothCore `WorldSession::HandlePetAction`,
  `Handlers/PetHandler.cpp:57–65`, reads `ObjectGuid`, u32 data, ObjectGuid.
  Packed action interpretation and ownership checks are application policy.
- Pinned wowm `world/pet/cmsg_pet_action.wowm:3–7` declares the same order and
  widths; no standalone test case.
- Contract: full little-endian pet GUID, unchanged u32 data, full target GUID;
  exactly 20 bytes. Fixtures `S049-0175-PET-ACTION-ZERO/PACKED-TARGET/MAX`; test
  `pet_action_matches_native_guid_data_target_layout` checks exact bytes, all
  strict prefixes, and trailing-byte rejection.

## `CMSG_PET_NAME_QUERY` (`0x0052`, C→S)

- Native `DBCache__PetNameCache__SendSingleQuery` (`0x00668FB0..0x00669059`)
  writes opcode from cache offset `0x3C`, pet number from query-record offset
  `0x74`, and full GUID through helper `0x0047B100` when cache flag offset
  `0x44` is nonzero. Constructor `0x00676730`, called by initialization
  `0x009CB830..0x009CB849`, sets opcode `0x52` and flag `1`; the initialized
  pet-name cache sender path therefore includes full GUID. Send call is at
  `0x00669022`. This resolves the generic writer's conditional-GUID branch for
  this concrete cache instance.
- AzerothCore `WorldSession::HandlePetNameQuery`,
  `Handlers/PetHandler.cpp:595–605`, reads u32 pet number followed by GUID.
- Pinned wowm `world/queries/cmsg_pet_name_query.wowm:1–5` and generated
  `world/shared/cmsg_pet_name_query_vanilla_tbc_wrath.rs` agree on u32 plus
  full 8-byte GUID. Pinned wowm includes one source test case labeled 1.12;
  local fixtures `S049-0052-PET-NAME-QUERY-FULL-GUID/ZERO/MAX` are independent.
- Contract: exactly 12 body bytes: u32 pet number, u64 GUID, little-endian.
  Test `pet_name_query_matches_exact_twelve_byte_native_and_oracle_layout`
  covers literals, bounds, every strict prefix, and trailing bytes. Static
  sender review does not prove captures or native EOF policy.

## `CMSG_PET_RENAME` (`0x0177`, C→S)

- Native `CGPetInfo__PetRename`, `0x005D4A00..0x005D4AC8`, writes opcode,
  full u64 GUID, CString name, then selector. Null declined-name argument emits
  zero; nonnull emits one and five CStrings at 0x60-byte record strides.
- AzerothCore `WorldSession::HandlePetRename`,
  `Handlers/PetHandler.cpp:819–909`, reads GUID, name, u8 selector, then five
  strings iff selector is nonzero. Its handler continues policy validation
  after parsing; those rules are not wire codec validation.
- Pinned wowm `world/pet/cmsg_pet_rename.wowm:8–14` declares GUID, CString,
  and Bool only, omitting native/AC five-string tail. Track as
  [ORACLE-049-PET-RENAME-DECLINED-TAIL](../../specs/KNOWN-ORACLE-BUGS.md#oracle-049-pet-rename-declined-tail).
- Contract: full u64 GUID, CString, raw selector u8, five CStrings iff selector
  nonzero. Arbitrary name bytes and nonzero selectors preserved. Fixtures
  `S049-0177-PET-RENAME-SINGLE/MAX-GUID/INCLUDED`; test
  `pet_rename_matches_native_conditional_declined_name_layout` covers both
  branches, exact bytes, every truncation prefix, trailing bytes, and raw data.

## `SMSG_PET_NAME_QUERY_RESPONSE` (`0x0053`, S→C)

- Native `ReceivePetName`, `0x006352C0..0x0063538A`, reads u32 pet number,
  CString name, u32 timestamp, then u8 selector. Any nonzero selector reads
  five more strings. Native helper buffers are 0x50/0x60 bytes; no native EOF
  policy claim and no protocol max is inferred from destination buffers.
- AzerothCore `WorldSession::SendPetNameQuery`,
  `Handlers/PetHandler.cpp:608–651`, writes pet number, CString, timestamp,
  selector, and five declined names when present. Missing-pet path writes empty
  name, zero timestamp, and selector zero.
- Pinned wowm `world/queries/smsg_pet_name_query_response.wowm:30–41` declares
  same fields for 2.4.3/3; generated TBC/Wrath codec agrees on widths but uses
  UTF-8 `String` and enum validation. This codec preserves arbitrary name bytes
  and unknown nonzero selector values, matching native zero/nonzero branch.
- Contract: u32 pet number, CString name, u32 timestamp, selector u8, and five
  CStrings iff selector nonzero. Fixtures
  `S049-0053-PET-NAME-QUERY-RESPONSE-EMPTY/MAX/RAW-INCLUDED`; test
  `pet_name_query_response_preserves_raw_fields_and_conditional_names` checks
  both branches, exact bytes, prefixes, and trailing data.

## `SMSG_PET_NAME_INVALID` (`0x0178`, S→C)

- Native `OnPlayerEvent`, `0x006E2E90..0x006E418F`, dispatch arithmetic at
  `0x006E2F93..0x006E2FAA` maps opcode `0x0178` to byte-table offset `0x66`;
  reviewed cached table has byte `0x09` at `0x006E425A` and jump-table slot
  `0x006E41B4` points to body reader `0x006E2FB1`. That block reads u32 reason,
  one string, u8 selector, and when selector is nonzero reads five strings.
  Native `GetString` calls use destination sizes 0x50 and 0x60; these are client
  buffers, not added protocol caps. No EOF policy claim. Cached locators:
  `spec-070/native-paths/0x006E2E90_OnPlayerEvent.asm` and
  `spec-070/functions/006E4190_unlabeled_OnPlayerEvent_dispatch_tables_reviewed-dispatch-tables.asm`.
- AzerothCore `WorldSession::SendPetNameInvalid`,
  `Handlers/PetHandler.cpp:1091–1103`, writes u32 error, CString name, u8
  included marker, and five CStrings when declined names exist.
- Pinned wowm `world/pet/smsg_pet_name_invalid.wowm` declares the same fields for
  2.4.3/3; generated codec uses a two-value marker enum. Native reader branches
  on zero versus nonzero, so codec retains arbitrary nonzero marker via
  `NonZeroU8` and raw u32 reason. Strings remain arbitrary bytes, not UTF-8.
- Contract: raw u32 reason, NUL-terminated name, selector u8, and exactly five
  NUL-terminated strings iff selector is nonzero. Fixtures
  `S049-0178-PET-NAME-INVALID-NOT-INCLUDED/NO-NAMES-NAME/RAW-INCLUDED`; test
  `pet_name_invalid_preserves_raw_reason_strings_and_conditional_tail` checks
  both conditional forms, arbitrary bytes, exact lengths, truncation, and
  trailing bytes.

## `SMSG_PET_GUIDS` (`0x04AA`, S→C)

- Native `CGPetInfo__OnPetGUIDs`, `0x005D6550..0x005D65BE`, reads a u32 count
  with `0x0047B3C0`, then loops count times reading full u64 GUIDs with
  `0x0047B400`. It consumes each declared GUID; storing only within the
  client's current array is application behavior. Static path does not prove
  EOF policy.
- AzerothCore registers `STATUS_NEVER` (`Server/Protocol/Opcodes.cpp:1325`);
  no sender found. `Player.cpp:11802` only has a commented mention.
- Pinned wowm `world/pet/smsg_pet_guids.wowm:1–5` declares u32 count then
  `Guid[count]`, only for 3.3.5. Wrath generated codec agrees on layout but adds
  its own allocation/body caps; this implementation does not inherit arbitrary
  caps and instead verifies count feasibility against available bytes before
  allocation. No standalone wowm test case.
- Contract: u32 count plus exactly count full u64 GUIDs; checked count
  conversion/multiplication, remaining-byte feasibility before allocation,
  typed allocation failure, and complete-body trailing check. Fixtures
  `S049-04AA-PET-GUIDS-ZERO/ONE/MULTIPLE/COUNT-MAX-NO-ELEMENTS`; test
  `pet_guids_validate_count_and_match_independent_fixtures` checks exact bytes,
  all prefixes, impossible maximum count, and trailing-byte rejection.

## `SMSG_PET_ACTION_FEEDBACK` (`0x02C6`, S→C)

- Native `CGPetInfo__OnPetActionFeedback`, `0x005D4DA0..0x005D4EAC`, reads
  one byte with helper `0x0047B340`; dispatches values 1–4 and returns handled
  for others without further body reads. No EOF policy claim.
- AzerothCore `Unit::SendPetActionFeedback`, `Entities/Unit/Unit.cpp:12993–
  13001`, writes the caller-provided `uint8` as a one-byte body.
- Pinned wowm `world/pet/smsg_pet_action_feedback.wowm:10–16` declares
  `PetFeedback:u8` with values 1–4; generated codec requires one byte but
  validates enum values. Codec preserves unknown octets as raw `u8`.
- Contract: exactly one raw feedback octet. Fixtures
  `S049-02C6-PET-ACTION-FEEDBACK-ZERO/KNOWN/RAW`; test
  `pet_action_feedback_preserves_raw_result_octet` checks exact bytes, short
  input, and trailing-byte rejection.

## `SMSG_PET_MODE` (`0x017A`, S→C)

- Native `CGPetInfo__OnPetMode`, `0x005D3630..0x005D369A`, reads an 8-byte
  value with helper `0x0047B400`, then a 4-byte value with `0x0047B3C0`. It
  compares the full GUID and consumes the second word for pet-mode handling.
  This proves a 12-byte body and field-group order, not EOF policy or sender
  output.
- AzerothCore registers `STATUS_NEVER` (`Server/Protocol/Opcodes.cpp:509`); no
  sender/body writer found. Pinned wowm `world/pet/smsg_pet_mode.wowm:8–17`
  splits trailing word into `react_state`, `command_state`, `unknown1`, and
  `pet_enabled`; generated codec requires 12 bytes. No wowm test case.
- Contract: raw u64 GUID followed by four raw u8 fields, exactly 12 bytes.
  Catalog-like values remain raw to preserve unknown bytes. Fixtures
  `S049-017A-PET-MODE-ZERO/RAW/MAX`; test
  `pet_mode_preserves_raw_state_octets_and_native_body_length` checks exact
  bytes, all strict prefixes, and trailing-byte rejection.

## `SMSG_PET_RENAMEABLE` (`0x0475`, S→C)

- Native `CGPetInfo__OnPetRenameable`, `0x005D3140..0x005D3155`, performs no
  message-data reads. It calls `0x0081B530` with zero and event value `0x025B`,
  returns handled, and does not access the data-store argument. This supports
  an empty payload for this handler; it does not establish framing/EOF policy.
- AzerothCore registers `SMSG_PET_RENAMEABLE` as `STATUS_NEVER`
  (`Server/Protocol/Opcodes.cpp:1272`); no sender body exists in pinned game
  sources. Pinned wowm has no declaration for this opcode.
- Contract: empty body from native no-read handler path. Independent empty
  fixture `S049-0475-PET-RENAMEABLE-EMPTY`; test
  `pet_renameable_matches_native_empty_handler_body` checks zero length and
  trailing-byte rejection. Provisional only; sender-side evidence is absent.

## `CMSG_PET_CANCEL_AURA` (`0x026B`, C→S)

- Native `Spell_C_CancelActiveSpell`, `0x00802F80..0x008034F7`, has a sender
  block at `0x00803488..0x008034F6` that constructs opcode `0x026B`, writes a
  full u64 GUID through helper
  `0x0047B100`, writes a u32 spell identifier through `0x0047B0A0`, then sends
  at `0x008034DD`. Exact field widths/order are directly visible; native EOF
  policy is not.
- AzerothCore `WorldSession::HandlePetCancelAuraOpcode`,
  `Handlers/SpellHandler.cpp:602–606`, reads `ObjectGuid` then `uint32 spellId`.
  Subsequent spell/pet checks are application policy.
- Pinned wowm `world/pet/cmsg_pet_cancel_aura.wowm:1–6` declares `Guid` then
  `Spell`; generated shared codec reads raw u64 + u32 and requires 12 bytes.
  No standalone wowm `test` case is attached.
- Contract: full little-endian u64 GUID plus raw little-endian u32 spell ID,
  exactly 12 bytes. Fixtures `S049-026B-PET-CANCEL-AURA-ZERO/RAW/MAX`; test
  `pet_cancel_aura_matches_native_guid_and_spell_layout` checks exact bytes,
  all strict prefixes, and trailing-byte rejection.

## `CMSG_PET_STOP_ATTACK` (`0x02EA`, C→S)

- Native `CGPetInfo__PetClearTarget`, `0x005D4650..0x005D46EA`, constructs
  opcode `0x02EA`, writes the current pet's two GUID halves through
  `CDataStore::Put(u64)` helper `0x0047B100` at
  `0x005D46A5..0x005D46AA`, and sends at `0x005D46B2`. This sender does not
  claim native EOF policy.
- AzerothCore `WorldPackets::Pet::PetStopAttack::Read`,
  `Server/Packets/PetPackets.cpp:30–33`, reads `PetGUID`; `ObjectGuid.cpp:76–80`
  reads raw u64. Handler authorization/ownership checks are application policy.
- Pinned wowm `world/pet/cmsg_pet_stop_attack.wowm:1–5` declares one `Guid`;
  generated shared codec uses full 8-byte Guid. No standalone wowm `test` case
  is attached.
- Contract: one full little-endian u64 GUID, exactly eight bytes. Fixtures
  `S049-02EA-PET-STOP-ATTACK-ZERO/GUID/MAX`; test
  `pet_stop_attack_matches_native_full_guid_literal` checks exact bytes, all
  strict prefixes, and trailing-byte rejection.

## `CMSG_PET_ABANDON` (`0x0176`, C→S)

- Native `CGPetInfo__PetAbandon`, `0x005D4900..0x005D49F6`, constructs
  opcode `0x0176`, writes current pet's two GUID halves through
  `CDataStore::Put(u64)` helper `0x0047B100` at `0x005D494B..0x005D4950`, and
  sends that message at `0x005D4959`. Later construction of
  `MSG_LIST_STABLED_PETS` is a separate packet and not part of this body.
- AzerothCore `WorldPackets::Pet::PetAbandon::Read`,
  `Server/Packets/PetPackets.cpp:25–28`, reads `PetGUID`; `ObjectGuid.cpp:76–80`
  reads raw u64. Handler policy does not alter body layout.
- Pinned wowm `world/pet/cmsg_pet_abandon.wowm:1–5` declares one `Guid`; generated
  shared codec uses full 8-byte Guid. No standalone wowm `test` case is attached.
- Contract: one full little-endian u64 GUID, exactly eight bytes. Fixtures
  `S049-0176-PET-ABANDON-ZERO/GUID/MAX`; test
  `pet_abandon_matches_native_full_guid_literal` checks exact bytes, all strict
  prefixes and trailing-byte rejection.

## `SMSG_PET_ACTION_SOUND` (`0x0324`, S→C)

- Native `OnUnitPetActionSound`, `0x00716B90..0x00716BFF`, reads first an
  eight-byte value through helper `0x0047B400` and then a four-byte value
  through `0x0047B3C0`. Their disassembly bounds-checks 8 and 4 bytes and
  advances the input cursor by those widths. The handler branches on the second
  raw word; this establishes a fixed 12-byte field layout, not EOF policy.
- AzerothCore `WorldPackets::Pet::PetActionSound::Write`,
  `Server/Packets/PetPackets.cpp:54–59`, writes `UnitGUID` and `int32(Action)`;
  packet constructor at `PetPackets.h:101–107` reserves `8 + 4` bytes.
  `ObjectGuid.cpp:70–74` serializes `ObjectGuid` as raw u64, not packed GUID.
- Pinned wowm `world/pet/smsg_pet_action_sound.wowm:1–13` declares `Guid` plus
  `PetTalkReason:u32` with named values 0/1 and no attached `test` case.
  Generated shared codec
  `wow_world_messages/src/world/shared/smsg_pet_action_sound_vanilla_tbc_wrath.rs`
  requires 12 bytes and reads raw Guid/u32 before enum conversion. Native
  handler's branch values are broader than wowm's named enum set; codec keeps
  reason as raw u32 and preserves all values.
- Contract: full little-endian u64 GUID plus raw little-endian u32 reason, exactly
  12 bytes. Fixtures `S049-0324-PET-ACTION-SOUND-SPECIAL/ATTACK/RAW`; test
  `pet_action_sound_matches_independent_full_guid_and_reason_literals` checks
  exact bytes, every strict prefix and trailing-byte rejection.

## `SMSG_PET_DISMISS_SOUND` (`0x0325`, S→C)

- Cached native candidate handler `0x00716C00..0x00716CC0` (static opcode-map
  call at `0x00742747`, locator only) reads a u32 through `0x0047B3C0`, then
  three binary32 words through `0x0047B440`. Each helper bounds-checks four
  input bytes and advances by four; handler then uses the position. This shows
  4 + 3×4 reads in that code path, not runtime registration or EOF policy.
- AzerothCore `PetDismissSound::Write`, `Server/Packets/PetPackets.cpp:61–67`,
  writes signed 32-bit model ID and three floats; packet constructor at
  `PetPackets.h:111–117` reserves `4 + 12` bytes. `Unit.cpp:13009–13014` sends
  this packet, with caller `PetHandler.cpp:291`.
- Pinned wowm `world/pet/smsg_pet_dismiss_sound.wowm:1–9` declares u32 plus
  `Vector3d`; comment says no Wrath emulator implementation, and no standalone
  wowm `test` is attached. Generated shared codec
  `wow_world_messages/src/world/shared/smsg_pet_dismiss_sound_vanilla_tbc_wrath.rs`
  requires 16 bytes and helper reads/writes three little-endian binary32 values.
  Native, AzerothCore sender, and wowm agree on widths/direction evidence; no
  gameplay bounds are copied into codec.
- Contract: raw u32 plus three lossless IEEE-754 binary32 words, exactly 16
  bytes. Fixtures `S049-0325-PET-DISMISS-SOUND-ZERO/FLOAT-BITS/MAXIMUM`; test
  `pet_dismiss_sound_preserves_exact_position_float_words` checks exact bytes,
  every strict prefix, NaN payload/signed zero, and trailing-byte rejection.

## `SMSG_PET_LEARNED_SPELL` / `SMSG_PET_UNLEARNED_SPELL` (`0x0499` / `0x049A`, S→C)

- Native shared `CGPetInfo__OnPetSpellChanges`,
  `0x005D4C30..0x005D4D9B`, branches on opcode. Each branch calls
  `CDataStore::Get(u32)` helper `0x0047B3C0` once: unlearned at
  `0x005D4C59`, learned at `0x005D4CF3`. No other message-body reads occur in
  either branch. This establishes one raw u32 per body, not EOF policy.
- AzerothCore `PetLearnedSpell::Write` and `PetUnlearnedSpell::Write`,
  `Server/Packets/PetPackets.cpp:42–52`, each write one `uint32`; packet
  constructors at `PetPackets.h:72–84` reserve four bytes.
- Pinned wowm `world/spell/smsg_pet_learned_spell.wowm:1–5` and
  `smsg_pet_unlearned_spell.wowm:1–5` are build-3.3.5 declarations with one
  `Spell` u32 each and no attached `test` cases. Generated Wrath codecs keep
  each spell as u32 and require body size four.
- Contract: one raw little-endian u32 per message; spell-catalog membership is
  not codec validation. Fixtures `S049-0499-PET-LEARNED-SPELL-ZERO/RAW/MAX` and
  `S049-049A-PET-UNLEARNED-SPELL-ZERO/RAW/MAX`; tests
  `pet_learned_spell_preserves_raw_u32_body` and
  `pet_unlearned_spell_preserves_raw_u32_body` cover exact bytes, all strict
  prefixes, and trailing-byte rejection.

## `SMSG_PET_BROKEN` (`0x02AF`, S→C)

- Target: unmodified build-12340 client SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Source pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
  AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native cached handler excerpt
  `.upstream/native-12340/message-handler-excerpts/0x005D3120_CGPetInfo__OnPetBroken.asm`
  shows handler `0x005D3120..0x005D3133`: pushes constant `0x1C4`, calls
  `0x005216F0`, returns success. No packet-reader/body access occurs in this
  handler. Cached handler-map registration is a locator, not independent proof
  of runtime registration, packet boundaries, server output, or EOF policy.
- AzerothCore `Server/Protocol/Opcodes.cpp:818` registers opcode with
  `STATUS_NEVER`; `Opcodes.h:717` names value. Search of pinned
  `src/server/game` found no `SMSG_PET_BROKEN` sender or body writer. Thus there
  is no matching exercised AzerothCore output layout to compare.
- Pinned wowm
  `wow_message_parser/wowm/world/pet/smsg_pet_broken.wowm:1–6` has
  `#tag_all versions "1 2 3"` and declares an empty server message, while its
  comment says “Not implemented in any Wrath emulator.” There is no attached
  wowm `test` case. Generated
  `wow_world_messages/src/world/shared/smsg_pet_broken_vanilla_tbc_wrath.rs`
  has size zero, rejects nonzero declared body size, and writes no fields.
- Selected-source provisional contract: empty body, following wowm declaration
  with native handler's no-read behavior as limited corroboration. Missing
  AzerothCore sender and native output evidence remain explicit gaps. The
  complete-body API rejects trailing bytes; this does not claim native EOF
  policy or server emission compatibility.
- Fixture `S049-02AF-PET-BROKEN-EMPTY`; integration test
  `pet_broken_matches_independent_empty_body_literal`. Fixture is a synthetic
  independent empty byte literal, not a capture.

## `SMSG_PET_SPELLS` (`0x0179`, S→C)

- Native handler-map row locates `CGPetInfo__OnPetSpells`,
  `0x005D6B90..0x005D6D8F`; registration locator is `0x005D6DCE`. The handler
  reads a full 8-byte GUID. If both GUID words are zero, it skips the rest of
  the body. Otherwise it reads a u16 family, u32 duration, four state octets,
  ten u32 action-bar words, a u8 spell count plus that many u32 spell words,
  then a u8 cooldown count plus that many records of `(u32, u16, u32, u32)`.
  This is static body-reader evidence, not capture or EOF policy.
- AzerothCore `Player.cpp:9748–9818` writes the same nonzero-GUID layout for a
  controlled pet, including ten action-bar words and u8-counted spell/cooldown
  arrays. `Player.cpp:9366–9369` and `9968–9971` emit zero GUID only when
  removing the action bar. Possession/charm/vehicle writers use the same fixed
  prefix and arrays (`9823–9962`). These are server sender paths, not native
  sender evidence.
- Pinned wowm `world/pet/smsg_pet_spells.wowm` 3.3.5 declaration agrees on field
  order and widths. Its generated codec conditions the optional tail on body
  remainder and narrows/validates several enum-like values; native instead
  branches on GUID zero. AzerothCore encodes the four state octets as two u8s
  plus u16 flags. Cooldown writer uses high bit `0x80000000` in category
  cooldown as an infinity sentinel; native tests that high bit and masks it
  before use. Preserve raw state and cooldown words rather than copying
  generated enum or `Duration` interpretations.
- Selected source layout: zero-GUID removal form has an 8-byte body; nonzero
  GUID variant has fixed prefix, ten action-bar words, and the two u8-counted
  arrays. Provisional codec `world::messages::pet::SmsgPetSpells` represents
  removal separately from active state, preserves raw fields, validates both
  u8 counts, checks each count's minimum-byte feasibility before allocation,
  and rejects trailing bytes. No application count cap is added.
- Independent fixture IDs `S049-0179-PET-SPELLS-REMOVE-ZERO` and
  `S049-0179-PET-SPELLS-ACTIVE-RAW-ARRAYS`; public regression
  `pet_spells_zero_guid_removes_action_bar` and
  `pet_spells_active_layout_matches_native_counted_arrays` check exact
  bytes/length, both branches, count arrays, strict prefixes, infeasible counts,
  trailing data, and constructor invariants. Existing arbitrary-input
  test `arbitrary_pet_message_bodies_do_not_panic` now includes this decoder.
  No server-emission, capture, or native EOF claim.
