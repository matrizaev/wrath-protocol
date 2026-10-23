# SPEC-049 native and source review

Owner: [SPEC-049](../../specs/implemented/SPEC-049-pets-and-stables.md).

SPEC-049 covers 37 build-12340 world opcode slots and 38 directions. Review
closed 33 codec directions across 32 slots; five directions are bounded,
reviewed catalog-only dispositions. `MSG_LIST_STABLED_PETS` owns separate
client-to-server and server-to-client contracts. This dossier and the owner
spec control; provisional SPEC-071 delivery labels do not limit canonical
coverage.

## Pinned evidence and limits

- Native: build-12340 PE SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; `.text`
  SHA-256 `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
  Reusable artifacts are under `.upstream/native-12340/`; no new image or
  disassembly was acquired.
- Native query generator: `.upstream/native-12340/cache-spec-049-evidence.py`.
  It reproduces 148 reports (37 values × numeric/name searches × focused/all
  literal modes). `(cd .upstream/native-12340 && sha256sum -c spec-049/SHA256SUMS)`
  passed after regeneration. All-literal inventories contain 2,332 address
  hits per numeric/name scan (4,664 duplicated rows); each exact listing stays
  in the ignored query cache. Literal values are leads, not wire proof.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

Native disassembly and reconstructed wowdecomp identify static sender/receiver
paths, not captures. No execution, packet boundaries, server output, or native
EOF/trailing-byte policy is claimed. Complete-body codecs reject suffixes as
local API policy. ACore behavior is corroboration, never a source of native
validity limits or gameplay rules. Raw scalar values remain representable except where native wire shape itself
selects a strict primitive such as boolean. Stable-list names additionally use a
no codec-local length cap; native full-buffer `GetString` behavior is documented below.

## Direction contracts and source comparison

`Guid` means full little-endian u64 unless explicitly marked packed. `CString`
means bytes through NUL, without UTF-8 validation. Raw selectors branch on the
native condition; values are not narrowed to known enums.

Pinned source paths are relative to `.upstream/`. wow_messages declarations are
under `wow_messages/wow_message_parser/wowm/world/`: `queries/{cmsg_pet_name_query,smsg_pet_name_query_response}.wowm`;
`pet/{cmsg_pet_abandon,cmsg_pet_action,cmsg_pet_cancel_aura,cmsg_pet_rename,cmsg_pet_set_action,cmsg_pet_spell_autocast,cmsg_pet_stop_attack,cmsg_pet_unlearn,cmsg_request_pet_info,cmsg_stable_pet,cmsg_stable_swap_pet,cmsg_unstable_pet,msg_list_stabled_pets_client,msg_list_stabled_pets_server,smsg_pet_action_feedback,smsg_pet_action_sound,smsg_pet_broken,smsg_pet_dismiss_sound,smsg_pet_guids,smsg_pet_mode,smsg_pet_name_invalid,smsg_pet_spells,smsg_pet_tame_failure,smsg_pet_unlearn_confirm,smsg_pet_update_combo_points,smsg_stable_result}.wowm`; and `spell/{cmsg_pet_learn_talent,smsg_pet_learned_spell,smsg_pet_unlearned_spell}.wowm`. No wowm declaration exists for `0x001C`, `0x001D`, `0x0274`, `0x0475`, or `0x047B`; `0x02F0/0x02F1` do have declarations, but native review does not admit their proposed bodies.

AzerothCore comparisons use pinned `azerothcore-wotlk/src/server/game/Handlers/PetHandler.cpp`, `Handlers/NPCHandler.cpp`, `Server/Packets/PetPackets.{h,cpp}`, `Entities/Unit/Unit.cpp`, `Entities/Player/Player.cpp`, and `Server/Protocol/Opcodes.{h,cpp}` for `Handle_NULL`/catalog dispositions; each row gives relevant functions/line ranges where available. wowdecomp path/function locators are the exact reviewed native correspondence in each row: chiefly `wowdecomp/WoW/Source/Ui/PetInfo.cpp`, `Ui/StableInfo.cpp`, `Ui/StableInfo_Scripts.cpp`, `Ui/TalentInfo_Scripts.cpp`, `Game/GameClient/PetNameCache.cpp`, `DB/DBClient/DBCacheInstances.cpp`, and `Magic/MagicClient/Spell_C.cpp`. These reconstructed files guide navigation; native instruction traces, not their symbols alone, establish native layout.

| Opcode | Direction | Frozen body | Native evidence | AzerothCore / wow_messages / wowdecomp comparison |
| --- | --- | --- | --- | --- |
| `0x001C` CMSG_PETGODMODE | C→S | Reviewed catalog-only; no body codec or empty-body claim. | No native sender, registration, or handler-map row; numeric literal hits are unrelated immediates. | ACore `Handle_NULL`/`STATUS_NEVER`; wowm absent; no wowdecomp sender. See bounded hit review below. |
| `0x001D` SMSG_PETGODMODE | S→C | One raw u8. | `OnPlayerEvent` route `0x006E2E90..0x006E418F` selects `0x006E2F00`; helper `0x00401140` calls u8 reader `0x0047B340`; zero/nonzero branch consumes no other field. | ACore catalog only and wowm absent; no layout agreement claimed. Raw-octet codec/fixtures are canonical SPEC-049. |
| `0x0052` CMSG_PET_NAME_QUERY | C→S | u32 pet number, full u64 GUID; 12 bytes. | Initialized pet-name cache sender `DBCache__PetNameCache__SendSingleQuery` (`0x00668FB0..0x00669056`) writes both fields and sends. | ACore `PetHandler.cpp:595–605`; wowm `world/queries/cmsg_pet_name_query.wowm`; generated Wrath codec agree. |
| `0x0053` SMSG_PET_NAME_QUERY_RESPONSE | S→C | u32 pet number, CString, u32 timestamp, raw u8 selector, five CStrings iff selector != 0. | Registered `ReceivePetName` (`0x006352C0..0x00635389`) reads both branches through handled return. | ACore `PetHandler.cpp:608–651` and wowm agree on widths/condition; local codec retains raw bytes and unknown nonzero selectors. |
| `0x0173` SMSG_PET_TAME_FAILURE | S→C | One raw u8 reason. | Registration at `0x008101AA..0x008101B4`; handler `0x00802090` calls u8 reader `0x0047B340`, then `Spell_C_PetTameFailure` at `0x00800390`. | ACore `Unit::SendTameFailure`, `Unit.cpp:15978–15983`, writes u8; wowm u8 reason; wowdecomp `Spell_C.cpp:4707–4710, 5016–5020`. |
| `0x0174` CMSG_PET_SET_ACTION | C→S | full u64 GUID + one u32 position/data pair, optionally one additional pair; 16 or 24 bytes only. | `CGPetInfo__SetAction` (`0x005D5AD0..0x005D5D19`) and `SetAutocast` (`0x005D5D20..0x005D5E0F`) send both observed shapes. | ACore `PetHandler.cpp:675–704` selects one/two pairs by length; wowm optional pair agrees. |
| `0x0175` CMSG_PET_ACTION | C→S | full u64 pet GUID, raw u32 packed action word, full u64 target GUID; 20 bytes. | `CGPetInfo__SendPetAction` (`0x005D4210..0x005D45F0`) and dismiss/spell senders write same order. The 8 immediate hits are classified in SPEC-071 pet review. | ACore `PetHandler.cpp:57–65`, wowm `cmsg_pet_action.wowm`, and wowdecomp agree. `PetAction` preserves full word and exposes low-24/high-8 views only. |
| `0x0176` CMSG_PET_ABANDON | C→S | full u64 pet GUID; 8 bytes. | `CGPetInfo__PetAbandon` sends GUID; subsequent `0x026F` list request is a distinct packet. | ACore typed reader and wowm agree. |
| `0x0177` CMSG_PET_RENAME | C→S | full u64 GUID, CString, raw u8 selector, five CStrings iff nonzero. | `CGPetInfo__PetRename` (`0x005D4A00..0x005D4AC7`) traces both branches through send/return. | ACore `PetHandler.cpp:819–909` agrees; wowm omits five-string tail. See `ORACLE-049-PET-RENAME-DECLINED-TAIL`. |
| `0x0178` SMSG_PET_NAME_INVALID | S→C | raw u32 reason, CString, raw u8 selector, five CStrings iff nonzero. | Native `OnPlayerEvent` route selects reader `0x006E2FB1`; zero and nonzero selector paths return handled after their defined reads. | ACore writer and wowm agree on field shape; local codec preserves raw reason, marker and strings. |
| `0x0179` SMSG_PET_SPELLS | S→C | full u64 GUID; zero GUID is 8-byte removal. Nonzero GUID adds u16 family, u32 duration, u8 react, u8 command, u16 flags, 10 u32 action words, u8-counted u32 spells, then u8-counted 14-byte cooldowns. | `CGPetInfo__OnPetSpells` (`0x005D6B90..0x005D6D8F`) selects zero/nonzero by GUID and reads both count-delimited arrays. | ACore `Player.cpp:9748–9818` agrees; wowm 3.3.5 layout agrees. Counts checked against remaining bytes before allocation; no arbitrary cap. |
| `0x017A` SMSG_PET_MODE | S→C | full u64 GUID + four raw u8 state fields; 12 bytes. | Native registered reader consumes GUID and state word on both branches, then returns handled. | wowm splits state word into octets; no matching ACore sender found. |
| `0x026B` CMSG_PET_CANCEL_AURA | C→S | full u64 GUID + raw u32 spell ID; 12 bytes. | `Spell_C_CancelAura` sends this pair on non-player-unit branch. | ACore reader and wowm agree. |
| `0x026F` MSG_LIST_STABLED_PETS | C→S | full stable-master GUID; 8 bytes. | Native stable-list request sender writes opcode and GUID only. | ACore `HandleListStabledPetsOpcode` reads GUID; wowm client declaration agrees; wowdecomp `PetInfo.cpp`/`StableInfo_Scripts.cpp` confirms sender. |
| `0x026F` MSG_LIST_STABLED_PETS | S→C | full NPC GUID, u8 record count, u8 stable-slot count; each record is three u32 words, unbounded CString within body, raw u8 state. Native `GetString` copies at most 80 bytes and skips one further byte without NUL validation on full-buffer path; no codec-local name cap. Native-safe state rule: at most five records with state bit `0x02` set, and no later record after the fifth; state-clear rows do not advance the native array index. | `CGStableInfo__InitializeGame` (`0x005A1ED0..0x005A1EE1`) registers opcode `0x026F` to `Packet_MSG_LIST_STABLED_PETS` (`0x005A11A0..0x005A132D`). Receiver writes each row into `m_pets[i + 1]` before checking state. The native six-entry array reserves index 0; state-bit branch and loop-counter rollback determine the conditional bound. `GetString` receives capacity `0x50`; feasibility uses min 14 bytes/record. | ACore `SendStablePet`, `NPCHandler.cpp:355–415`, agrees on row fields/order and emits current pet before stabled pets; its four-slot gameplay maximum is not copied as codec validity. wowm inserts non-native `loyalty:u32`, reads/writes all u8 rows without native-array validation, and has no name cap; see ORACLE-049 corrections. |
| `0x0270` CMSG_STABLE_PET | C→S | full stable-master GUID; exactly 8 bytes. | `Script_StablePet` (`0x005A19C0..0x005A1AB5`) and empty-slot `Script_ClickStablePet` branch send only GUID. | ACore `HandleStablePet`, `NPCHandler.cpp:425–430`, and wowm GUID-only declaration agree. No optional pet-number form. |
| `0x0271` CMSG_UNSTABLE_PET | C→S | full stable-master GUID + raw u32 pet number; 12 bytes. | `Script_UnstablePet` and `Script_ClickStablePet` write GUID and selected pet number before send. | ACore `NPCHandler.cpp:495–505` reader and wowm agree. |
| `0x0272` CMSG_BUY_STABLE_SLOT | C→S | full stable-master GUID; 8 bytes. | `Script_BuyStableSlot` writes GUID only. | ACore `NPCHandler.cpp:609–625` reader and wowm agree. |
| `0x0273` SMSG_STABLE_RESULT | S→C | one raw u8 result. | Registered `Packet_SMSG_STABLE_RESULT` (`0x005A17F0`) reads one octet and dispatches local result handling. | ACore `SendStableResult`, `NPCHandler.cpp:418–422`, writes u8; wowm result selector is u8. |
| `0x0274` CMSG_STABLE_REVIVE_PET | C→S | Reviewed catalog-only; no body codec or empty-body claim. | No native sender/body route in reviewed candidate searches. | ACore stub logs unsupported and does not establish body (`NPCHandler.cpp:641–644`); wowm absent. |
| `0x0275` CMSG_STABLE_SWAP_PET | C→S | full stable-master GUID + raw u32 pet number; 12 bytes. | `Script_ClickStablePet` writes opcode `0x0275`, GUID and pet number before send. | ACore `NPCHandler.cpp:648–663` reader and wowm agree. |
| `0x0279` CMSG_REQUEST_PET_INFO | C→S | empty body. | `CGPetInfo__EnterWorld` sends opcode only on its nonzero-pet branch and returns without further writes. | ACore typed reader and wowm/generated codec are empty; see SPEC-071 pet review. |
| `0x02AF` SMSG_PET_BROKEN | S→C | empty body. | Active native/wowdecomp handler displays pet-broken error without reading body fields. | wowm declares empty body; no ACore sender found. EOF remains untraced. |
| `0x02C6` SMSG_PET_ACTION_FEEDBACK | S→C | raw feedback u8; append raw u32 spell ID iff feedback is 2 or 3. | `CGPetInfo__OnPetActionFeedback` (`0x005D4DA0..0x005D4EAB`) reads conditional u32 for exactly 2/3; other paths return without it. | wowdecomp agrees. Located ACore writer exercises value 1 only; wowm one-u8 declaration misses branches. See `ORACLE-049-PET-ACTION-FEEDBACK-TAIL`. |
| `0x02EA` CMSG_PET_STOP_ATTACK | C→S | full u64 pet GUID; 8 bytes. | Native pet-clear-target sender writes GUID and sends. | ACore reader and wowm agree. |
| `0x02F0` CMSG_PET_UNLEARN | C→S | Reviewed catalog-only; wowm's declared body is not admitted as native contract. | No native sender/handler route. Five raw hits: four stack-allocation immediates (`0x004D63B3`, `0x00619583`, `0x006D3F13`, `0x00728143`) and one `M2Initialize` resource immediate (`0x0081C720`); no send. | ACore `STATUS_NEVER/Handle_NULL` (`Opcodes.cpp:883`); wowm declares GUID; no wowdecomp sender. |
| `0x02F1` SMSG_PET_UNLEARN_CONFIRM | S→C | Reviewed catalog-only; no body codec or empty-body claim. | No native registration or sender. Sole literal hit `0x00755482` is a `CGUnit_C__ShowBloodSpurt` argument, not packet routing. | ACore has no sender (`STATUS_NEVER`); wowm declares GUID + u32 cost; no wowdecomp handler. |
| `0x02F3` CMSG_PET_SPELL_AUTOCAST | C→S | full u64 GUID, u32 spell, bool u8 (0 or 1); 13 bytes. | `CGPetInfo__SetSpellAutocast` writes all fields and sends. | ACore reader and wowm agree. Invalid bool octets are typed decode errors, not propagated dependency panics. |
| `0x0324` SMSG_PET_ACTION_SOUND | S→C | full u64 GUID + raw u32 reason; 12 bytes. | Registered native reader consumes both fields through handled return. | ACore writer and wowm widths agree; wowm's named values do not narrow codec. |
| `0x0325` SMSG_PET_DISMISS_SOUND | S→C | u32 sound ID + three lossless binary32 words; 16 bytes. | Registered native reader consumes 4 + 12 bytes. | ACore sender and wowm/generated layout agree. |
| `0x0475` SMSG_PET_RENAMEABLE | S→C | empty body. | Active native handler signals renameable event without body reads. | wowdecomp corroborates action; no ACore sender or wowm declaration. EOF untraced. |
| `0x047A` CMSG_PET_LEARN_TALENT | C→S | full u64 pet GUID + raw u32 talent ID + raw u32 requested rank; 16 bytes. | `Script_LearnTalent` (`0x005C80E0`) pet branch writes all three fields and sends. | ACore `HandlePetLearnTalent`, `PetHandler.cpp:1107–1116`, and wowm agree. |
| `0x047B` CMSG_PET_UNLEARN_TALENTS | C→S | Reviewed catalog-only; no body codec or empty-body claim. | No native sender/handler route. Both literal hits (`0x007093FC`, `0x007F4189`) are `__LINE__` arguments to `ClntObjMgrObjectPtr`, not opcodes. | ACore `STATUS_NEVER/Handle_NULL`; wowm absent. |
| `0x048D` CMSG_DISMISS_CRITTER | C→S | full u64 critter GUID; 8 bytes. | `Spell_C_CancelAura` branch at `0x0080303D..0x0080306B` writes `0x048D`, GUID through 64-bit writer, finalizes, sends; native direct sender. | ACore `DismissCritter::Read` reads `ObjectGuid`; wowm declares `Guid`; wowdecomp Spell_C.cpp agrees. Other literal `0x0058C9A2` is unrelated quest-background argument. |
| `0x0492` SMSG_PET_UPDATE_COMBO_POINTS | S→C | two packed GUIDs + raw u8 points; 3–19 bytes depending GUID masks. | Registered receiver `0x005D36A0` calls packed-GUID reader `0x0076DC20` twice, then u8 reader `0x0047B340`. | ACore `Unit.cpp:13306–13309` writes both `GetPackGUID()` values plus u8; wowm `PackedGuid`; wowdecomp SmartGUID reads. |
| `0x0499` SMSG_PET_LEARNED_SPELL | S→C | one raw u32 spell word. | Native shared registered handler reads u32 then completes local handling. | ACore writer and wowm agree. |
| `0x049A` SMSG_PET_UNLEARNED_SPELL | S→C | one raw u32 spell word. | Native shared registered handler reads u32 then completes local handling. | ACore writer and wowm agree. |
| `0x04AA` SMSG_PET_GUIDS | S→C | u32 count + exactly count full u64 GUIDs. | `CGPetInfo__OnPetGUIDs` (`0x005D6550..0x005D65BE`) reads u32 count and loops full GUID reader. | wowm 3.3.5 agrees; ACore has no sender. Count feasibility is checked before allocation; no arbitrary codec cap. |

## Catalog-only and misleading-literal review

The catalog-only set is exactly `0x001C`, `0x0274`, `0x02F0`, `0x02F1`, and
`0x047B`. These are not zero-byte contracts. `0x001C`, `0x0274`, and `0x047B`
retain prior bounded review in `docs/evidence/spec-071-catalog-reference-triage.md`;
this review rechecked numeric/name inventories. For `0x001C`, there are 1,926
numeric hits: 1,528 arithmetic immediates, 141 other immediates, 99 compares,
97 pushes, 57 moves, three `ba` byte-register forms, and one `bb` byte-register
form in the cached disassembler's instruction classes. Direct handler-registration and
handler-map searches return zero. Function-wide send correlation yields 57
candidate send sites because `0x1C` is common in stack adjustment, return-size,
array offset, and local enum/immediate code. The only pet/spell-context cases
include `Spell_C_CancelAura` local-state comparisons (`0x00802FE0`,
`0x008033B2`) and a `SendCast` call that passes `0x1C` to local
`Spell_C_SpellFailed` (`0x0080B26C`); none constructs opcode `0x001C`. The
remaining 1,926 address hits stay enumerated in the checksum-verified raw report;
that inventory is exhaustive search output, not a claim that every generic
immediate has independent semantic meaning. No additional sender candidate was
accepted.

`0x0274` has eight literal hits, all accounted for in
`0274-CMSG_STABLE_REVIVE_PET-numeric-all-literals.txt`: assertion/diagnostic
arguments, a FrameScript event ID (`0x005127EF`), local talent-array offsets
(`0x005C71DA`, `0x005C7271`, `0x005C9661`), and game-error value (`0x00753DB4`).
No sender or registration was found. The 02F0/02F1/047B false positives and all
remaining opcode hit lists are retained verbatim in the query cache; exact
positive native endpoints are the ones listed above, not isolated literal
matches.

## Contract corrections and fixture evidence

- `StabledPet` is pet number u32, creature entry u32, level u32, CString, raw
  flags u8. Native parser and ACore writer agree. Native `CGStableInfo__OnStableList`
  (`0x005A11A0..0x005A132D`) invokes `CDataStore::GetString` (`0x0047B480`)
  at `0x005A127B..0x005A1284` with destination `0x00C0F4EC` and capacity
  `0x50`; `StableInfo.h::StablePetInfo::m_name` is `char[80]` (wowdecomp
  `WoW/Source/Ui/StableInfo.h:10–16`). The helper copies up to its supplied
  capacity and stops early on NUL (`0x0047B480..0x0047B55D`). When all 80 bytes
  are copied without NUL, instructions `0x0047B53E..0x0047B554` advance the
  datastore cursor by one extra byte without checking its value. The handler
  then reads the state octet (`0x005A1289..0x005A1290`) and continues; no
  downstream rejection of the full-buffer case was established. A canonical
  CString with 80 content bytes plus NUL therefore reaches state parsing: the
  helper copies all 80 content bytes and advances over NUL without validating
  it. The codec imposes no local name-length cap; its CString scan is bounded by
  the supplied body and required following fields. For content longer than 80,
  native helper cursor behavior is not CString-equivalent, and no native
  rejection or EOF policy is claimed. ACore's `SendStablePet` writes all string
  bytes plus NUL through `ByteBuffer::operator<<(std::string_view)` with no cap.
  wow_messages' declaration is CString; generated `StabledPet::read` uses the
  shared 256-byte `read_c_string_to_vec` limit and then reads loyalty, a separate
  non-native field. Neither is evidence for a native length cap.
  wowm's extra `loyalty:u32` is not native; see
  `ORACLE-049-STABLED-PET-LOYALTY` and `ORACLE-049-STABLED-PET-NAME-CAPACITY`.
- `CMSG_STABLE_PET` (`0x0270`) is GUID-only in both native sender paths,
  AzerothCore and wowm. The 12-byte sender in `Script_ClickStablePet` is
  `CMSG_STABLE_SWAP_PET` (`0x0275`) or `CMSG_UNSTABLE_PET` (`0x0271`), each
  GUID + u32 pet number. No 12-byte `0x0270` form is admitted.
- Pet action preserves all u32 bits; low-24/high-8 accessors are non-validating
  views, not gameplay checks.
- `SMSG_PET_ACTION_FEEDBACK` requires a u32 tail only for selector values 2/3;
  unknown selectors remain one-byte values.
- `SMSG_PET_SPELLS` and `SMSG_PET_GUIDS` validate count feasibility before
  allocation/iteration. Stable-list count is native u8 and each minimum record
  is 14 bytes. Native `m_pets[6]` is based at `0x00C0F480`, has `0x60`-byte
  records, and is followed by `m_stableMaster` at `0x00C0F6C0`. In
  `Packet_MSG_LIST_STABLED_PETS`, instructions `0x005A1210..0x005A1226` load the
  two count bytes into `m_numPets`/`m_numSlots`; `0x005A123E..0x005A125C`
  initializes record pointers at `m_pets[1]` and loop index zero. Each row reads
  three u32s (`0x005A1260..0x005A127A`), bounded CString
  (`0x005A127B..0x005A1288`), then state (`0x005A1289..0x005A1295`).
  `testb $0x02` at `0x005A1298..0x005A129C` chooses the storage behavior. If set,
  `i` and the pointer advance by one 0x60-byte record at
  `0x005A12FA..0x005A130C`; if clear, the row is copied to `m_pets[0]`,
  `m_numPets` and `i` are decremented at `0x005A12D8..0x005A12DE`, and common
  increment logic at `0x005A12FA..0x005A12FD` cancels the `i` decrement, so the
  next row overwrites the same temporary array entry. After `j` rows, loop index
  equals state-bit-set rows and `m_numPets` equals original count minus
  state-clear rows, so `i < m_numPets` is equivalent to `j < original_count`;
  every counted row is processed. Because the write occurs before this branch,
  a record after five state-bit-set rows addresses `m_pets[6]`
  (the next global begins at `0x00C0F6C0`) even if that next row is state-clear.
  Therefore the exact memory-safe rule is no more than five state-bit-set rows,
  with the fifth final. This is not a total count cap: up to the full u8 count is
  handled without this overrun when the bit remains clear; every other state bit
  is retained. AzerothCore's `MAX_PET_STABLES = 4` and its emitted server
  patterns are gameplay/source evidence, not limits imposed by this codec.

`wow_messages` comparison: `world/pet/msg_list_stabled_pets_server.wowm`
uses a u8 count and `StabledPet[amount_of_pets]`, but inserts loyalty u32.
Generated `world/shared/msg_list_stabled_pets_server_vanilla_tbc_wrath.rs`
`read_inner` accepts declared body sizes 10 through 69,898, reserves directly
from the u8 count with `Vec::with_capacity`, then loops records without native
state/storage validation. `stabled_pet_vanilla_tbc_wrath.rs::read` parses its
CString through shared `util/functions/base.rs::read_c_string_to_vec` (a generic
256-content-byte loop), validates UTF-8, and reads loyalty; its writer emits the
extra loyalty word. These generated count/string/UTF-8 policies and the source
loyalty word do not supersede native behavior. No matching feature-specific
wow_messages test case was found. Wireshark's generated parser likewise loops
the count and includes loyalty. ACore's `SendStablePet` writes current state 1
first, then stabled state 2 rows, patches count, and uses its configured four
stable slots; no matching ACore packet test was found. Codec accepts native-safe
state-conditioned forms without copying that application cap.

`tests/fixtures/spec_049/README.md` indexes 94 synthetic independent body
fixtures; these are not packet captures. `tests/spec_049.rs` has 37 public
integration tests, including stable request suffix and stable-result empty-prefix
boundaries, exact stable-array maximum/overflow cases, the
state-clear reuse branch, the 255-count safe-state boundary, the native
full-buffer 80-byte name case (`S049-026F-SC-NAME-80-CONTENT-READ`), every strict
prefix of representative fixed and conditional bodies, suffix rejection,
malformed bool/count cases, exact
writes, packed-GUID cases, and arbitrary-input no-panic/property coverage.
Fuzz-target
infrastructure is not available; property tests do not establish fuzz assurance.

## Local verification record

Final local verification passed: `cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features` (including doctests and architecture tests),
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`, and `make check`.
Hosted CI, captures, and fuzz execution are not claimed.
