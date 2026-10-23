# SPEC-049 independent body fixtures

Owner contract: [SPEC-049](../../../specs/implemented/SPEC-049-pets-and-stables.md).

All `.hex` bodies below are synthetic independent literals, not packet captures.
They are decoded and written through public production codecs by
[`tests/spec_049.rs`](../../spec_049.rs). Source comparison and trace limits are
in [`docs/evidence/spec-049-review.md`](../../../docs/evidence/spec-049-review.md).

`0x026F` is bidirectional. Catalog-only rows (`0x001C`, `0x0274`, `0x02F0`,
`0x02F1`, `0x047B`) intentionally have no body fixtures or codecs; they are not
empty-body contracts.

| Opcode / direction | Wire body | Fixture files (`bytes`) |
| --- | --- | --- |
| `0x001D` SMSG_PETGODMODE S→C | raw u8 | `pet-godmode-zero.hex` (1), `pet-godmode-raw.hex` (1), `pet-godmode-max.hex` (1) |
| `0x0052` CMSG_PET_NAME_QUERY C→S | u32 pet number + u64 GUID | `pet-name-query-full-guid.hex` (12), `pet-name-query-zero.hex` (12), `pet-name-query-max.hex` (12) |
| `0x0053` SMSG_PET_NAME_QUERY_RESPONSE S→C | u32 + CString + u32 + raw selector + five conditional CStrings | `pet-name-query-response-empty.hex` (10), `pet-name-query-response-max.hex` (10), `pet-name-query-response-raw-included.hex` (21) |
| `0x0173` SMSG_PET_TAME_FAILURE S→C | raw u8 reason | `pet-tame-failure-zero.hex` (1), `pet-tame-failure-known.hex` (1), `pet-tame-failure-raw.hex` (1) |
| `0x0174` CMSG_PET_SET_ACTION C→S | u64 GUID + one/two u32 pairs | `pet-set-action-single-zero.hex` (16), `pet-set-action-single-raw.hex` (16), `pet-set-action-double-raw.hex` (24), `pet-set-action-double-max.hex` (24) |
| `0x0175` CMSG_PET_ACTION C→S | u64 pet GUID + raw u32 action + u64 target GUID | `pet-action-zero.hex` (20), `pet-action-packed-target.hex` (20), `pet-action-max.hex` (20) |
| `0x0176` CMSG_PET_ABANDON C→S | u64 GUID | `pet-abandon-zero.hex` (8), `pet-abandon-guid.hex` (8), `pet-abandon-max.hex` (8) |
| `0x0177` CMSG_PET_RENAME C→S | u64 GUID + CString + raw selector + five conditional CStrings | `pet-rename-single.hex` (13), `pet-rename-max-guid.hex` (10), `pet-rename-included.hex` (21) |
| `0x0178` SMSG_PET_NAME_INVALID S→C | raw u32 + CString + raw selector + five conditional CStrings | `pet-name-invalid-not-included.hex` (6), `pet-name-invalid-no-names-name.hex` (9), `pet-name-invalid-raw-included.hex` (17) |
| `0x0179` SMSG_PET_SPELLS S→C | zero-GUID removal or active action bars/counts/cooldowns | `pet-spells-remove-zero.hex` (8), `pet-spells-active-raw-arrays.hex` (82) |
| `0x017A` SMSG_PET_MODE S→C | u64 GUID + four raw state octets | `pet-mode-zero.hex` (12), `pet-mode-raw.hex` (12), `pet-mode-max.hex` (12) |
| `0x026B` CMSG_PET_CANCEL_AURA C→S | u64 GUID + raw u32 spell | `pet-cancel-aura-zero.hex` (12), `pet-cancel-aura-raw.hex` (12), `pet-cancel-aura-max.hex` (12) |
| `0x026F` MSG_LIST_STABLED_PETS C→S | u64 stable-master GUID | `stable-list-client.hex` (8) |
| `0x026F` MSG_LIST_STABLED_PETS S→C | u64 GUID + two u8 counts + nested records; unbounded CString within the body; state-conditioned native array capacity | `stable-list-server-empty.hex` (10), `stable-list-server-multiple.hex` (46), `stable-list-server-count-max.hex` (10, infeasible count), `stable-list-server-count-u8-max-active-reuse.hex` (3,580, 255 rows with state `0xFD`), `stable-list-server-stabled-max.hex` (80, five stabled rows), `stable-list-server-stabled-overflow.hex` (94, six stabled rows), `stable-list-server-stabled-max-then-active-overflow.hex` (94, active row after fifth stabled row), `stable-list-server-active-reuse.hex` (94, four stabled then two active rows), `stable-list-server-name-79-content.hex` (103), `stable-list-server-name-80-content.hex` (104, native full-buffer case) |
| `0x0270` CMSG_STABLE_PET C→S | u64 stable-master GUID | `stable-pet-request.hex` (8) |
| `0x0271` CMSG_UNSTABLE_PET C→S | u64 GUID + u32 pet number | `stable-unstable-pet.hex` (12) |
| `0x0272` CMSG_BUY_STABLE_SLOT C→S | u64 stable-master GUID | `stable-buy-slot.hex` (8) |
| `0x0273` SMSG_STABLE_RESULT S→C | raw u8 result | `stable-result-zero.hex` (1), `stable-result-known.hex` (1), `stable-result-raw.hex` (1) |
| `0x0275` CMSG_STABLE_SWAP_PET C→S | u64 GUID + u32 pet number | `stable-swap-pet.hex` (12) |
| `0x0279` CMSG_REQUEST_PET_INFO C→S | empty body | `cmsg-request-pet-info-empty.hex` (0) |
| `0x02AF` SMSG_PET_BROKEN S→C | empty body | `smsg-pet-broken-empty.hex` (0) |
| `0x02C6` SMSG_PET_ACTION_FEEDBACK S→C | raw u8 + u32 iff value is 2 or 3 | `pet-action-feedback-zero.hex` (1), `pet-action-feedback-known.hex` (1), `pet-action-feedback-raw.hex` (1), `pet-action-feedback-spell-zero.hex` (5), `pet-action-feedback-spell-max.hex` (5) |
| `0x02EA` CMSG_PET_STOP_ATTACK C→S | u64 pet GUID | `pet-stop-attack-zero.hex` (8), `pet-stop-attack-guid.hex` (8), `pet-stop-attack-max.hex` (8) |
| `0x02F3` CMSG_PET_SPELL_AUTOCAST C→S | u64 GUID + u32 spell + bool u8 | `pet-spell-autocast-false.hex` (13), `pet-spell-autocast-true.hex` (13), `pet-spell-autocast-max.hex` (13), `pet-spell-autocast-invalid-bool.hex` (13, invalid value 2) |
| `0x0324` SMSG_PET_ACTION_SOUND S→C | u64 GUID + raw u32 reason | `pet-action-sound-special.hex` (12), `pet-action-sound-attack.hex` (12), `pet-action-sound-raw.hex` (12) |
| `0x0325` SMSG_PET_DISMISS_SOUND S→C | u32 sound ID + three raw binary32 words | `pet-dismiss-sound-zero.hex` (16), `pet-dismiss-sound-float-bits.hex` (16), `pet-dismiss-sound-maximum.hex` (16) |
| `0x0475` SMSG_PET_RENAMEABLE S→C | empty body | `pet-renameable-empty.hex` (0) |
| `0x047A` CMSG_PET_LEARN_TALENT C→S | u64 pet GUID + two raw u32 words | `pet-learn-talent-zero.hex` (16), `pet-learn-talent-raw.hex` (16), `pet-learn-talent-max.hex` (16) |
| `0x048D` CMSG_DISMISS_CRITTER C→S | u64 critter GUID | `dismiss-critter-zero.hex` (8), `dismiss-critter-guid.hex` (8), `dismiss-critter-max.hex` (8) |
| `0x0492` SMSG_PET_UPDATE_COMBO_POINTS S→C | two packed GUIDs + raw u8 points | `pet-combo-points-zero.hex` (3), `pet-combo-points-multiple.hex` (12), `pet-combo-points-max.hex` (19) |
| `0x0499` SMSG_PET_LEARNED_SPELL S→C | raw u32 spell | `pet-learned-spell-zero.hex` (4), `pet-learned-spell-raw.hex` (4), `pet-learned-spell-max.hex` (4) |
| `0x049A` SMSG_PET_UNLEARNED_SPELL S→C | raw u32 spell | `pet-unlearned-spell-zero.hex` (4), `pet-unlearned-spell-raw.hex` (4), `pet-unlearned-spell-max.hex` (4) |
| `0x04AA` SMSG_PET_GUIDS S→C | u32 count + count u64 GUIDs | `pet-guids-zero-count.hex` (4), `pet-guids-one.hex` (12), `pet-guids-multiple.hex` (20), `pet-guids-count-max-no-elements.hex` (4, infeasible count) |

### Stable fixture IDs

Every `.hex` file has a stable ID. All are synthetic build-12340 body fixtures;
the table above supplies each opcode, direction, layout, and byte length. `READ`
identifies an independently specified decodable body; `BOUNDARY` identifies a
malformed or maximum-plus-one input with an expected error. Public tests use
these literals through production codecs and separately constructed values for
writes where applicable.

| Fixture file | Stable fixture ID |
| --- | --- |
| `cmsg-request-pet-info-empty.hex` | `S049-0279-CS-CMSG-REQUEST-PET-INFO-EMPTY-READ` |
| `dismiss-critter-guid.hex` | `S049-048D-CS-DISMISS-CRITTER-GUID-READ` |
| `dismiss-critter-max.hex` | `S049-048D-CS-DISMISS-CRITTER-MAX-READ` |
| `dismiss-critter-zero.hex` | `S049-048D-CS-DISMISS-CRITTER-ZERO-READ` |
| `pet-abandon-guid.hex` | `S049-0176-CS-PET-ABANDON-GUID-READ` |
| `pet-abandon-max.hex` | `S049-0176-CS-PET-ABANDON-MAX-READ` |
| `pet-abandon-zero.hex` | `S049-0176-CS-PET-ABANDON-ZERO-READ` |
| `pet-action-feedback-known.hex` | `S049-02C6-SC-PET-ACTION-FEEDBACK-KNOWN-READ` |
| `pet-action-feedback-raw.hex` | `S049-02C6-SC-PET-ACTION-FEEDBACK-RAW-READ` |
| `pet-action-feedback-spell-max.hex` | `S049-02C6-SC-PET-ACTION-FEEDBACK-SPELL-MAX-READ` |
| `pet-action-feedback-spell-zero.hex` | `S049-02C6-SC-PET-ACTION-FEEDBACK-SPELL-ZERO-READ` |
| `pet-action-feedback-zero.hex` | `S049-02C6-SC-PET-ACTION-FEEDBACK-ZERO-READ` |
| `pet-action-max.hex` | `S049-0175-CS-PET-ACTION-MAX-READ` |
| `pet-action-packed-target.hex` | `S049-0175-CS-PET-ACTION-PACKED-TARGET-READ` |
| `pet-action-sound-attack.hex` | `S049-0324-SC-PET-ACTION-SOUND-ATTACK-READ` |
| `pet-action-sound-raw.hex` | `S049-0324-SC-PET-ACTION-SOUND-RAW-READ` |
| `pet-action-sound-special.hex` | `S049-0324-SC-PET-ACTION-SOUND-SPECIAL-READ` |
| `pet-action-zero.hex` | `S049-0175-CS-PET-ACTION-ZERO-READ` |
| `pet-cancel-aura-max.hex` | `S049-026B-CS-PET-CANCEL-AURA-MAX-READ` |
| `pet-cancel-aura-raw.hex` | `S049-026B-CS-PET-CANCEL-AURA-RAW-READ` |
| `pet-cancel-aura-zero.hex` | `S049-026B-CS-PET-CANCEL-AURA-ZERO-READ` |
| `pet-combo-points-max.hex` | `S049-0492-SC-PET-COMBO-POINTS-MAX-READ` |
| `pet-combo-points-multiple.hex` | `S049-0492-SC-PET-COMBO-POINTS-MULTIPLE-READ` |
| `pet-combo-points-zero.hex` | `S049-0492-SC-PET-COMBO-POINTS-ZERO-READ` |
| `pet-dismiss-sound-float-bits.hex` | `S049-0325-SC-PET-DISMISS-SOUND-FLOAT-BITS-READ` |
| `pet-dismiss-sound-maximum.hex` | `S049-0325-SC-PET-DISMISS-SOUND-MAXIMUM-READ` |
| `pet-dismiss-sound-zero.hex` | `S049-0325-SC-PET-DISMISS-SOUND-ZERO-READ` |
| `pet-godmode-max.hex` | `S049-001D-SC-PET-GODMODE-MAX-READ` |
| `pet-godmode-raw.hex` | `S049-001D-SC-PET-GODMODE-RAW-READ` |
| `pet-godmode-zero.hex` | `S049-001D-SC-PET-GODMODE-ZERO-READ` |
| `pet-guids-count-max-no-elements.hex` | `S049-04AA-SC-PET-GUIDS-COUNT-MAX-NO-ELEMENTS-BOUNDARY` |
| `pet-guids-multiple.hex` | `S049-04AA-SC-PET-GUIDS-MULTIPLE-READ` |
| `pet-guids-one.hex` | `S049-04AA-SC-PET-GUIDS-ONE-READ` |
| `pet-guids-zero-count.hex` | `S049-04AA-SC-PET-GUIDS-ZERO-COUNT-READ` |
| `pet-learn-talent-max.hex` | `S049-047A-CS-PET-LEARN-TALENT-MAX-READ` |
| `pet-learn-talent-raw.hex` | `S049-047A-CS-PET-LEARN-TALENT-RAW-READ` |
| `pet-learn-talent-zero.hex` | `S049-047A-CS-PET-LEARN-TALENT-ZERO-READ` |
| `pet-learned-spell-max.hex` | `S049-0499-SC-PET-LEARNED-SPELL-MAX-READ` |
| `pet-learned-spell-raw.hex` | `S049-0499-SC-PET-LEARNED-SPELL-RAW-READ` |
| `pet-learned-spell-zero.hex` | `S049-0499-SC-PET-LEARNED-SPELL-ZERO-READ` |
| `pet-mode-max.hex` | `S049-017A-SC-PET-MODE-MAX-READ` |
| `pet-mode-raw.hex` | `S049-017A-SC-PET-MODE-RAW-READ` |
| `pet-mode-zero.hex` | `S049-017A-SC-PET-MODE-ZERO-READ` |
| `pet-name-invalid-no-names-name.hex` | `S049-0178-SC-PET-NAME-INVALID-NO-NAMES-NAME-READ` |
| `pet-name-invalid-not-included.hex` | `S049-0178-SC-PET-NAME-INVALID-NOT-INCLUDED-READ` |
| `pet-name-invalid-raw-included.hex` | `S049-0178-SC-PET-NAME-INVALID-RAW-INCLUDED-READ` |
| `pet-name-query-full-guid.hex` | `S049-0052-CS-PET-NAME-QUERY-FULL-GUID-READ` |
| `pet-name-query-max.hex` | `S049-0052-CS-PET-NAME-QUERY-MAX-READ` |
| `pet-name-query-response-empty.hex` | `S049-0053-SC-PET-NAME-QUERY-RESPONSE-EMPTY-READ` |
| `pet-name-query-response-max.hex` | `S049-0053-SC-PET-NAME-QUERY-RESPONSE-MAX-READ` |
| `pet-name-query-response-raw-included.hex` | `S049-0053-SC-PET-NAME-QUERY-RESPONSE-RAW-INCLUDED-READ` |
| `pet-name-query-zero.hex` | `S049-0052-CS-PET-NAME-QUERY-ZERO-READ` |
| `pet-rename-included.hex` | `S049-0177-CS-PET-RENAME-INCLUDED-READ` |
| `pet-rename-max-guid.hex` | `S049-0177-CS-PET-RENAME-MAX-GUID-READ` |
| `pet-rename-single.hex` | `S049-0177-CS-PET-RENAME-SINGLE-READ` |
| `pet-renameable-empty.hex` | `S049-0475-SC-PET-RENAMEABLE-EMPTY-READ` |
| `pet-set-action-double-max.hex` | `S049-0174-CS-PET-SET-ACTION-DOUBLE-MAX-READ` |
| `pet-set-action-double-raw.hex` | `S049-0174-CS-PET-SET-ACTION-DOUBLE-RAW-READ` |
| `pet-set-action-single-raw.hex` | `S049-0174-CS-PET-SET-ACTION-SINGLE-RAW-READ` |
| `pet-set-action-single-zero.hex` | `S049-0174-CS-PET-SET-ACTION-SINGLE-ZERO-READ` |
| `pet-spell-autocast-false.hex` | `S049-02F3-CS-PET-SPELL-AUTOCAST-FALSE-READ` |
| `pet-spell-autocast-invalid-bool.hex` | `S049-02F3-CS-PET-SPELL-AUTOCAST-INVALID-BOOL-BOUNDARY` |
| `pet-spell-autocast-max.hex` | `S049-02F3-CS-PET-SPELL-AUTOCAST-MAX-READ` |
| `pet-spell-autocast-true.hex` | `S049-02F3-CS-PET-SPELL-AUTOCAST-TRUE-READ` |
| `pet-spells-active-raw-arrays.hex` | `S049-0179-SC-PET-SPELLS-ACTIVE-RAW-ARRAYS-READ` |
| `pet-spells-remove-zero.hex` | `S049-0179-SC-PET-SPELLS-REMOVE-ZERO-READ` |
| `pet-stop-attack-guid.hex` | `S049-02EA-CS-PET-STOP-ATTACK-GUID-READ` |
| `pet-stop-attack-max.hex` | `S049-02EA-CS-PET-STOP-ATTACK-MAX-READ` |
| `pet-stop-attack-zero.hex` | `S049-02EA-CS-PET-STOP-ATTACK-ZERO-READ` |
| `pet-tame-failure-known.hex` | `S049-0173-SC-PET-TAME-FAILURE-KNOWN-READ` |
| `pet-tame-failure-raw.hex` | `S049-0173-SC-PET-TAME-FAILURE-RAW-READ` |
| `pet-tame-failure-zero.hex` | `S049-0173-SC-PET-TAME-FAILURE-ZERO-READ` |
| `pet-unlearned-spell-max.hex` | `S049-049A-SC-PET-UNLEARNED-SPELL-MAX-READ` |
| `pet-unlearned-spell-raw.hex` | `S049-049A-SC-PET-UNLEARNED-SPELL-RAW-READ` |
| `pet-unlearned-spell-zero.hex` | `S049-049A-SC-PET-UNLEARNED-SPELL-ZERO-READ` |
| `smsg-pet-broken-empty.hex` | `S049-02AF-SC-SMSG-PET-BROKEN-EMPTY-READ` |
| `stable-buy-slot.hex` | `S049-0272-CS-STABLE-BUY-SLOT-READ` |
| `stable-list-client.hex` | `S049-026F-CS-STABLE-LIST-CLIENT-READ` |
| `stable-list-server-active-reuse.hex` | `S049-026F-SC-STABLE-LIST-SERVER-ACTIVE-REUSE-READ` |
| `stable-list-server-count-max.hex` | `S049-026F-SC-STABLE-LIST-SERVER-COUNT-MAX-BOUNDARY` |
| `stable-list-server-count-u8-max-active-reuse.hex` | `S049-026F-SC-STABLE-LIST-SERVER-COUNT-U8-MAX-ACTIVE-REUSE-READ` |
| `stable-list-server-empty.hex` | `S049-026F-SC-STABLE-LIST-SERVER-EMPTY-READ` |
| `stable-list-server-multiple.hex` | `S049-026F-SC-STABLE-LIST-SERVER-MULTIPLE-READ` |
| `stable-list-server-name-79-content.hex` | `S049-026F-SC-NAME-79-CONTENT-READ` |
| `stable-list-server-name-80-content.hex` | `S049-026F-SC-NAME-80-CONTENT-READ` |
| `stable-list-server-stabled-max-then-active-overflow.hex` | `S049-026F-SC-STABLE-LIST-SERVER-STABLED-MAX-THEN-ACTIVE-OVERFLOW-BOUNDARY` |
| `stable-list-server-stabled-max.hex` | `S049-026F-SC-STABLE-LIST-SERVER-STABLED-MAX-READ` |
| `stable-list-server-stabled-overflow.hex` | `S049-026F-SC-STABLE-LIST-SERVER-STABLED-OVERFLOW-BOUNDARY` |
| `stable-pet-request.hex` | `S049-0270-CS-STABLE-PET-REQUEST-READ` |
| `stable-result-known.hex` | `S049-0273-SC-STABLE-RESULT-KNOWN-READ` |
| `stable-result-raw.hex` | `S049-0273-SC-STABLE-RESULT-RAW-READ` |
| `stable-result-zero.hex` | `S049-0273-SC-STABLE-RESULT-ZERO-READ` |
| `stable-swap-pet.hex` | `S049-0275-CS-STABLE-SWAP-PET-READ` |
| `stable-unstable-pet.hex` | `S049-0271-CS-STABLE-UNSTABLE-PET-READ` |

`S049-026F-SC-NAME-79-CONTENT-READ` is a synthetic build-12340 S→C body of
103 bytes with 79 raw name bytes plus NUL. `S049-026F-SC-NAME-80-CONTENT-READ`
is 104 bytes with 80 content bytes plus NUL. The latter fills native's 80-byte
destination; `GetString` advances over the following NUL without checking it,
then the handler reads the state byte. Both bodies decode and re-encode through
the public codec. `StablePetName` and the stable-list codec impose no
codec-local name-length cap; input and following fields bound CString scanning.
Beyond 80 bytes, native helper cursor behavior is not CString-equivalent; it
establishes no rejection limit or suffix policy. Native source:
`CGStableInfo__OnStableList` `0x005A11A0..0x005A132D`, call
`0x005A127B..0x005A1284`, capacity `0x50`, `GetString` helper
`0x0047B480..0x0047B55D`, and `StablePetInfo::m_name[80]`; source comparison and
limitations are in the [native dossier](../../../docs/evidence/spec-049-review.md#contract-corrections-and-fixture-evidence).

`S049-026F-SC-STABLE-LIST-SERVER-STABLED-MAX-READ` and
`S049-026F-SC-STABLE-LIST-SERVER-STABLED-OVERFLOW-BOUNDARY` establish the
five-record native storage boundary;
`S049-026F-SC-STABLE-LIST-SERVER-STABLED-MAX-THEN-ACTIVE-OVERFLOW-BOUNDARY`
proves any row after that fifth stabled row is unsafe before its own state is
read. `S049-026F-SC-STABLE-LIST-SERVER-ACTIVE-REUSE-READ` demonstrates
state-clear rows do not advance the native list index.
`S049-026F-SC-STABLE-LIST-SERVER-COUNT-U8-MAX-ACTIVE-REUSE-READ` exercises the full
u8 count (255) with raw state `0xFD`, whose native `0x02` bit is clear, so rows
reuse the same temporary slot; this is a structural branch fixture, not a claim
that a normal game response uses this state/count combination. Other state bits
remain preserved. Exact native capacity trace and source discrepancy are in
[ORACLE-049-STABLED-PET-NATIVE-ARRAY-CAPACITY](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-049-stabled-pet-native-array-capacity-state-dependent-record-bound).

Representative decoders are checked at strict prefix boundaries and with
forbidden suffixes. Stable request tests include suffix rejection for
`CMSG_BUY_STABLE_SLOT` and `CMSG_STABLE_SWAP_PET`; `SMSG_STABLE_RESULT` rejects
its empty prefix as truncation. Counted layouts test infeasible minima before
allocation. The active `SMSG_PET_SPELLS` and pet-GUID fixtures retain unknown
words rather than imposing catalog/gameplay validation.
