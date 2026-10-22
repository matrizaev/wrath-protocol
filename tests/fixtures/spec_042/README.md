# SPEC-042 group/raid fixtures

Independent synthetic body bytes for reviewed SPEC-042 contracts; not packet
captures. Target: unmodified WoW 3.3.5a build 12340. Fixtures contain no frame
headers. Native/source evidence and disagreement notes are in
[`docs/evidence/spec-042-review.md`](../../../docs/evidence/spec-042-review.md).
Public codec tests enter through [`tests/spec_042.rs`](../../spec_042.rs) and live in `tests/spec_042_suite/`.

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S042-006E-CS-NAME-RAW-WORD` | `group-invite-name-flags.hex` | 10 | `CMSG_GROUP_INVITE`, C→S, `0x006E` | Native sender and AC reader establish NUL-terminated raw name plus opaque `u32`; literal preserves high bits in `0xA1B2C3D4`. Synthetic, not capture. |
| `S042-006F-SC-ZERO-DUNGEONS` | `group-invite-response-zero.hex` | 14 | `SMSG_GROUP_INVITE`, S→C, `0x006F` | Independent zero-count branch; status zero, fixed fields, empty counted list, trailing word. |
| `S042-006F-SC-MULTIPLE-DUNGEONS` | `group-invite-response-multiple.hex` | 20 | `SMSG_GROUP_INVITE`, S→C, `0x006F` | Independent positive-count branch with two little-endian `u32` entries; non-UTF-8 name and unassigned nonzero status preserved. |
| `S042-0071-SC-NAME-RAW` | `group-cancel-name.hex` | 3 | `SMSG_GROUP_CANCEL`, S→C, `0x0071` | Native receiver reads one terminated byte string into a 48-byte local buffer; literal preserves non-UTF-8 byte `0x80`. Synthetic, not capture. |
| `S042-0072-CS-ROLES-U32` | `group-accept-roles-u32.hex` | 4 | `CMSG_GROUP_ACCEPT`, C→S, `0x0072` | Native sender and AC reader establish one raw roles `u32`; bytes encode `0xA1B2C3D4`, preserving high/unknown bits. |
| `S042-0073-CS-EMPTY` | `group-decline-empty.hex` | 0 | `CMSG_GROUP_DECLINE`, C→S, `0x0073` | Native sender writes opcode and no payload; exact empty body. |
| `S042-0074-SC-NAME` | `group-decline-name.hex` | 4 | `SMSG_GROUP_DECLINE`, S→C, `0x0074` | Native receiver and AC writer use one NUL-terminated name; literal is independently constructed. |
| `S042-007F-SC-FOUR-WORDS` | `party-command-result-value-word.hex` | 14 | `SMSG_PARTY_COMMAND_RESULT`, S→C, `0x007F` | Native receiver reads operation u32, CString, result u32, and trailing value u32; wow_messages omits final word. Synthetic, not capture. |
| `S042-007B-CS-EMPTY` | `group-disband-empty.hex` | 0 | `CMSG_GROUP_DISBAND`, C→S, `0x007B` | Native `LeaveGroup` sender writes opcode only; wow_messages and AzerothCore ignored-body handler agree. Independent empty-body fixture; rejects suffix. |
| `S042-0078-CS-FULL-GUID` | `group-set-leader-full-guid.hex` | 8 | `CMSG_GROUP_SET_LEADER`, C→S, `0x0078` | Native sender writes full little-endian GUID; wowdecomp, wow_messages and AC `ObjectGuid` reader agree. Synthetic, not capture. |
| `S042-0076-CS-FULL-GUID-NAME` | `group-uninvite-guid-name.hex` | 14 | `CMSG_GROUP_UNINVITE_GUID`, C→S, `0x0076` | Native writes full GUID and CString; native helper has no fixed cap; wow_messages cap discrepancy tracked as `ORACLE-042-GROUP-UNINVITE-GUID-NAME-LIMIT`. Synthetic. |
| `S042-0079-SC-NAME` | `server-group-set-leader-name.hex` | 6 | `SMSG_GROUP_SET_LEADER`, S→C, `0x0079` | Native receiver invokes bounded CString reader with 48-byte destination; wow_messages and AC server writer use CString. Synthetic. |
| `S042-007A-CS-RAW-VALUES` | `group-loot-method-raw-values.hex` | 16 | `CMSG_LOOT_METHOD`, C→S, `0x007A` | Native sender writes raw method u32, full GUID, raw threshold u32; unknown values preserved, not app-validated. Synthetic. |
| `S042-027F-CS-FULL-GUID` | `request-party-member-stats-full-guid.hex` | 8 | `CMSG_REQUEST_PARTY_MEMBER_STATS`, C→S, `0x027F` | Native send paths write one full GUID; independent synthetic exact-byte fixture. |
| `S042-028E-CS-EMPTY` | `group-raid-convert-empty.hex` | 0 | `CMSG_GROUP_RAID_CONVERT`, C→S, `0x028E` | Native sender writes opcode only; wow_messages declaration agrees. Independent synthetic empty-body fixture; suffix rejected. |
| `S042-027E-CS-RAW-SUBGROUP` | `group-change-subgroup-raw-byte.hex` | 7 | `CMSG_GROUP_CHANGE_SUB_GROUP`, C→S, `0x027E` | Native writes CString plus u8; raw `FE` subgroup preserved despite AC application range check. Synthetic. |
| `S042-0280-CS-TWO-NAMES` | `group-swap-subgroup-two-names.hex` | 7 | `CMSG_GROUP_SWAP_SUB_GROUP`, C→S, `0x0280` | Native sender writes two CStrings in order; raw synthetic literal. |
| `S042-028F-CS-SET-TRUE` | `group-assistant-true.hex` | 9 | `CMSG_GROUP_ASSISTANT_LEADER`, C→S, `0x028F` | Native promote sender writes full GUID + byte 1; independent synthetic fixture. |
| `S042-028F-CS-SET-FALSE` | `group-assistant-false.hex` | 9 | `CMSG_GROUP_ASSISTANT_LEADER`, C→S, `0x028F` | Native demote sender writes full GUID + byte 0; independent synthetic fixture. |
| `S042-028F-CS-RAW-FF` | `group-assistant-raw-ff.hex` | 9 | `CMSG_GROUP_ASSISTANT_LEADER`, C→S, `0x028F` | Synthetic raw-byte preservation regression; 0xFF is not claimed as native sender output. |
| `S042-0292-CS-SET-TRUE` | `saved-instance-extend-true.hex` | 9 | `CMSG_SET_SAVED_INSTANCE_EXTEND`, C→S, `0x0292` | Native sender true case; u32 map + u32 difficulty + u8 toggle. Synthetic independent literal. |
| `S042-0292-CS-SET-FALSE` | `saved-instance-extend-false.hex` | 9 | `CMSG_SET_SAVED_INSTANCE_EXTEND`, C→S, `0x0292` | Native sender false case; synthetic independent literal. |
| `S042-0292-CS-RAW-FF` | `saved-instance-extend-raw-ff.hex` | 9 | `CMSG_SET_SAVED_INSTANCE_EXTEND`, C→S, `0x0292` | Synthetic raw toggle preservation regression; generated wow_messages difficulty width defect tracked separately. |
| `S042-013F-CS-ACCEPT` | `instance-lock-accept.hex` | 1 | `CMSG_INSTANCE_LOCK_RESPONSE`, C→S, `0x013F` | Native sender accept case; independent synthetic byte fixture. |
| `S042-013F-CS-DECLINE` | `instance-lock-decline.hex` | 1 | `CMSG_INSTANCE_LOCK_RESPONSE`, C→S, `0x013F` | Native sender decline case; independent synthetic byte fixture. |
| `S042-013F-CS-RAW-FF` | `instance-lock-raw-ff.hex` | 1 | `CMSG_INSTANCE_LOCK_RESPONSE`, C→S, `0x013F` | Synthetic raw-byte preservation regression; FF not claimed as native sender output. |
| `S042-0286-SC-NO-HOMEBIND` | `raid-group-only-no-homebind.hex` | 8 | `SMSG_RAID_GROUP_ONLY`, S→C, `0x0286` | AzerothCore writer emits timer/reason zero; two-u32 body corroborated by native receiver. Synthetic. |
| `S042-0286-SC-HOMEBIND-REASON-1` | `raid-group-only-homebind-reason-1.hex` | 8 | `SMSG_RAID_GROUP_ONLY`, S→C, `0x0286` | AzerothCore writes positive timer/reason 1; independent body literal. |
| `S042-0286-SC-REASON-4` | `raid-group-only-reason-4.hex` | 8 | `SMSG_RAID_GROUP_ONLY`, S→C, `0x0286` | Synthetic reason 4 covered by native receiver; wow_messages enum omission tracked. |
| `S042-0397-SC-RAID-FLAGS` | `real-group-update-raid.hex` | 13 | `SMSG_REAL_GROUP_UPDATE`, S→C, `0x0397` | Synthetic expected bytes from native fixed reads; flags select raid branch. Both opcode literal hits are registration/shutdown clear. |
| `S042-0397-SC-PARTY-FLAGS` | `real-group-update-party.hex` | 13 | `SMSG_REAL_GROUP_UPDATE`, S→C, `0x0397` | Synthetic expected bytes from native fixed reads; flags select party branch. Both opcode literal hits are registration/shutdown clear. |
| `S042-0397-SC-RAW-FLAGS` | `real-group-update-raw-flags.hex` | 13 | `SMSG_REAL_GROUP_UPDATE`, S→C, `0x0397` | Synthetic raw-flag preservation regression; native handler body has fixed fields; both exact opcode hits are classified. |
| `S042-0321-CS-REQUEST` | `raid-target-request-icons.hex` | 1 | `MSG_RAID_TARGET_UPDATE`, C→S, `0x0321` | Native sender request sentinel `0xFF`; no GUID suffix. |
| `S042-0321-CS-SET` | `raid-target-set.hex` | 9 | `MSG_RAID_TARGET_UPDATE`, C→S, `0x0321` | Native index byte + full GUID sender layout; synthetic independent bytes. |
| `S042-0321-CS-RAW-INDEX` | `raid-target-set-raw-index.hex` | 9 | `MSG_RAID_TARGET_UPDATE`, C→S, `0x0321` | Synthetic raw index preservation outside named enum values. |
| `S042-0321-SC-FULL-EMPTY` | `raid-target-server-full-empty.hex` | 1 | `MSG_RAID_TARGET_UPDATE`, S→C, `0x0321` | Empty full-list marker; independent structural fixture. |
| `S042-0321-SC-FULL-MULTIPLE` | `raid-target-server-full-multiple.hex` | 19 | `MSG_RAID_TARGET_UPDATE`, S→C, `0x0321` | Raw nonzero marker and two raw index/GUID entries. |
| `S042-0321-SC-FULL-EIGHT` | `raid-target-server-full-eight.hex` | 73 | `MSG_RAID_TARGET_UPDATE`, S→C, `0x0321` | Eight-entry boundary; native-supported and AC maximum list size. |
| `S042-0321-SC-PARTIAL` | `raid-target-server-partial.hex` | 18 | `MSG_RAID_TARGET_UPDATE`, S→C, `0x0321` | Zero marker, setter full GUID, one target entry; AC writer shape. |
| `S042-0321-SC-PARTIAL-MULTIPLE` | `raid-target-server-partial-multiple.hex` | 27 | `MSG_RAID_TARGET_UPDATE`, S→C, `0x0321` | Synthetic repeated entries exercise native remainder loop. |
| `S042-0321-SC-PARTIAL-EMPTY` | `raid-target-server-partial-empty.hex` | 9 | `MSG_RAID_TARGET_UPDATE`, S→C, `0x0321` | Zero-entry partial update: zero marker plus setter GUID, no remaining entries; confirms native zero-or-more remainder boundary. |
| `S042-0322-CS-REQUEST` | `raid-ready-check-request-empty.hex` | 0 | `MSG_RAID_READY_CHECK`, C→S, `0x0322` | Native sender writes opcode only. |
| `S042-0322-CS-ANSWER-RAW` | `raid-ready-check-answer-raw.hex` | 1 | `MSG_RAID_READY_CHECK`, C→S, `0x0322` | Synthetic source-declared optional response byte; raw preservation. |
| `S042-0322-SC-INITIATOR` | `raid-ready-check-initiator.hex` | 8 | `MSG_RAID_READY_CHECK`, S→C, `0x0322` | Native receiver GUID prefix and AC writer output. |
| `S042-0322-SC-INITIATOR-STATE` | `raid-ready-check-initiator-state.hex` | 9 | `MSG_RAID_READY_CHECK`, S→C, `0x0322` | Rejected source-only GUID+state candidate; native has no state read and AC writer emits only GUID. Test confirms trailing-byte rejection. |
| `S042-032B-SC-FALSE` | `instance-ownership-false.hex` | 4 | `SMSG_UPDATE_INSTANCE_OWNERSHIP`, S→C, `0x032B` | AC false state as raw u32 zero; native receiver reads full word. |
| `S042-032B-SC-TRUE` | `instance-ownership-true.hex` | 4 | `SMSG_UPDATE_INSTANCE_OWNERSHIP`, S→C, `0x032B` | AC true state as raw u32 one; native receiver reads full word. |
| `S042-032B-SC-RAW-U32` | `instance-ownership-raw-u32.hex` | 4 | `SMSG_UPDATE_INSTANCE_OWNERSHIP`, S→C, `0x032B` | Synthetic noncanonical Bool32 word preserved without dependency panic. |
| `S042-032B-SC-RAW-MAX` | `instance-ownership-raw-max.hex` | 4 | `SMSG_UPDATE_INSTANCE_OWNERSHIP`, S→C, `0x032B` | `u32::MAX` boundary regression; not claimed as AC output. |
| `S042-033B-SC-NATIVE-WORDS` | `instance-difficulty-native-words.hex` | 8 | `SMSG_INSTANCE_DIFFICULTY`, S→C, `0x033B` | AC-shaped difficulty and dynamic-difficulty raw u32 words. |
| `S042-033B-SC-RAW-MAX` | `instance-difficulty-raw-max.hex` | 8 | `SMSG_INSTANCE_DIFFICULTY`, S→C, `0x033B` | Both words at `u32::MAX`; synthetic preservation boundary, not AC output. |
| `S042-03AE-SC-GUID` | `ready-check-confirm-guid.hex` | 8 | `MSG_RAID_READY_CHECK_CONFIRM`, S→C, `0x03AE` | Native receiver accepts GUID-only branch; synthetic body fixture. |
| `S042-03AE-SC-STATE-RAW` | `ready-check-confirm-state-raw.hex` | 9 | `MSG_RAID_READY_CHECK_CONFIRM`, S→C, `0x03AE` | AC writer layout; synthetic raw state FF. Native C→S answer uses `0x0322`; no `0x03AE` body or empty-body claim. |
| `S042-03C6-CS-EMPTY` | `ready-check-finished-client-empty.hex` | 0 | `MSG_RAID_READY_CHECK_FINISHED`, C→S, `0x03C6` | Native sender opcode-only body. |
| `S042-03C6-SC-EMPTY` | `ready-check-finished-server-empty.hex` | 0 | `MSG_RAID_READY_CHECK_FINISHED`, S→C, `0x03C6` | Native receive registration plus wowdecomp completion handler with no body reads; AzerothCore broadcasts empty body. Native EOF policy untraced. |
| `S042-04EB-CS-RAW-U32` | `raid-difficulty-client-raw.hex` | 4 | `MSG_SET_RAID_DIFFICULTY`, C→S, `0x04EB` | Native sender writes one raw difficulty word; preserves enum-unknown bits. |
| `S042-04EB-SC-RAW-WORDS` | `raid-difficulty-server-raw-words.hex` | 12 | `MSG_SET_RAID_DIFFICULTY`, S→C, `0x04EB` | Native receiver reads three raw words; group-state word preserved without bool normalization. |
| `S042-03DD-CS-GUID-RAW-OCTET` | `party-silence-target-value.hex` | 9 | `CMSG_PARTY_SILENCE`, C→S, `0x03DD` | Native sender writes full GUID then raw octet; octet `0xA5` retained without boolean validation. All six exact hits classified; no pinned wow_messages or AC body implementation. |
| `S042-03DE-CS-GUID-RAW-OCTET` | `party-unsilence-target-value.hex` | 9 | `CMSG_PARTY_UNSILENCE`, C→S, `0x03DE` | Native sender writes full GUID then raw octet; literal includes zero octet. Sole exact hit is sender; no pinned wow_messages or AC body implementation. |
| `S042-03DF-SC-RAW-U32` | `notify-party-squelch-value.hex` | 4 | Native S→C receiver for `MSG_NOTIFY_PARTY_SQUELCH`, `0x03DF` | Native receiver reads one raw `u32`. C→S candidate reviewed catalog-only/nonblocking; no body or empty-body claim. No pinned wow_messages or AC body implementation. |
| `S042-03F6-SC-GUID-RAW-U32` | `echo-party-squelch-guid-state.hex` | 12 | `SMSG_ECHO_PARTY_SQUELCH`, S→C, `0x03F6` | Native receiver reads full GUID then raw `u32`; all four exact hits classified; no pinned wow_messages or AC body implementation. |
| `S042-0214-SC-FRAME-0` | `encounter-frame-0-engage.hex` | 14 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 0 reads packed GUID then raw byte; synthetic literal. |
| `S042-0214-SC-FRAME-1` | `encounter-frame-1-disengage-native.hex` | 5 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 1 reads one byte, contradicting all pinned source candidates' packed-GUID field. |
| `S042-0214-SC-FRAME-2` | `encounter-frame-2-priority-native.hex` | 6 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 2 reads two bytes, contradicting all pinned source candidates' packed-GUID-plus-byte field. |
| `S042-0214-SC-FRAME-3` | `encounter-frame-3-add-timer.hex` | 5 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 3 reads one byte. |
| `S042-0214-SC-FRAME-4` | `encounter-frame-4-enable-objective.hex` | 5 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 4 reads one byte. |
| `S042-0214-SC-FRAME-5` | `encounter-frame-5-update-objective.hex` | 6 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 5 reads two bytes. |
| `S042-0214-SC-FRAME-6` | `encounter-frame-6-disable-objective.hex` | 5 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 6 reads one byte. |
| `S042-0214-SC-FRAME-7` | `encounter-frame-7-refresh-empty.hex` | 4 | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`, S→C, `0x0214` | Native frame 7 reads no fields. |
| `S042-02CB-SC-RAW-U32` | `instance-save-created-raw-u32.hex` | 4 | `SMSG_INSTANCE_SAVE_CREATED`, S→C, `0x02CB` | Native registered handler reads one raw u32; wowdecomp/wow_messages agree and AzerothCore emits canonical zero. Synthetic noncanonical word. |
| `S042-02CD-CS-EMPTY` | `request-raid-info-empty.hex` | 0 | `CMSG_REQUEST_RAID_INFO`, C→S, `0x02CD` | Native sender writes opcode only; wow_messages declaration and AzerothCore ignored-body handler agree. Independent empty-body fixture; rejects suffix. |
| `S042-0371-CS-EMPTY` | `lfd-party-lock-info-request-empty.hex` | 0 | `CMSG_LFD_PARTY_LOCK_INFO_REQUEST`, C→S, `0x0371` | Native `RequestLFGPartyInfo` writes opcode only; wowdecomp/wow_messages agree and AzerothCore ignores input body. Exact empty body; suffix rejected. |
| `S042-047C-SC-RAW-U32` | `phase-shift-raw-u32.hex` | 4 | `SMSG_SET_PHASE_SHIFT`, S→C, `0x047C` | Native shared-handler dispatch reads one raw u32; wowdecomp and wow_messages agree, and AzerothCore writer emits one word. Synthetic fixture, not capture. |
| `S042-031D-CS-EMPTY` | `reset-instances-empty.hex` | 0 | `CMSG_RESET_INSTANCES`, C→S, `0x031D` | Native sender writes opcode only; wow_messages and AzerothCore empty reader agree. Independent empty-body fixture; rejects suffix. |
| `S042-031E-SC-MAP-ZERO` | `instance-reset-map-zero.hex` | 4 | `SMSG_INSTANCE_RESET`, S→C, `0x031E` | Independent zero map-ID body; native receiver reads raw u32. |
| `S042-031E-SC-MAP-MAX` | `instance-reset-map-max.hex` | 4 | `SMSG_INSTANCE_RESET`, S→C, `0x031E` | Synthetic `u32::MAX` map-ID boundary; generated Map enum restriction not copied. |
| `S042-031F-SC-ZERO-WORDS` | `instance-reset-failed-zero-words.hex` | 8 | `SMSG_INSTANCE_RESET_FAILED`, S→C, `0x031F` | Synthetic all-zero reason/map words; preserves raw layout. |
| `S042-031F-SC-RAW-MAX` | `instance-reset-failed-raw-max.hex` | 8 | `SMSG_INSTANCE_RESET_FAILED`, S→C, `0x031F` | Both words at `u32::MAX`; enum/map restrictions not codec validity. |
| `S042-01D5-CS-COORDINATES` | `minimap-ping-client-coordinates.hex` | 8 | `MSG_MINIMAP_PING`, C→S, `0x01D5` | Native client request is two coordinate words; independent byte fixture. |
| `S042-01D5-SC-GUID-COORDINATES` | `minimap-ping-server-guid-coordinates.hex` | 16 | `MSG_MINIMAP_PING`, S→C, `0x01D5` | Native server form carries full GUID and two coordinate words; separate direction body. |
| `S042-01D5-CS-RAW-F32-BITS` | `minimap-ping-client-raw-f32-bits.hex` | 8 | `MSG_MINIMAP_PING`, C→S, `0x01D5` | Independent raw-bit fixture preserves negative zero (`0x80000000`) and NaN payload (`0x7FC12345`). |
| `S042-01D5-SC-RAW-F32-BITS` | `minimap-ping-server-raw-f32-bits.hex` | 16 | `MSG_MINIMAP_PING`, S→C, `0x01D5` | Independent raw-bit fixture preserves positive zero and signed NaN payload (`0xFFC54321`) after full GUID. |
| `S042-038E-CS-RAW-ASSIGNMENT` | `party-assignment-raw-values.hex` | 10 | `MSG_PARTY_ASSIGNMENT`, C→S, `0x038E` | Native raw role/apply bytes followed by full GUID; unknown byte values preserved. |
| `S042-02E8-SC-RESULT-NO-GUID` | `group-joined-battleground-result-no-guid.hex` | 4 | `SMSG_GROUP_JOINED_BATTLEGROUND`, S→C, `0x02E8` | Native result branch without GUID; exact selector and body boundary. |
| `S042-02E8-SC-RESULT-RAW` | `group-joined-battleground-result-raw.hex` | 12 | `SMSG_GROUP_JOINED_BATTLEGROUND`, S→C, `0x02E8` | Raw result branch includes full GUID; selector value retained. |
| `S042-02E8-SC-RESULT-SECOND-GUID` | `group-joined-battleground-result-second-guid.hex` | 12 | `SMSG_GROUP_JOINED_BATTLEGROUND`, S→C, `0x02E8` | Native second GUID-bearing selector branch; distinct expected bytes. |
| `S042-0320-SC-MAP-MAX` | `update-last-instance-map-max.hex` | 4 | `SMSG_UPDATE_LAST_INSTANCE`, S→C, `0x0320` | Raw map word at `u32::MAX`; native handler reads word without map-membership validation. |
| `S042-02FA-SC-RAW-WORDS` | `raid-instance-message-raw-words.hex` | 16 | `SMSG_RAID_INSTANCE_MESSAGE`, S→C, `0x02FA` | Native raw selector/word fields; preserves unknown values and exact conditional shape. |
| `S042-02FA-SC-WELCOME-RAW-FLAGS` | `raid-instance-message-welcome-raw-flags.hex` | 18 | `SMSG_RAID_INSTANCE_MESSAGE`, S→C, `0x02FA` | Native selector-4 branch adds two raw octets; no enum/boolean normalization. |
| `S042-007D-SC-EMPTY-ROSTER` | `group-list-empty-roster.hex` | 28 | `SMSG_GROUP_LIST`, S→C, `0x007D` | Non-LFG, zero-member branch includes fixed group fields and leader GUID, omits loot tail. |
| `S042-007D-SC-LFG-MEMBER-LOOT` | `group-list-lfg-one-member-loot.hex` | 60 | `SMSG_GROUP_LIST`, S→C, `0x007D` | LFG pair, one raw member, high-bit name byte, leader GUID, and loot/difficulty tail. |
| `S042-007D-SC-LFG-TWO-MEMBERS-LOOT` | `group-list-lfg-two-members-loot.hex` | 75 | `SMSG_GROUP_LIST`, S→C, `0x007D` | Two ordered members with distinct full GUIDs; verifies count-driven records and shared loot suffix. |
| `S042-02CC-SC-EMPTY` | `raid-instance-info-empty.hex` | 4 | `SMSG_RAID_INSTANCE_INFO`, S→C, `0x02CC` | Count-zero response; exact four-byte count prefix. |
| `S042-02CC-SC-TWO-RAW-RECORDS` | `raid-instance-info-two-raw-records.hex` | 48 | `SMSG_RAID_INSTANCE_INFO`, S→C, `0x02CC` | Two independent 22-byte records, raw flags/difficulty/map/instance/reset values. |
| `S042-007E-SC-MASK-CURRENT-HEALTH` | `party-stats-mask-current-health.hex` | 9 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting current health only. |
| `S042-007E-SC-MASK-MAXIMUM-HEALTH` | `party-stats-mask-maximum-health.hex` | 9 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting maximum health only. |
| `S042-007E-SC-MASK-CURRENT-POWER` | `party-stats-mask-current-power.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting current power only. |
| `S042-007E-SC-MASK-MAXIMUM-POWER` | `party-stats-mask-maximum-power.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting maximum power only. |
| `S042-007E-SC-MASK-LEVEL` | `party-stats-mask-level.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting level only. |
| `S042-007E-SC-MASK-ZONE` | `party-stats-mask-zone.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting native-width zone only. |
| `S042-007E-SC-MASK-POWER-TYPE` | `party-stats-mask-power-type.hex` | 6 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting raw power-type byte only. |
| `S042-007E-SC-MASK-STATUS` | `party-stats-mask-status.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting native-width status only. |
| `S042-007E-SC-MASK-POSITION` | `party-stats-mask-position.hex` | 9 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent fixture selecting position words only. |
| `S042-007E-SC-MASK-AURAS` | `party-stats-mask-auras.hex` | 13 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Aura mask/count-selected payload fixture. |
| `S042-007E-SC-MASK-PET-GUID` | `party-stats-mask-pet-guid.hex` | 13 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent pet GUID field fixture. |
| `S042-007E-SC-MASK-PET-MODEL` | `party-stats-mask-pet-model.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent pet model field fixture. |
| `S042-007E-SC-MASK-PET-CURRENT-HEALTH` | `party-stats-mask-pet-current-health.hex` | 9 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent pet current-health field fixture. |
| `S042-007E-SC-MASK-PET-MAXIMUM-HEALTH` | `party-stats-mask-pet-maximum-health.hex` | 9 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent pet maximum-health field fixture. |
| `S042-007E-SC-MASK-PET-CURRENT-POWER` | `party-stats-mask-pet-current-power.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent pet current-power field fixture. |
| `S042-007E-SC-MASK-PET-MAXIMUM-POWER` | `party-stats-mask-pet-maximum-power.hex` | 7 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent pet maximum-power field fixture. |
| `S042-007E-SC-MASK-PET-POWER-TYPE` | `party-stats-mask-pet-power-type.hex` | 6 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent raw pet power-type field fixture. |
| `S042-007E-SC-MASK-PET-NAME` | `party-stats-mask-pet-name.hex` | 6 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent pet NUL-terminated name fixture. |
| `S042-007E-SC-MASK-PET-AURAS` | `party-stats-mask-pet-auras.hex` | 13 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Pet aura mask/count-selected payload fixture. |
| `S042-007E-SC-MASK-VEHICLE-SEAT` | `party-stats-mask-vehicle-seat.hex` | 9 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | Independent vehicle-seat field fixture. |
| `S042-007E-SC-ALL-FIELDS-UNKNOWN-MASK` | `party-stats-all-fields-unknown-mask-bits.hex` | 99 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | All supported fields plus unknown mask bits; known fields decoded, raw mask preserved. |
| `S042-02F2-SC-LEADING-BYTE-ALL-FIELDS` | `party-stats-full-leading-byte-all-fields.hex` | 100 | `SMSG_PARTY_MEMBER_STATS_FULL`, S→C, `0x02F2` | Native leading byte then all fields; independent fixture also covers unknown mask bits. |
| `S042-007E-SC-AURA-COUNT-ZERO` | `party-stats-aura-count-zero.hex` | 13 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | AURAS outer bit selected with zero inner-mask bits; valid zero-record aura block. |
| `S042-007E-SC-AURA-COUNT-64` | `party-stats-aura-count-64.hex` | 333 | `SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E` | All 64 inner-mask bits set; exact maximum 64 ordered five-byte aura records. |
| `S042-0077-SC-GROUP-UNINVITE-EMPTY` | `group-uninvite-empty.hex` | 0 | `SMSG_GROUP_UNINVITE`, S→C, `0x0077` | Native/wowdecomp remove group state and signal event without body reads; valid empty body; EOF untraced. |
| `S042-007C-SC-GROUP-DESTROYED-EMPTY` | `group-destroyed-empty.hex` | 0 | `SMSG_GROUP_DESTROYED`, S→C, `0x007C` | Native/wowdecomp clear group state and signal event without body reads; valid empty body; EOF untraced. |
| `S042-0396-SC-RESET-FAILED-NOTIFY-EMPTY` | `reset-failed-notify-empty.hex` | 0 | `SMSG_RESET_FAILED_NOTIFY`, S→C, `0x0396` | Native/wowdecomp fixed-message action reads no body fields; AC/wowm map-u32 discrepancy recorded; EOF untraced. |
| `S042-0408-SC-RAID-READY-CHECK-ERROR-EMPTY` | `raid-ready-check-error-empty.hex` | 0 | `SMSG_RAID_READY_CHECK_ERROR`, S→C, `0x0408` | Native/wowdecomp display fixed error without body reads; EOF untraced. |
| `S042-0411-SC-GROUPACTION-THROTTLED-EMPTY` | `group-action-throttled-empty.hex` | 0 | `SMSG_GROUPACTION_THROTTLED`, S→C, `0x0411` | Native/wowdecomp display fixed error without body reads; EOF untraced. |
| `S042-0506-SC-CORPSE-NOT-IN-INSTANCE-EMPTY` | `corpse-not-in-instance-empty.hex` | 0 | `SMSG_CORPSE_NOT_IN_INSTANCE`, S→C, `0x0506` | Native/wowdecomp display fixed error; wowm/AC send empty; native EOF untraced. |
