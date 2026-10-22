# SPEC-043 synthetic body fixtures

Independent expected body bytes for SPEC-043. Target: unmodified WoW 3.3.5a
build 12340. No frame headers, packet captures, or client/server execution.
All literals live in [`social-codecs.hex`](social-codecs.hex). Native/source
findings and limitations: [SPEC-043 evidence dossier](../../../docs/evidence/spec-043-review.md).

| Fixture ID | Bytes | Message/direction | Contract witness |
| --- | ---: | --- | --- |
| `S043-0101-CS-STANDSTATECHANGE-U32` | 4 | `CMSG_STANDSTATECHANGE`, C→S, `0x0101` | Raw u32 stand state; native sender directly establishes body layout. |
| `S043-029D-SC-STANDSTATE-UPDATE-U8` | 1 | `SMSG_STANDSTATE_UPDATE`, S→C, `0x029D` | Unknown raw state octet `0xFE`; native receiver directly establishes body layout. |
| `S043-0069-CMSG-ADD-FRIEND` | 11 | `CMSG_ADD_FRIEND`, C→S, `0x0069` | Name and note C strings. |
| `S043-006a-CMSG-DEL-FRIEND` | 8 | `CMSG_DEL_FRIEND`, C→S, `0x006A` | Full GUID. |
| `S043-006b-CMSG-SET-CONTACT-NOTES` | 10 | `CMSG_SET_CONTACT_NOTES`, C→S, `0x006B` | Full GUID and note. |
| `S043-006c-CMSG-ADD-IGNORE` | 7 | `CMSG_ADD_IGNORE`, C→S, `0x006C` | Name CString. |
| `S043-006d-CMSG-DEL-IGNORE` | 8 | `CMSG_DEL_IGNORE`, C→S, `0x006D` | Full GUID. |
| `S043-0066-CMSG-CONTACT-LIST` | 4 | `CMSG_CONTACT_LIST`, C→S, `0x0066` | Raw flags including unknown bit. |
| `S043-0067-SMSG-CONTACT-LIST-EMPTY` | 8 | `SMSG_CONTACT_LIST`, S→C, `0x0067` | Empty counted list. |
| `S043-0067-SMSG-CONTACT-LIST-MIXED-KEY` | 79 | `SMSG_CONTACT_LIST`, S→C, `0x0067` | Mixed friend/ignore bits, zero and nonzero friend status, raw unknown bits/status, notes, optional 16-byte key. |
| `S043-0068-SMSG-FRIEND-STATUS-ONLINE` | 22 | `SMSG_FRIEND_STATUS`, S→C, `0x0068` | Status 2 payload. |
| `S043-0068-SMSG-FRIEND-STATUS-ADDED-ONLINE` | 24 | `SMSG_FRIEND_STATUS`, S→C, `0x0068` | Status 6 note and online details. |
| `S043-0068-SMSG-FRIEND-STATUS-ADDED-OFFLINE` | 11 | `SMSG_FRIEND_STATUS`, S→C, `0x0068` | Status 7 note. |
| `S043-0068-SMSG-FRIEND-STATUS-UPDATED-FLAGS` | 10 | `SMSG_FRIEND_STATUS`, S→C, `0x0068` | Status 26 flags byte. |
| `S043-0068-SMSG-FRIEND-STATUS-UPDATED-AREA` | 13 | `SMSG_FRIEND_STATUS`, S→C, `0x0068` | Status 27 area u32. |
| `S043-0068-SMSG-FRIEND-STATUS-UNKNOWN` | 9 | `SMSG_FRIEND_STATUS`, S→C, `0x0068` | Unknown raw status with common prefix only. |
| `S043-0062-CMSG-WHO` | 48 | `CMSG_WHO`, C→S, `0x0062` | Two zones, two search strings, raw masks/levels. |
| `S043-0062-CMSG-WHO-MAX-FILTERS` | 70 | `CMSG_WHO`, C→S, `0x0062` | Exactly 10 zones and 4 search strings. |
| `S043-0063-SMSG-WHO` | 52 | `SMSG_WHO`, S→C, `0x0063` | Unequal displayed/total counts and raw wide fields. |
| `S043-0064-CMSG-WHOIS` | 4 | `CMSG_WHOIS`, C→S, `0x0064` | Character-name CString. |
| `S043-0065-SMSG-WHOIS` | 10 | `SMSG_WHOIS`, S→C, `0x0065` | Response CString. |
| `S043-01fe-SMSG-RWHOIS-FAILURE` | 4 | `SMSG_RWHOIS`, S→C, `0x01FE` | `0xFFFF_FFFF` failure sentinel. |
| `S043-01fe-SMSG-RWHOIS-NOT-FOUND` | 4 | `SMSG_RWHOIS`, S→C, `0x01FE` | Zero-account not-found sentinel. |
| `S043-01fe-SMSG-RWHOIS-ACCOUNTS` | 25 | `SMSG_RWHOIS`, S→C, `0x01FE` | One account, current index, two character names. |
| `S043-01cc-CMSG-PLAYED-TIME` | 1 | `CMSG_PLAYED_TIME`, C→S, `0x01CC` | Raw non-boolean trigger. |
| `S043-01cd-SMSG-PLAYED-TIME` | 9 | `SMSG_PLAYED_TIME`, S→C, `0x01CD` | Two u32 times and raw trigger. |
| `S043-0374-CMSG-SET-TITLE` | 4 | `CMSG_SET_TITLE`, C→S, `0x0374` | Raw u32 title selector. |
| `S043-0373-SMSG-TITLE-EARNED` | 8 | `SMSG_TITLE_EARNED`, S→C, `0x0373` | Raw title and unknown status u32. |
| `S043-03c1-SMSG-CROSSED-INEBRIATION` | 16 | `SMSG_CROSSED_INEBRIATION_THRESHOLD`, S→C, `0x03C1` | Full GUID, raw threshold and item ID. |
| `S043-03c9-SMSG-FEATURE-STATUS` | 2 | `SMSG_FEATURE_SYSTEM_STATUS`, S→C, `0x03C9` | Unknown raw status octets. |
| `S043-031c-SMSG-INVALIDATE-PLAYER` | 8 | `SMSG_INVALIDATE_PLAYER`, S→C, `0x031C` | Full GUID. |
| `S043-0419-CMSG-DECLINED-NAMES` | 37 | `CMSG_SET_PLAYER_DECLINED_NAMES`, C→S, `0x0419` | Full GUID, base name, five ordered declined forms. |
| `S043-041a-SMSG-DECLINED-NAMES-ERROR-MINIMAL` | 4 | `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT`, S→C, `0x041A` | Exact result-only error body consumed by native handler; synthetic minimal form, not a claim about native EOF policy. |
| `S043-041a-SMSG-DECLINED-NAMES-ERROR` | 12 | `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT`, S→C, `0x041A` | Canonical pinned server output includes GUID; native error callback leaves it unread. |
| `S043-041a-SMSG-DECLINED-NAMES-SUCCESS` | 12 | `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT`, S→C, `0x041A` | Success result plus full GUID; native callback reads both fields. |

`tests/spec_043.rs` verifies exact fixture decode/encode/size, every fixture
prefix (including the valid result-only error form), trailing-byte rejection, and
arbitrary-input successful round trips.
The mixed contact-list fixture also verifies its valid keyless prefix. Named
cases cover conditional branches, malformed/partial/overlong module keys, WHO
count maxima and maximum-plus-one, WHO/WHOIS native string-buffer maxima and
one-byte-over failures, RWHOIS sentinels, raw unknown values, and constructor
invariants. Fixture bytes are synthetic independent literals, not captures;
round trips are supplementary evidence.
