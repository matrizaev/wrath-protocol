# SPEC-053: Looking-for-group and meetingstone messages

Status: implemented; ready for review.

**Delivery:** 27 native-evidenced message directions have typed body encoders and decoders. `0x036B CMSG_LFG_SET_NEEDS` remains visible as reviewed catalog-only/nonblocking; this does not claim it is empty or absent on other builds/custom servers. Full evidence and row-by-row adjudication: [native/source review](../../docs/evidence/spec-053-research.md). Independent byte fixtures: [fixture dossier](../../tests/fixtures/spec_053/README.md).

Prerequisites: [SPEC-052](SPEC-052-arena-teams-and-commentator.md).

## Scope and disposition

Only the following build-12340 world rows are owned here. Each admitted direction has a typed public body codec in `world::messages::lfg`; framing, opcode headers, sockets, sessions, server behavior, and application conversions remain outside this crate.

| Opcode | Native message / direction | Codec or final disposition | Independent fixture IDs |
| --- | --- | --- | --- |
| `0x01FF` | `SMSG_LFG_PLAYER_REWARD` S→C | `SmsgLfgPlayerReward`; raw reward values and counted item triples | `S053-01FF-SC-PLAYER-REWARD-ONE-ITEM`, `...-ZERO-ITEMS` |
| `0x0293` | `SMSG_LFG_OFFER_CONTINUE` S→C | `SmsgLfgOfferContinue`; one `u32` slot | `S053-0293-SC-OFFER-CONTINUE` |
| `0x0296` | `CMSG_LFG_GET_STATUS` C→S | `CmsgLfgGetStatus`; active empty-body request | `S053-0296-CS-GET-STATUS-EMPTY` |
| `0x02BB` | `SMSG_LFG_ROLE_CHOSEN` S→C | `SmsgLfgRoleChosen`; GUID, raw byte, raw role mask | `S053-02BB-SC-ROLE-CHOSEN-RAW` |
| `0x035C` | `CMSG_LFG_JOIN` C→S | `CmsgLfgJoin`; roles, flags, `u8` slots, fixed three needs bytes, NUL comment | `S053-035C-CS-JOIN-MIXED`, `...-ZERO-SLOTS` |
| `0x035D` | `CMSG_LFG_LEAVE` C→S | `CmsgLfgLeave`; active empty-body request | `S053-035D-CS-LEAVE-EMPTY` |
| `0x035E` | `CMSG_SEARCH_LFG_JOIN` C→S | `CmsgSearchLfgJoin`; one `u32` identifier | `S053-035E-CS-SEARCH-JOIN` |
| `0x035F` | `CMSG_SEARCH_LFG_LEAVE` C→S | `CmsgSearchLfgLeave`; one `u32` identifier | `S053-035F-CS-SEARCH-LEAVE` |
| `0x0360` | `SMSG_UPDATE_LFG_LIST` S→C | `SmsgUpdateLfgList`; full/incremental form plus selector-driven group/player records | `S053-0360-SC-UPDATE-LIST-FULL-EMPTY`, `...-FULL-GROUP-PLAYER-ALL-FLAGS`, `...-INCREMENTAL-DELETE`; malformed mandatory-header regressions in fixture dossier |
| `0x0361` | `SMSG_LFG_PROPOSAL_UPDATE` S→C | `SmsgLfgProposalUpdate`; at most five native fixed-array members; larger raw counts return `UnsupportedLayout` because native remainder handling is unestablished | `S053-0361-SC-PROPOSAL-ONE-MEMBER`, `...-ZERO-MEMBERS`, `...-FIVE-MEMBERS` |
| `0x0362` | `CMSG_LFG_PROPOSAL_RESULT` C→S | `CmsgLfgProposalResult`; proposal `u32` plus raw byte | `S053-0362-CS-PROPOSAL-RESULT-RAW` |
| `0x0363` | `SMSG_LFG_ROLE_CHECK_UPDATE` S→C | `SmsgLfgRoleCheckUpdate`; `u8` slot/member counts and GUID records | `S053-0363-SC-ROLE-CHECK-ONE-MEMBER`, `...-ZERO-COUNTS` |
| `0x0364` | `SMSG_LFG_JOIN_RESULT` S→C | `SmsgLfgJoinResult`; result `6` selects `u8` party count and nested `u32` lock counts | `S053-0364-SC-JOIN-RESULT-PLAIN`, `...-LOCK-TAIL`, `...-LOCK-TAIL-ZERO-MEMBERS` |
| `0x0365` | `SMSG_LFG_QUEUE_STATUS` S→C | `SmsgLfgQueueStatus`; native signed wait order and trailing queue timestamp | `S053-0365-SC-QUEUE-STATUS-NATIVE-ORDER` |
| `0x0366` | `CMSG_SET_LFG_COMMENT` C→S | `CmsgSetLfgComment`; bounded raw NUL string | `S053-0366-CS-SET-COMMENT` |
| `0x0367` | `SMSG_LFG_UPDATE_PLAYER` S→C | `SmsgLfgUpdatePlayer`; joined selector and conditional queue tail | `S053-0367-SC-UPDATE-PLAYER-NOT-JOINED`, `...-JOINED`, `...-JOINED-ZERO-STATE` |
| `0x0368` | `SMSG_LFG_UPDATE_PARTY` S→C | `SmsgLfgUpdateParty`; joined selector, including three native role bytes | `S053-0368-SC-UPDATE-PARTY-NOT-JOINED`, `...-JOINED-THREE-ROLES`, `...-JOINED-ZERO-STATE` |
| `0x0369` | `SMSG_LFG_UPDATE_SEARCH` S→C | `SmsgLfgUpdateSearch`; one raw byte | `S053-0369-SC-UPDATE-SEARCH-RAW` |
| `0x036A` | `CMSG_LFG_SET_ROLES` C→S | `CmsgLfgSetRoles`; one raw byte | `S053-036A-CS-SET-ROLES-UNKNOWN-BITS` |
| `0x036B` | `CMSG_LFG_SET_NEEDS` candidate C→S | Reviewed catalog-only/nonblocking; no build-12340 body contract admitted | No codec fixture by policy |
| `0x036C` | `CMSG_LFG_SET_BOOT_VOTE` C→S | `CmsgLfgSetBootVote`; one raw byte | `S053-036C-CS-BOOT-VOTE-NO` |
| `0x036D` | `SMSG_LFG_BOOT_PROPOSAL_UPDATE` S→C | `SmsgLfgBootProposalUpdate`; raw vote bytes, GUID, counters, bounded reason | `S053-036D-SC-BOOT-PROPOSAL` |
| `0x036E` | `CMSG_LFD_PLAYER_LOCK_INFO_REQUEST` C→S | `CmsgLfdPlayerLockInfoRequest`; active empty-body request | `S053-036E-CS-PLAYER-LOCK-REQUEST-EMPTY` |
| `0x036F` | `SMSG_LFG_PLAYER_INFO` S→C | `SmsgLfgPlayerInfo`; reward records and `u32` blacklist count | `S053-036F-SC-PLAYER-INFO-ZERO-COUNTS`, `...-NESTED-REWARD-LOCK`, `...-MULTI-REWARDS-LOCKS`; malformed nested-count regressions in fixture dossier |
| `0x0372` | `SMSG_LFG_PARTY_INFO` S→C | `SmsgLfgPartyInfo`; `u8` member count and nested `u32` lock counts | `S053-0372-SC-PARTY-INFO-NESTED-LOCK`, `...-MULTI-MEMBER-LOCKS`; malformed sibling-overlap regression in fixture dossier |
| `0x0398` | `SMSG_LFG_DISABLED` S→C | `SmsgLfgDisabled`; active empty-body state reset | `S053-0398-SC-LFG-DISABLED-EMPTY` |
| `0x03C5` | `SMSG_KICK_REASON` S→C | `SmsgKickReason`; empty/default, reason byte, or reason plus contextual fixed 16-byte seed | `S053-03C5-SC-KICK-REASON-EMPTY`, `...-BYTE`, `...-SEED` |
| `0x0515` | `SMSG_OPEN_LFG_DUNGEON_FINDER` S→C | `SmsgOpenLfgDungeonFinder`; one `u32` slot | `S053-0515-SC-OPEN-FROM-GOSSIP-*` |

Full native/source findings, selected field boundaries, pinned source locations, and disagreements are recorded [in the review dossier](../../docs/evidence/spec-053-research.md). The fixtures are locally constructed expected bytes, not captures or bytes generated from an oracle codec.

## Wire invariants and bounds

- All selectors and flags remain raw bytes/bitmasks; noncanonical boolean-like values and unknown list flag bits are retained.
- `0x0360` uses native `update_type == 0` for full form and any nonzero value for the deleted-GUID section. Group/player tails are selected by exact native flag bits. Group/player comments include a NUL within native 256-byte buffers. Character average-item-level and mp5 values are `f32`.
- `0x0361` native branch consumes at most five proposal records: its storage offset advances by `0x18` and stops at `0x78`, while each wire record is nine bytes. The raw count remains `u8`. Native treatment of records beyond five and unread suffixes is unestablished; the complete-body codec returns `UnsupportedLayout` above five rather than discarding or inventing remainder semantics. This is a codec-supported-layout boundary, not a claim that native rejects the packet.
- `0x0364` emits/reads a party-lock count only for result `6`, including a zero count. Nested lock counts are `u32`.
- `0x0365` follows native order: average, tank, healer, damage, local-player waits; three role-demand bytes; queue timestamp.
- `0x0367` and `0x0368` use any-nonzero joined selectors. The latter retains three role bytes.
- `0x036F` available-dungeon/item counts are `u8`, blacklist count is `u32`; the wow_messages `u8` lock-count candidate is not used.
- `0x03C5` codec does not infer glue state. It preserves the native empty-body default path, reason byte, and fixed 16-byte seed variant; `Debug` reveals seed presence but not bytes. Unknown suffixes remain strict complete-body errors.
- Every count is checked against remaining bytes before allocation/iteration, including mandatory continuation headers and minimum remaining sibling records for `0x0360`, `0x036F`, and `0x0372`; variable `0x0360` comments also preserve following group/player minimum widths and mandatory headers. Output counts and sizes are checked before writing. Nine malformed count/string-boundary fixtures cover these nested suffix boundaries. No application-level dungeon, role, vote, or eligibility policy is imposed.
- Decoders borrow inputs and expose no partial message on failure. Encoders use private fallible output buffers and return only complete bodies; a failed encode exposes no partial prefix. Complete body APIs reject trailing bytes as API policy, not as a claim about native transport EOF.

## Verification

Sixteen focused public integration tests in `tests/spec_053.rs` exercise every admitted direction through production codecs, exact independent bodies, encoded-size agreement, every strict truncation prefix (except prefixes that form a distinct valid `0x03C5` body), suffix rejection, malformed count/selector cases, maximum `u8` slot count, fixed-string boundaries, and arbitrary byte vectors for every decoder; every successful arbitrary decode is re-encoded byte-for-byte, checked against its public encoded length, and decoded again for value equality. Nine named malformed count/string-boundary fixtures verify mandatory suffix and sibling-record feasibility before reserve/iteration. Tests include zero and populated nested records, multiple dungeon/reward/lock/member entries, five proposal members plus an explicit count-six `UnsupportedLayout` regression, corrected queue order, and present-zero versus absent conditional tails.

No approved fuzz target or reproducible fuzz smoke command exists yet. Proptest arbitrary-input coverage is present; no fuzz assurance is claimed. No additional dependency was introduced. `0x036B` remains excluded from codec/fixture denominators.
