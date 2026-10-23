# SPEC-071 provisional pet-message review

Historical delivery note: this review supported an out-of-order provisional pet
slice. Canonical [SPEC-049](../../specs/implemented/SPEC-049-pets-and-stables.md)
now owns these messages and records full per-direction review; use its
[native/source dossier](spec-049-review.md) for current dispositions.

Native addresses below use cached `.upstream/native-12340/client-12340.text.disassembly.txt`; reviewed receiver excerpts are in `.upstream/native-12340/message-handler-excerpts/`. The cache README/manifest identifies pinned-image checksums; these artifacts are static evidence, not captures.

## `SMSG_PETGODMODE` (`0x001D`, S→C)

- Native registration at `0x006E8A28` selects shared receiver `OnPlayerEvent`
  (`0x006E2E90..0x006E418F`). Its opcode-comparison path sends `0x001D` to
  `0x006E2F00`; this calls helper `0x00401140`, which calls `CDataStore` u8
  reader `0x0047B340` and stores one byte. The branch compares that byte with
  zero for UI handling and performs no further message reads. The reviewed path
  observes one raw u8 field; EOF trace remains untraced, and codec preserves the
  raw byte rather than imposing boolean semantics.
- Pinned AzerothCore `Opcodes.h:59` / `Opcodes.cpp:160` provide catalog metadata
  only; no writer was found. Pinned wowm has no declaration or test. No
  cross-source layout agreement is claimed.
- Contract: exactly one raw octet; preserve all values, including nonzero
  values beyond 1. The public complete-body codec rejects trailing bytes as
  local policy. Fixtures `S049-001D-SC-PET-GODMODE-ZERO-READ`,
  `S049-001D-SC-PET-GODMODE-RAW-READ`, and
  `S049-001D-SC-PET-GODMODE-MAX-READ`; test
  `pet_godmode_preserves_native_raw_octet` covers exact bytes, truncation,
  and trailing data. No capture claim.

## `CMSG_REQUEST_PET_INFO` (`0x0279`, C→S)

- Native `CGPetInfo__EnterWorld`, `0x005D6E60..0x005D6F09`, sends opcode
  `0x0279` only on the nonzero-pet-GUID branch. It constructs the message,
  writes the u32 opcode at `0x005D6EA8..0x005D6ECA`, and sends at
  `0x005D6ED6`; no body-field writes occur. Post-send local work converges on
  function return `0x005D6F09` without another `0x0279` construction. This
  proves the empty native sender body, not packet capture or server receive/EOF
  policy.
- AzerothCore `WorldPackets::Pet::RequestPetInfo::Read` in
  `Server/Packets/PetPackets.h:94` is empty; handler
  `MiscHandler.cpp:1560–1573` consumes no fields. wowm
  `world/pet/cmsg_request_pet_info.wowm:1–5` declares an empty message for all
  versions; no attached wowm `test` fixture. Generated shared codec
  `wow_world_messages/src/world/shared/cmsg_request_pet_info_vanilla_tbc_wrath.rs`
  requires size zero and writes no body fields.
- Contract: empty body. Fixture `S049-0279-CS-CMSG-REQUEST-PET-INFO-EMPTY-READ`; integration
  test `request_pet_info_matches_native_empty_body_literal` checks exact body,
  encoded length and trailing-byte rejection.

## `CMSG_PET_SPELL_AUTOCAST` (`0x02F3`, C→S)

- Native `CGPetInfo__SetSpellAutocast`, `0x005D5E10..0x005D6013`, sender block
  `0x005D5F6E..0x005D5FDC` writes opcode, full u64 pet GUID through
  `0x0047B100`, raw u32 spell ID through `0x0047B0A0`, then one boolean octet
  through `0x0047AFE0`, and sends. Native construction normalizes boolean to
  0/1; local cleanup then returns at `0x005D6013` with no further body writes.
  Native sender/body path is complete; no server receive/EOF claim.
- AzerothCore `PetSpellAutocast::Read`, `Server/Packets/PetPackets.cpp:35–40`,
  reads ObjectGuid, u32 spell ID, and bool; packet fields are in
  `PetPackets.h:59–68`.
- Pinned wowm `world/pet/cmsg_pet_spell_autocast.wowm:1–8` declares Guid, Spell,
  and `Bool`; generated shared codec requires 13 bytes and accepts only 0/1
  through `read_bool_u8`, but panics on other octets. Our codec maps malformed
  bool to typed `PetError::InvalidBoolean` and propagates no panic.
- Contract: full u64 GUID, raw u32 spell ID, Bool u8 constrained to 0/1; exactly
  13 bytes. Fixtures
  `S049-02F3-CS-PET-SPELL-AUTOCAST-FALSE-READ`,
  `S049-02F3-CS-PET-SPELL-AUTOCAST-TRUE-READ`,
  `S049-02F3-CS-PET-SPELL-AUTOCAST-MAX-READ`, and
  `S049-02F3-CS-PET-SPELL-AUTOCAST-INVALID-BOOL-BOUNDARY`; test
  `pet_spell_autocast_preserves_layout_and_checks_boolean_octet`
  checks exact bytes, all strict prefixes, invalid value, and trailing bytes.

## `CMSG_PET_SET_ACTION` (`0x0174`, C→S)

- Native `CGPetInfo__SetAction`, `0x005D5AD0..0x005D5D19`, sends opcode
  `0x0174`, full pet GUID, and one slot/data pair; its `swap >= 0` branch emits
  an additional pair before the always-emitted pair. Both branches return at
  `0x005D5D19` after send, with no later body writes; observed bodies are 16 or
  24 bytes. A second sender, `CGPetInfo__SetAutocast`
  (`0x005D5D20..0x005D5E0F`), sends the same opcode with full GUID and exactly
  one slot/data pair, then returns at `0x005D5E0F`. Field write order is
  preserved as transmitted; action-slot policy and native EOF remain outside
  this sender trace.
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
  `S049-0174-CS-PET-SET-ACTION-SINGLE-ZERO-READ`, `S049-0174-CS-PET-SET-ACTION-SINGLE-RAW-READ`, `S049-0174-CS-PET-SET-ACTION-DOUBLE-RAW-READ`, and `S049-0174-CS-PET-SET-ACTION-DOUBLE-MAX-READ`; test
  `pet_set_action_preserves_single_and_optional_pair_layouts` checks exact
  bytes, both conditional forms, all truncation points, and trailing data.

## `CMSG_PET_ACTION` (`0x0175`, C→S)

- Native `CGPetInfo__SendPetAction`, `0x005D4210..0x005D45F0`, sender block
  `0x005D455E..0x005D45C5` constructs opcode `0x0175`, writes current pet full
  u64 GUID, u32 action-data word from argument, full u64 target GUID, sends at
  `0x005D45C5`, then returns at `0x005D45F0` without further body writes.
- Additional native senders use the same order and 20-byte body. In
  `CGPetInfo__PetDismiss` (`0x005D46F0..0x005D48FD`), the non-vehicle,
  non-special-pet branch writes pet GUID, action word `0x07000003`, and zero
  target GUID, sends at `0x005D48BE`, performs local event handling, and returns
  at `0x005D48FD`. `Script_CastSpellByID`
  (`0x0053E060..0x0053E283`) and `Script_CastSpellByName`
  (`0x00540310..0x00540509`) also write GUID/action-data/target-GUID, send, and
  return on their direct pet-spell branches. These are native sender traces;
  they do not establish server EOF behavior or capture bytes.
- All eight cached immediate `0x0175` hits were classified. The remaining four
  are non-sender uses: `CGlueMgr__SurveyExecute`
  (`0x004E4B30..0x004E4E75`, hit `0x004E4DA8`) passes the value in its survey
  path; `CGTutorial__TriggerTutorial` (`0x00530840..0x005308CD`, hit
  `0x005308B3`) passes it to local handling; `StaticDBLoadAll`
  (`0x006337D0..0x0063478E`, hit `0x006340FA`) uses it in database-table
  registration; and `CGItem_C__Use` (`0x00708C20..0x007093EE`, hit
  `0x00709391`) passes it to local item/UI handling. None correlates the
  literal with a packet send. This classifies the immediate-value hits, not
  computed opcode writes or all runtime invocation.
- AzerothCore `WorldSession::HandlePetAction`,
  `Handlers/PetHandler.cpp:57–65`, reads `ObjectGuid`, u32 data, ObjectGuid.
  Packed action interpretation and ownership checks are application policy.
- Pinned wowm `world/pet/cmsg_pet_action.wowm:3–7` declares the same order and
  widths; no standalone test case.
- Contract: full little-endian pet GUID, unchanged u32 data, full target GUID;
  exactly 20 bytes. Fixtures `S049-0175-CS-PET-ACTION-ZERO-READ`, `S049-0175-CS-PET-ACTION-PACKED-TARGET-READ`, and `S049-0175-CS-PET-ACTION-MAX-READ`; test
  `pet_action_matches_native_guid_data_target_layout` checks exact bytes, all
  strict prefixes, and trailing-byte rejection.

## `CMSG_PET_NAME_QUERY` (`0x0052`, C→S)

- Native `DBCache__PetNameCache__SendSingleQuery` (`0x00668FB0..0x00669056`)
  writes opcode from cache offset `0x3C`, pet number from query-record offset
  `0x74`, and full GUID through helper `0x0047B100` when cache flag offset
  `0x44` is nonzero. Constructor `0x00676730`, called by initialization
  `0x009CB830..0x009CB849`, sets opcode `0x52` and flag `1`; the initialized
  pet-name cache sender path therefore includes full GUID. It sends at
  `0x00669022`, completes local callback handling, and returns at `0x00669056`
  without further body writes. This resolves the generic writer's conditional-
  GUID branch for this concrete cache instance.
- AzerothCore `WorldSession::HandlePetNameQuery`,
  `Handlers/PetHandler.cpp:595–605`, reads u32 pet number followed by GUID.
- Pinned wowm `world/queries/cmsg_pet_name_query.wowm:1–5` and generated
  `world/shared/cmsg_pet_name_query_vanilla_tbc_wrath.rs` agree on u32 plus
  full 8-byte GUID. Pinned wowm includes one source test case labeled 1.12;
  local fixtures `S049-0052-CS-PET-NAME-QUERY-FULL-GUID-READ`, `S049-0052-CS-PET-NAME-QUERY-ZERO-READ`, and `S049-0052-CS-PET-NAME-QUERY-MAX-READ` are independent.
- Contract: exactly 12 body bytes: u32 pet number, u64 GUID, little-endian.
  Test `pet_name_query_matches_exact_twelve_byte_native_and_oracle_layout`
  covers literals, bounds, every strict prefix, and trailing bytes. Static
  sender review is not a capture; native EOF trace remains untraced.

## `CMSG_PET_RENAME` (`0x0177`, C→S)

- Native `CGPetInfo__PetRename`, `0x005D4A00..0x005D4AC7`, writes opcode,
  full u64 GUID, CString name, then selector. Null declined-name argument emits
  zero; nonnull emits one and five CStrings at 0x60-byte record strides. Both
  branches send at `0x005D4A98` and return at `0x005D4AC7`; no later body writes.
  Native sender/body path is complete; server receive/EOF behavior remains
  separate.
- AzerothCore `WorldSession::HandlePetRename`,
  `Handlers/PetHandler.cpp:819–909`, reads GUID, name, u8 selector, then five
  strings iff selector is nonzero. Its handler continues policy validation
  after parsing; those rules are not wire codec validation.
- Pinned wowm `world/pet/cmsg_pet_rename.wowm:8–14` declares GUID, CString,
  and Bool only, omitting native/AC five-string tail. Track as
  [ORACLE-049-PET-RENAME-DECLINED-TAIL](../../specs/KNOWN-ORACLE-BUGS.md#oracle-049-pet-rename-declined-tail-wowm-omits-five-client-strings).
- Contract: full u64 GUID, CString, raw selector u8, five CStrings iff selector
  nonzero. Arbitrary name bytes and nonzero selectors preserved. Fixtures
  `S049-0177-CS-PET-RENAME-SINGLE-READ`, `S049-0177-CS-PET-RENAME-MAX-GUID-READ`, and `S049-0177-CS-PET-RENAME-INCLUDED-READ`; test
  `pet_rename_matches_native_conditional_declined_name_layout` covers both
  branches, exact bytes, every truncation prefix, trailing bytes, and raw data.

## `SMSG_PET_NAME_QUERY_RESPONSE` (`0x0053`, S→C)

- Native registration at `0x00635BD7` maps `0x0053` to `ReceivePetName`
  (`0x006352C0..0x00635389`). It reads u32 pet number, CString name, u32
  timestamp, then u8 selector. Any nonzero selector reads five more CStrings.
  All branches finish local cache handling and return handled at `0x00635389`
  without further datastore reads. Native helper destination buffers are
  0x50/0x60 bytes; they are not protocol limits. Native body/direction path is
  complete; EOF policy remains untraced.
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
  `S049-0053-SC-PET-NAME-QUERY-RESPONSE-EMPTY-READ`, `S049-0053-SC-PET-NAME-QUERY-RESPONSE-MAX-READ`, and `S049-0053-SC-PET-NAME-QUERY-RESPONSE-RAW-INCLUDED-READ`; test
  `pet_name_query_response_preserves_raw_fields_and_conditional_names` checks
  both branches, exact bytes, prefixes, and trailing data.

## `SMSG_PET_NAME_INVALID` (`0x0178`, S→C)

- Native `OnPlayerEvent`, `0x006E2E90..0x006E418F`, dispatch arithmetic at
  `0x006E2F93..0x006E2FAA` maps opcode `0x0178` to byte-table offset `0x66`;
  reviewed cached table has byte `0x09` at `0x006E425A` and jump-table slot
  `0x006E41B4` targets body reader `0x006E2FB1`. The reader consumes u32
  reason, CString name, and u8 selector. Selector zero jumps to shared handled
  return `0x006E2EFF`; any nonzero selector reads exactly five CStrings, invokes
  local UI handling, then returns handled at `0x006E304E`. No path reads more
  datastore fields after the selected body. String destination sizes 0x50 and
  0x60 are client buffers, not protocol caps. Native body/direction/return path
  is complete; EOF/trailing-byte behavior remains untraced. Cached locators:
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
  `S049-0178-SC-PET-NAME-INVALID-NOT-INCLUDED-READ`, `S049-0178-SC-PET-NAME-INVALID-NO-NAMES-NAME-READ`, and `S049-0178-SC-PET-NAME-INVALID-RAW-INCLUDED-READ`; test
  `pet_name_invalid_preserves_raw_reason_strings_and_conditional_tail` checks
  both conditional forms, arbitrary bytes, exact lengths, truncation, and
  trailing bytes.

## `SMSG_PET_GUIDS` (`0x04AA`, S→C)

- Native `CGPetInfo__OnPetGUIDs`, `0x005D6550..0x005D65BE`, reads a u32 count
  with helper `0x0047B3C0`, then loops exactly that many times reading a full
  u64 GUID with `0x0047B400`. It consumes each declared GUID even when the
  value exceeds the client's current storage array; storage is application
  behavior. Zero and nonzero count paths converge on handled return at
  `0x005D65BD`, with no further datastore reads. Native body/direction path is
  complete; EOF policy remains untraced.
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
  `S049-04AA-SC-PET-GUIDS-ZERO-COUNT-READ`, `S049-04AA-SC-PET-GUIDS-ONE-READ`, `S049-04AA-SC-PET-GUIDS-MULTIPLE-READ`, and `S049-04AA-SC-PET-GUIDS-COUNT-MAX-NO-ELEMENTS-BOUNDARY`; test
  `pet_guids_validate_count_and_match_independent_fixtures` checks exact bytes,
  all prefixes, impossible maximum count, and trailing-byte rejection.

## `SMSG_PET_ACTION_FEEDBACK` (`0x02C6`, S→C)

- Native registration at `0x005D6E0E` maps `0x02C6` to
  `CGPetInfo__OnPetActionFeedback` (`0x005D4DA0..0x005D4EAB`). The receiver
  reads one feedback octet with `0x0047B340`, then switches on its value. Values
  2 and 3 each read one additional u32 with `0x0047B3C0` before handled returns
  at `0x005D4E5F` and `0x005D4E94`. Values 1 and 4 return through local UI
  branches without another datastore read; zero and values above 4 take the
  default handled return at `0x005D4EAB` without another read. Native therefore
  establishes a conditional four-byte tail for feedback values 2 and 3, not a
  uniform one-byte body. EOF/trailing-byte behavior remains untraced.
- AzerothCore `Unit::SendPetActionFeedback`, `Entities/Unit/Unit.cpp:12993–
  13001`, writes the caller-provided `uint8` as a one-byte body. Its located
  caller (`SpellHandler.cpp:633`) sends only `FEEDBACK_PET_DEAD = 1`, so it
  exercises the native no-tail branch and does not establish layouts for 2/3.
- Pinned wowm `world/pet/smsg_pet_action_feedback.wowm:10–16` declares
  `PetFeedback:u8` with values 1–4; generated codec requires one byte and
  validates enum values. Both sources conflict with the native conditional u32
  reads for values 2 and 3. Track this discrepancy as
  [ORACLE-049-PET-ACTION-FEEDBACK-TAIL](../../specs/KNOWN-ORACLE-BUGS.md#oracle-049-pet-action-feedback-tail-native-conditional-spell-id).
- User approved correction under canonical SPEC-049. Runtime codec now retains
  every feedback octet and requires a raw u32 spell ID exactly for values 2/3;
  its body length is one or five bytes. Fixtures
  `S049-02C6-SC-PET-ACTION-FEEDBACK-ZERO-READ`, `S049-02C6-SC-PET-ACTION-FEEDBACK-KNOWN-READ`, `S049-02C6-SC-PET-ACTION-FEEDBACK-RAW-READ`, `S049-02C6-SC-PET-ACTION-FEEDBACK-SPELL-ZERO-READ`, and `S049-02C6-SC-PET-ACTION-FEEDBACK-SPELL-MAX-READ` cover
  no-tail and both conditional branches, with strict-prefix and trailing-byte
  rejection. Constructor tests enforce selector/tail presence. Native unread
  suffix and EOF behavior remain untraced.

## `SMSG_PET_MODE` (`0x017A`, S→C)

- Native registration at `0x005D6DFE` maps `0x017A` to
  `CGPetInfo__OnPetMode` (`0x005D3630..0x005D3699`). It reads a u64 GUID with
  `0x0047B400`, then a u32 state word with `0x0047B3C0`; it compares the full
  GUID and uses the word for pet-mode handling. Both matching and nonmatching
  GUID paths return handled at `0x005D3699` with no further datastore reads.
  Native body/direction path is complete; EOF policy and sender output remain
  untraced.
- AzerothCore registers `STATUS_NEVER` (`Server/Protocol/Opcodes.cpp:509`); no
  sender/body writer found. Pinned wowm `world/pet/smsg_pet_mode.wowm:8–17`
  splits trailing word into `react_state`, `command_state`, `unknown1`, and
  `pet_enabled`; generated codec requires 12 bytes. No wowm test case.
- Contract: raw u64 GUID followed by four raw u8 fields, exactly 12 bytes.
  Catalog-like values remain raw to preserve unknown bytes. Fixtures
  `S049-017A-SC-PET-MODE-ZERO-READ`, `S049-017A-SC-PET-MODE-RAW-READ`, and `S049-017A-SC-PET-MODE-MAX-READ`; test
  `pet_mode_preserves_raw_state_octets_and_native_body_length` checks exact
  bytes, all strict prefixes, and trailing-byte rejection.

## `SMSG_PET_RENAMEABLE` (`0x0475`, S→C)

- Native registration at `0x005D6E31` maps `0x0475` to
  `CGPetInfo__OnPetRenameable` (`0x005D3140..0x005D3155`). The complete handler
  calls `0x0081B530` with zero and local event `0x025B`, then returns handled at
  `0x005D3154`; it performs no datastore read. wowdecomp reconstructs the same
  active event handler. This establishes a valid empty-body message; native
  EOF/trailing-byte behavior remains untraced.
- AzerothCore registers `SMSG_PET_RENAMEABLE` as `STATUS_NEVER`
  (`Server/Protocol/Opcodes.cpp:1272`); no sender body exists in pinned game
  sources. Pinned wowm has no declaration for this opcode.
- The native and wowdecomp handlers perform the message-specific event action
  without body fields. Treat this as ordinary empty-body codec support, not a
  catalog-only disposition or evidence exception. Strict suffix rejection is
  local complete-body API behavior, not a native EOF claim.

## `CMSG_PET_CANCEL_AURA` (`0x026B`, C→S)

- Native `Spell_C_CancelActiveSpell`, `0x00802F80..0x008034F6`, has a sender
  branch at `0x00803488..0x008034F6` that constructs opcode `0x026B`, writes a
  full u64 GUID through helper `0x0047B100`, writes a u32 spell identifier
  through `0x0047B0A0`, then sends at `0x008034E0`. Local cleanup follows and
  the function returns at `0x008034F6` without further `0x026B` body writes.
  Native sender/body path is complete; server receive/EOF remain separate.
- AzerothCore `WorldSession::HandlePetCancelAuraOpcode`,
  `Handlers/SpellHandler.cpp:602–606`, reads `ObjectGuid` then `uint32 spellId`.
  Subsequent spell/pet checks are application policy.
- Pinned wowm `world/pet/cmsg_pet_cancel_aura.wowm:1–6` declares `Guid` then
  `Spell`; generated shared codec reads raw u64 + u32 and requires 12 bytes.
  No standalone wowm `test` case is attached.
- Contract: full little-endian u64 GUID plus raw little-endian u32 spell ID,
  exactly 12 bytes. Fixtures `S049-026B-CS-PET-CANCEL-AURA-ZERO-READ`, `S049-026B-CS-PET-CANCEL-AURA-RAW-READ`, and `S049-026B-CS-PET-CANCEL-AURA-MAX-READ`; test
  `pet_cancel_aura_matches_native_guid_and_spell_layout` checks exact bytes,
  all strict prefixes, and trailing-byte rejection.

## `CMSG_PET_STOP_ATTACK` (`0x02EA`, C→S)

- Native `CGPetInfo__PetClearTarget`, `0x005D4650..0x005D46EA`, conditionally
  constructs opcode `0x02EA`, writes the current pet's full u64 GUID through
  helper `0x0047B100` at `0x005D46A5..0x005D46AA`, and sends at `0x005D46B6`.
  It clears local state, then returns at `0x005D46EA` with no further body
  writes. Native sender/body path is complete; server receive/EOF remain
  separate.
- AzerothCore `WorldPackets::Pet::PetStopAttack::Read`,
  `Server/Packets/PetPackets.cpp:30–33`, reads `PetGUID`; `ObjectGuid.cpp:76–80`
  reads raw u64. Handler authorization/ownership checks are application policy.
- Pinned wowm `world/pet/cmsg_pet_stop_attack.wowm:1–5` declares one `Guid`;
  generated shared codec uses full 8-byte Guid. No standalone wowm `test` case
  is attached.
- Contract: one full little-endian u64 GUID, exactly eight bytes. Fixtures
  `S049-02EA-CS-PET-STOP-ATTACK-ZERO-READ`, `S049-02EA-CS-PET-STOP-ATTACK-GUID-READ`, and `S049-02EA-CS-PET-STOP-ATTACK-MAX-READ`; test
  `pet_stop_attack_matches_native_full_guid_literal` checks exact bytes, all
  strict prefixes, and trailing-byte rejection.

## `CMSG_PET_ABANDON` (`0x0176`, C→S)

- Native `CGPetInfo__PetAbandon`, `0x005D4900..0x005D49F5`, constructs
  opcode `0x0176`, writes current pet's full u64 GUID through helper
  `0x0047B100` at `0x005D494B..0x005D4950`, and sends at `0x005D4959`. It may
  then send a separate `MSG_LIST_STABLED_PETS` (`0x026F`) packet; both paths
  converge on return at `0x005D49F5` without further `0x0176` body writes.
  Native sender/body path is complete; no server receive/EOF claim.
- AzerothCore `WorldPackets::Pet::PetAbandon::Read`,
  `Server/Packets/PetPackets.cpp:25–28`, reads `PetGUID`; `ObjectGuid.cpp:76–80`
  reads raw u64. Handler policy does not alter body layout.
- Pinned wowm `world/pet/cmsg_pet_abandon.wowm:1–5` declares one `Guid`; generated
  shared codec uses full 8-byte Guid. No standalone wowm `test` case is attached.
- Contract: one full little-endian u64 GUID, exactly eight bytes. Fixtures
  `S049-0176-CS-PET-ABANDON-ZERO-READ`, `S049-0176-CS-PET-ABANDON-GUID-READ`, and `S049-0176-CS-PET-ABANDON-MAX-READ`; test
  `pet_abandon_matches_native_full_guid_literal` checks exact bytes, all strict
  prefixes and trailing-byte rejection.

## `SMSG_PET_ACTION_SOUND` (`0x0324`, S→C)

- Native initialization at `0x0074272C..0x0074274C` registers `0x0324` to
  `OnUnitPetActionSound` (`0x00716B90..0x00716BFE`). The handler reads an
  eight-byte value through `0x0047B400` at `0x00716BA0`, then a four-byte value
  through `0x0047B3C0` at `0x00716BAB`; both readers bounds-check and advance
  the datastore by their widths. It uses the values for a local lookup and
  branches on the raw second word. Every path returns handled at `0x00716BE9`
  or `0x00716BFE`; no later datastore reads occur. This traces native
  registration, direction, and complete body-read path, but not EOF policy.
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
  12 bytes. Fixtures `S049-0324-SC-PET-ACTION-SOUND-SPECIAL-READ`, `S049-0324-SC-PET-ACTION-SOUND-ATTACK-READ`, and `S049-0324-SC-PET-ACTION-SOUND-RAW-READ`; test
  `pet_action_sound_matches_independent_full_guid_and_reason_literals` checks
  exact bytes, every strict prefix and trailing-byte rejection.

## `SMSG_PET_DISMISS_SOUND` (`0x0325`, S→C)

- Native initialization block `0x0074272C..0x0074274C` registers opcode
  `0x0324` with handler `0x00716B90`, then opcode `0x0325` with handler
  `0x00716C00`, through registration routine `0x006B0B80`. Reviewed instructions
  in `0x00716C00..0x00716CC0` read one u32 through `0x0047B3C0` at `0x00716C10`,
  then three binary32 words through `0x0047B440` at `0x00716C23`, `0x00716C31`,
  and `0x00716C3C`; code then uses the position. This records direct registration
  and field-read observations. Full reader/control-flow trace follows lookup
  branches through handled return `0x00716CC0`; there are no further datastore
  reads. EOF and trailing-byte behavior remain untraced.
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
  bytes. Fixtures `S049-0325-SC-PET-DISMISS-SOUND-ZERO-READ`, `S049-0325-SC-PET-DISMISS-SOUND-FLOAT-BITS-READ`, and `S049-0325-SC-PET-DISMISS-SOUND-MAXIMUM-READ`; test
  `pet_dismiss_sound_preserves_exact_position_float_words` checks exact bytes,
  every strict prefix, NaN payload/signed zero, and trailing-byte rejection.

## `SMSG_PET_LEARNED_SPELL` / `SMSG_PET_UNLEARNED_SPELL` (`0x0499` / `0x049A`, S→C)

- Native registration at `0x005D6DDE` and `0x005D6DEE` maps `0x0499` and
  `0x049A` to shared `CGPetInfo__OnPetSpellChanges`
  (`0x005D4C30..0x005D4D9A`). The opcode branches each call
  `CDataStore::Get(u32)` helper `0x0047B3C0` once: unlearned at `0x005D4C59`,
  learned at `0x005D4CF3`. Both then complete local spell-name/event handling
  and return handled at `0x005D4D9A` without more datastore reads; other opcode
  values return unhandled before reading. Native body/direction path is
  complete; EOF policy remains untraced.
- AzerothCore `PetLearnedSpell::Write` and `PetUnlearnedSpell::Write`,
  `Server/Packets/PetPackets.cpp:42–52`, each write one `uint32`; packet
  constructors at `PetPackets.h:72–84` reserve four bytes.
- Pinned wowm `world/spell/smsg_pet_learned_spell.wowm:1–5` and
  `smsg_pet_unlearned_spell.wowm:1–5` are build-3.3.5 declarations with one
  `Spell` u32 each and no attached `test` cases. Generated Wrath codecs keep
  each spell as u32 and require body size four.
- Contract: one raw little-endian u32 per message; spell-catalog membership is
  not codec validation. Fixtures
  `S049-0499-SC-PET-LEARNED-SPELL-ZERO-READ`,
  `S049-0499-SC-PET-LEARNED-SPELL-RAW-READ`,
  `S049-0499-SC-PET-LEARNED-SPELL-MAX-READ`,
  `S049-049A-SC-PET-UNLEARNED-SPELL-ZERO-READ`,
  `S049-049A-SC-PET-UNLEARNED-SPELL-RAW-READ`, and
  `S049-049A-SC-PET-UNLEARNED-SPELL-MAX-READ`; tests
  `pet_learned_spell_preserves_raw_u32_body` and
  `pet_unlearned_spell_preserves_raw_u32_body` cover exact bytes, all strict
  prefixes, and trailing-byte rejection.

## `SMSG_PET_BROKEN` (`0x02AF`, S→C)

- Target: unmodified build-12340 client SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Source pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
  AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native registration at `0x005D6E21` maps `0x02AF` to
  `CGPetInfo__OnPetBroken` (`0x005D3120..0x005D3133`). The complete handler
  pushes local event `0x1C4`, calls `0x005216F0` to display the pet-broken error,
  and returns handled at `0x005D3132` without datastore reads. wowdecomp
  reconstructs the same active error handler. This establishes a valid empty
  body; native EOF/trailing-byte behavior remains untraced.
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
- Native and wowdecomp handlers perform the message-specific error action
  without body fields; wowm corroborates the empty body. This is ordinary
  empty-body codec support, not a catalog-only disposition or evidence exception.
  AzerothCore has no sender/body writer. Native EOF and trailing-byte behavior
  remain untraced; strict suffix rejection is local complete-body API policy.
- Fixture `S049-02AF-SC-SMSG-PET-BROKEN-EMPTY-READ`; integration test
  `pet_broken_matches_independent_empty_body_literal`. Fixture is a synthetic
  independent empty byte literal, not a capture.

## `SMSG_PET_SPELLS` (`0x0179`, S→C)

- Native registration at `0x005D6DCE` maps `0x0179` to
  `CGPetInfo__OnPetSpells` (`0x005D6B90..0x005D6D8F`). It reads a full u64
  GUID. If both words are zero, it skips the remaining body, performs local
  removal handling, and returns handled at `0x005D6D87`. Otherwise it reads a
  u16 family, u32 duration, one four-octet state word, ten u32 action-bar words,
  a u8 spell count plus that many u32 spell words, then a u8 cooldown count
  plus that many `(u32, u16, u32, u32)` records. Both loops finish before local
  state handling; all nonzero-GUID paths return handled at `0x005D6D87` with no
  further datastore reads. Helper implementations confirm the u8/u16/u32/u64
  widths: `0x0047B340`, `0x0047B380`, `0x0047B3C0`, and `0x0047B400`.
  Native direction/body/return path is traced; EOF and trailing-byte behavior
  remain untraced.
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
- Independent fixture IDs `S049-0179-SC-PET-SPELLS-REMOVE-ZERO-READ` and
  `S049-0179-SC-PET-SPELLS-ACTIVE-RAW-ARRAYS-READ`; public regression
  `pet_spells_zero_guid_removes_action_bar` and
  `pet_spells_active_layout_matches_native_counted_arrays` check exact
  bytes/length, both branches, count arrays, strict prefixes, infeasible counts,
  trailing data, and constructor invariants. Existing arbitrary-input
  test `arbitrary_pet_message_bodies_do_not_panic` now includes this decoder.
  No server-emission, capture, or native EOF claim.
