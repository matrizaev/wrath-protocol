# SPEC-049 provisional pet fixtures

Synthetic independent body literals; these are not packet captures. Public
integration tests are in [`tests/spec_049.rs`](../../spec_049.rs). Native/source
limits are recorded in
[`docs/evidence/spec-071-pet-review.md`](../../../docs/evidence/spec-071-pet-review.md).

| Fixture ID | File | Bytes | Message / direction | Expected fields or error |
| --- | --- | ---: | --- | --- |
| `S049-0176-PET-ABANDON-ZERO` | `pet-abandon-zero.hex` | 8 | `CMSG_PET_ABANDON`, C→S, `0x0176` | Full zero GUID. |
| `S049-0176-PET-ABANDON-GUID` | `pet-abandon-guid.hex` | 8 | `CMSG_PET_ABANDON`, C→S, `0x0176` | Full GUID `0x8877665544332211`. |
| `S049-0176-PET-ABANDON-MAX` | `pet-abandon-max.hex` | 8 | `CMSG_PET_ABANDON`, C→S, `0x0176` | Maximum u64 GUID bits. |
| `S049-02EA-PET-STOP-ATTACK-ZERO` | `pet-stop-attack-zero.hex` | 8 | `CMSG_PET_STOP_ATTACK`, C→S, `0x02EA` | Full zero GUID. |
| `S049-02EA-PET-STOP-ATTACK-GUID` | `pet-stop-attack-guid.hex` | 8 | `CMSG_PET_STOP_ATTACK`, C→S, `0x02EA` | Full GUID `0x8877665544332211`. |
| `S049-02EA-PET-STOP-ATTACK-MAX` | `pet-stop-attack-max.hex` | 8 | `CMSG_PET_STOP_ATTACK`, C→S, `0x02EA` | Maximum u64 GUID bits. |
| `S049-026B-PET-CANCEL-AURA-ZERO` | `pet-cancel-aura-zero.hex` | 12 | `CMSG_PET_CANCEL_AURA`, C→S, `0x026B` | Zero GUID and spell. |
| `S049-026B-PET-CANCEL-AURA-RAW` | `pet-cancel-aura-raw.hex` | 12 | `CMSG_PET_CANCEL_AURA`, C→S, `0x026B` | Full GUID plus raw spell `0x12345678`. |
| `S049-026B-PET-CANCEL-AURA-MAX` | `pet-cancel-aura-max.hex` | 12 | `CMSG_PET_CANCEL_AURA`, C→S, `0x026B` | Maximum GUID and spell words. |
| `S049-02F3-PET-SPELL-AUTOCAST-FALSE` | `pet-spell-autocast-false.hex` | 13 | `CMSG_PET_SPELL_AUTOCAST`, C→S, `0x02F3` | Full GUID, zero spell ID, false byte. |
| `S049-02F3-PET-SPELL-AUTOCAST-TRUE` | `pet-spell-autocast-true.hex` | 13 | `CMSG_PET_SPELL_AUTOCAST`, C→S, `0x02F3` | Full GUID, spell `0x12345678`, true byte. |
| `S049-02F3-PET-SPELL-AUTOCAST-MAX` | `pet-spell-autocast-max.hex` | 13 | `CMSG_PET_SPELL_AUTOCAST`, C→S, `0x02F3` | Maximum spell ID and true byte. |
| `S049-02F3-PET-SPELL-AUTOCAST-INVALID-BOOL` | `pet-spell-autocast-invalid-bool.hex` | 13 | `CMSG_PET_SPELL_AUTOCAST`, C→S, `0x02F3` | Boolean octet 2 returns typed invalid-boolean error. |
| `S049-0475-PET-RENAMEABLE-EMPTY` | `pet-renameable-empty.hex` | 0 | `SMSG_PET_RENAMEABLE`, S→C, `0x0475` | Native/wowdecomp active event handler reads no body fields; valid empty body; EOF untraced. |
| `S049-017A-PET-MODE-ZERO` | `pet-mode-zero.hex` | 12 | `SMSG_PET_MODE`, S→C, `0x017A` | Zero GUID and raw state bytes. |
| `S049-017A-PET-MODE-RAW` | `pet-mode-raw.hex` | 12 | `SMSG_PET_MODE`, S→C, `0x017A` | Independent non-catalog state bytes and full GUID. |
| `S049-017A-PET-MODE-MAX` | `pet-mode-max.hex` | 12 | `SMSG_PET_MODE`, S→C, `0x017A` | Maximum GUID and state bytes. |
| `S049-001D-PET-GODMODE-ZERO` | `pet-godmode-zero.hex` | 1 | `SMSG_PETGODMODE`, S→C, `0x001D` | Native one-byte receiver sees zero; raw octet retained. |
| `S049-001D-PET-GODMODE-RAW` | `pet-godmode-raw.hex` | 1 | `SMSG_PETGODMODE`, S→C, `0x001D` | Nonzero raw octet retained without boolean narrowing. |
| `S049-001D-PET-GODMODE-MAX` | `pet-godmode-max.hex` | 1 | `SMSG_PETGODMODE`, S→C, `0x001D` | Maximum raw octet preserved. |
| `S049-0179-PET-SPELLS-REMOVE-ZERO` | `pet-spells-remove-zero.hex` | 8 | `SMSG_PET_SPELLS`, S→C, `0x0179` | Zero GUID selects native action-bar removal form. |
| `S049-0179-PET-SPELLS-ACTIVE-RAW-ARRAYS` | `pet-spells-active-raw-arrays.hex` | 82 | `SMSG_PET_SPELLS`, S→C, `0x0179` | Nonzero GUID; raw fixed fields, ten action-bar words, two spell words, and one cooldown record. |
| `S049-02C6-PET-ACTION-FEEDBACK-ZERO` | `pet-action-feedback-zero.hex` | 1 | `SMSG_PET_ACTION_FEEDBACK`, S→C, `0x02C6` | Zero feedback octet retained. |
| `S049-02C6-PET-ACTION-FEEDBACK-KNOWN` | `pet-action-feedback-known.hex` | 1 | `SMSG_PET_ACTION_FEEDBACK`, S→C, `0x02C6` | Native recognized feedback value 4. |
| `S049-02C6-PET-ACTION-FEEDBACK-RAW` | `pet-action-feedback-raw.hex` | 1 | `SMSG_PET_ACTION_FEEDBACK`, S→C, `0x02C6` | Unknown raw value 255 retained with no tail. |
| `S049-02C6-PET-ACTION-FEEDBACK-SPELL-ZERO` | `pet-action-feedback-spell-zero.hex` | 5 | `SMSG_PET_ACTION_FEEDBACK`, S→C, `0x02C6` | Feedback 2 selects a present zero spell ID. |
| `S049-02C6-PET-ACTION-FEEDBACK-SPELL-MAX` | `pet-action-feedback-spell-max.hex` | 5 | `SMSG_PET_ACTION_FEEDBACK`, S→C, `0x02C6` | Feedback 3 selects a present maximum spell ID. |
| `S049-04AA-PET-GUIDS-ZERO` | `pet-guids-zero-count.hex` | 4 | `SMSG_PET_GUIDS`, S→C, `0x04AA` | Zero count and no GUIDs. |
| `S049-04AA-PET-GUIDS-ONE` | `pet-guids-one.hex` | 12 | `SMSG_PET_GUIDS`, S→C, `0x04AA` | One full GUID. |
| `S049-04AA-PET-GUIDS-MULTIPLE` | `pet-guids-multiple.hex` | 20 | `SMSG_PET_GUIDS`, S→C, `0x04AA` | Two full GUIDs, including all-ones. |
| `S049-04AA-PET-GUIDS-COUNT-MAX-NO-ELEMENTS` | `pet-guids-count-max-no-elements.hex` | 4 | `SMSG_PET_GUIDS`, S→C, `0x04AA` | Max u32 count with missing elements; rejected before allocation. |
| `S049-0175-PET-ACTION-ZERO` | `pet-action-zero.hex` | 20 | `CMSG_PET_ACTION`, C→S, `0x0175` | Zero pet, action data, and target GUIDs. |
| `S049-0175-PET-ACTION-PACKED-TARGET` | `pet-action-packed-target.hex` | 20 | `CMSG_PET_ACTION`, C→S, `0x0175` | Raw packed data word plus independent full GUIDs. |
| `S049-0175-PET-ACTION-MAX` | `pet-action-max.hex` | 20 | `CMSG_PET_ACTION`, C→S, `0x0175` | Maximum GUID and data words. |
| `S049-0174-PET-SET-ACTION-SINGLE-ZERO` | `pet-set-action-single-zero.hex` | 16 | `CMSG_PET_SET_ACTION`, C→S, `0x0174` | One zero slot/data pair. |
| `S049-0174-PET-SET-ACTION-SINGLE-RAW` | `pet-set-action-single-raw.hex` | 16 | `CMSG_PET_SET_ACTION`, C→S, `0x0174` | One raw pair and full GUID. |
| `S049-0174-PET-SET-ACTION-DOUBLE-RAW` | `pet-set-action-double-raw.hex` | 24 | `CMSG_PET_SET_ACTION`, C→S, `0x0174` | Two ordered raw pairs and full GUID. |
| `S049-0174-PET-SET-ACTION-DOUBLE-MAX` | `pet-set-action-double-max.hex` | 24 | `CMSG_PET_SET_ACTION`, C→S, `0x0174` | Maximum GUID, positions, and data words. |
| `S049-0178-PET-NAME-INVALID-NOT-INCLUDED` | `pet-name-invalid-not-included.hex` | 6 | `SMSG_PET_NAME_INVALID`, S→C, `0x0178` | Maximum raw reason, empty CString, no declined names. |
| `S049-0178-PET-NAME-INVALID-NO-NAMES-NAME` | `pet-name-invalid-no-names-name.hex` | 9 | `SMSG_PET_NAME_INVALID`, S→C, `0x0178` | Nonempty name and zero selector. |
| `S049-0178-PET-NAME-INVALID-RAW-INCLUDED` | `pet-name-invalid-raw-included.hex` | 17 | `SMSG_PET_NAME_INVALID`, S→C, `0x0178` | Raw invalid-UTF8 names and unknown nonzero selector 2. |
| `S049-0052-PET-NAME-QUERY-FULL-GUID` | `pet-name-query-full-guid.hex` | 12 | `CMSG_PET_NAME_QUERY`, C→S, `0x0052` | Pet number and full GUID; independent literal matches field widths. |
| `S049-0052-PET-NAME-QUERY-ZERO` | `pet-name-query-zero.hex` | 12 | `CMSG_PET_NAME_QUERY`, C→S, `0x0052` | Zero pet number and GUID. |
| `S049-0052-PET-NAME-QUERY-MAX` | `pet-name-query-max.hex` | 12 | `CMSG_PET_NAME_QUERY`, C→S, `0x0052` | Maximum pet number and GUID. |
| `S049-0053-PET-NAME-QUERY-RESPONSE-EMPTY` | `pet-name-query-response-empty.hex` | 10 | `SMSG_PET_NAME_QUERY_RESPONSE`, S→C, `0x0053` | Pet number, empty name, zero timestamp, names absent. |
| `S049-0053-PET-NAME-QUERY-RESPONSE-MAX` | `pet-name-query-response-max.hex` | 10 | `SMSG_PET_NAME_QUERY_RESPONSE`, S→C, `0x0053` | Maximum pet number/timestamp and absent names. |
| `S049-0053-PET-NAME-QUERY-RESPONSE-RAW-INCLUDED` | `pet-name-query-response-raw-included.hex` | 21 | `SMSG_PET_NAME_QUERY_RESPONSE`, S→C, `0x0053` | Raw name bytes, unknown nonzero selector, five declined strings. |
| `S049-0177-PET-RENAME-SINGLE` | `pet-rename-single.hex` | 13 | `CMSG_PET_RENAME`, C→S, `0x0177` | Full GUID, name CString, selector zero. |
| `S049-0177-PET-RENAME-INCLUDED` | `pet-rename-included.hex` | 21 | `CMSG_PET_RENAME`, C→S, `0x0177` | Raw name bytes, unknown nonzero selector, five strings. |
| `S049-0177-PET-RENAME-MAX-GUID` | `pet-rename-max-guid.hex` | 10 | `CMSG_PET_RENAME`, C→S, `0x0177` | Maximum GUID and empty name. |
| `S049-02AF-PET-BROKEN-EMPTY` | `smsg-pet-broken-empty.hex` | 0 | `SMSG_PET_BROKEN`, S→C, `0x02AF` | Native/wowdecomp active error handler reads no body fields; wowm empty body; valid empty message; EOF untraced. |
| `S049-0279-REQUEST-PET-INFO-EMPTY` | `cmsg-request-pet-info-empty.hex` | 0 | `CMSG_REQUEST_PET_INFO`, C→S, `0x0279` | Native sender, AzerothCore reader, and wowm agree on empty body. |
| `S049-0324-PET-ACTION-SOUND-SPECIAL` | `pet-action-sound-special.hex` | 12 | `SMSG_PET_ACTION_SOUND`, S→C, `0x0324` | Full GUID plus raw reason `0` (special spell). |
| `S049-0324-PET-ACTION-SOUND-ATTACK` | `pet-action-sound-attack.hex` | 12 | `SMSG_PET_ACTION_SOUND`, S→C, `0x0324` | Full GUID plus raw reason `1` (attack). |
| `S049-0324-PET-ACTION-SOUND-RAW` | `pet-action-sound-raw.hex` | 12 | `SMSG_PET_ACTION_SOUND`, S→C, `0x0324` | Full GUID plus unknown raw reason `0x12345678`. |
| `S049-0325-PET-DISMISS-SOUND-ZERO` | `pet-dismiss-sound-zero.hex` | 16 | `SMSG_PET_DISMISS_SOUND`, S→C, `0x0325` | Zero identifier and zero x/y/z. |
| `S049-0325-PET-DISMISS-SOUND-FLOAT-BITS` | `pet-dismiss-sound-float-bits.hex` | 16 | `SMSG_PET_DISMISS_SOUND`, S→C, `0x0325` | Unequal raw sound ID and position words include negative zero and NaN payload. |
| `S049-0325-PET-DISMISS-SOUND-MAXIMUM` | `pet-dismiss-sound-maximum.hex` | 16 | `SMSG_PET_DISMISS_SOUND`, S→C, `0x0325` | Maximum sound ID and infinity/subnormal/NaN position bit patterns. |
| `S049-0499-PET-LEARNED-SPELL-ZERO` | `pet-learned-spell-zero.hex` | 4 | `SMSG_PET_LEARNED_SPELL`, S→C, `0x0499` | Raw u32 zero. |
| `S049-0499-PET-LEARNED-SPELL-RAW` | `pet-learned-spell-raw.hex` | 4 | `SMSG_PET_LEARNED_SPELL`, S→C, `0x0499` | Raw u32 `0x12345678`. |
| `S049-0499-PET-LEARNED-SPELL-MAX` | `pet-learned-spell-max.hex` | 4 | `SMSG_PET_LEARNED_SPELL`, S→C, `0x0499` | Maximum raw u32. |
| `S049-049A-PET-UNLEARNED-SPELL-ZERO` | `pet-unlearned-spell-zero.hex` | 4 | `SMSG_PET_UNLEARNED_SPELL`, S→C, `0x049A` | Raw u32 zero. |
| `S049-049A-PET-UNLEARNED-SPELL-RAW` | `pet-unlearned-spell-raw.hex` | 4 | `SMSG_PET_UNLEARNED_SPELL`, S→C, `0x049A` | Raw u32 `0xDEADBEEF`. |
| `S049-049A-PET-UNLEARNED-SPELL-MAX` | `pet-unlearned-spell-max.hex` | 4 | `SMSG_PET_UNLEARNED_SPELL`, S→C, `0x049A` | Maximum raw u32. |

`0x02C6` fixtures cover no-tail values 0, 4, and 255, plus feedback 2/3 with
zero/maximum spell IDs. Native `CGPetInfo__OnPetActionFeedback` and wowdecomp
select the u32 tail for values 2 and 3. Each fixture is checked at every strict
prefix and with trailing bytes; constructor tests protect selector/tail
presence. See [ORACLE-049-PET-ACTION-FEEDBACK-TAIL](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-049-pet-action-feedback-tail-native-conditional-spell-id).
