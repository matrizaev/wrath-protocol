# SPEC-046 guild fixtures

All literals are synthetic, independently composed from the reviewed build-12340 field contracts; none are packet captures. Pinned sources and adjudications: [SPEC-046 review dossier](../../../docs/evidence/spec-046-review.md). Every file is listed exactly once. The valid-body fixtures are checked for public decode, exact encoded length, every strict prefix, and trailing-byte rejection; the malformed fixture is checked by its named early-rejection regression. `independently_constructed_messages_match_write_fixtures` constructs public values separately from decoding and checks their encoded bytes against valid literals for every codec direction and conditional selector branch.

| Fixture ID | File | Bytes | Opcode / direction | Expected fields, branch, and use |
| --- | --- | ---: | --- | --- |
| `S046-CS-0054-QUERY` | `cmsg-guild-query.hex` | 4 | `0x0054` C→S | Guild id `0x12345678`, little-endian u32. |
| `S046-SC-0055-QUERY-TRAILING-RANK-COUNT` | `smsg-guild-query-response.hex` | 50 | `0x0055` S→C | Guild id, name, ten rank-name CStrings, five emblem u32s, trailing rank-count `0x05060708`; regression against wow_messages omission. |
| `S046-SHARED-NAME-X` | `cstring-x.hex` | 2 | `0x0082`, `0x0086`, `0x008B`, `0x008E`, `0x0090`, `0x0232` | One-byte raw CString `x\0`; invite/promote/remove/leader/add-rank requests and decline response all use their public codecs. |
| `S046-SC-0083-INVITE` | `smsg-guild-invite.hex` | 4 | `0x0083` S→C | Inviter `I`, guild `G`; two ordered CStrings. |
| `S046-EMPTY-REQUESTS` | `empty.hex` | 0 | `0x0084`, `0x0085`, `0x0087`, `0x0089`, `0x008D`, `0x008F`, `0x0233` C→S; `0x03FD`, `0x03FF` C→S | Active opcode-only request bodies; no payload bytes. Does not assert native EOF policy. |
| `S046-SC-0088-GUILD-INFO` | `smsg-guild-info.hex` | 18 | `0x0088` S→C | Guild name, raw packed calendar word `0x11223344`, member count and account count. |
| `S046-SC-008A-ROSTER-MIXED` | `smsg-guild-roster-mixed.hex` | 124 | `0x008A` S→C | Two members, one 56-byte rank, raw permission bits; one nonzero-status online record and one status-zero offline record with NaN payload bits `0x7FC01234`; both full GUIDs and notes. Confirms no extra `u32` after member GUID. |
| `S046-CS-0091-MOTD` | `cmsg-motd.hex` | 2 | `0x0091` C→S | One-byte raw MOTD CString. |
| `S046-CS-0231-RANK` | `cmsg-guild-rank.hex` | 62 | `0x0231` C→S | Rank id/rights, name, money limit, six ordered bank-tab rights/slot-limit pairs; raw words preserved. |
| `S046-CS-0234-PUBLIC-NOTE` | `cmsg-public-note.hex` | 4 | `0x0234` C→S | Target name `N`, public note `x`; two CStrings. |
| `S046-CS-0235-OFFICER-NOTE` | `cmsg-officer-note.hex` | 4 | `0x0235` C→S | Target name `N`, officer note `o`; two CStrings. |
| `S046-CS-02FC-INFO-TEXT` | `cmsg-info-text.hex` | 2 | `0x02FC` C→S | One-byte raw guild-info CString. |
| `S046-SC-0093-COMMAND-RESULT` | `smsg-guild-command-result.hex` | 10 | `0x0093` S→C | Raw command u32, name CString, raw result u32. |
| `S046-SC-0092-EVENT-PROMOTION` | `smsg-guild-event-promotion.hex` | 8 | `0x0092` S→C | Unknown selector `0`, three descriptions, no GUID tail; maximum native description count. |
| `S046-SC-0092-EVENT-JOINED` | `smsg-guild-event-joined.hex` | 12 | `0x0092` S→C | Selector 3, one description, full GUID tail. |
| `S046-SC-0092-EVENT-LEFT` | `smsg-guild-event-left.hex` | 12 | `0x0092` S→C | Selector 4, one description, full GUID tail. |
| `S046-SC-0092-EVENT-SIGNED-ON` | `smsg-guild-event-signed-on.hex` | 12 | `0x0092` S→C | Selector 12, one description, full GUID tail. |
| `S046-SC-0092-EVENT-SIGNED-OFF` | `smsg-guild-event-signed-off.hex` | 12 | `0x0092` S→C | Selector 13, one description, full GUID tail. |
| `S046-SC-0092-EVENT-UNKNOWN-EMPTY` | `smsg-guild-event-unknown-empty.hex` | 2 | `0x0092` S→C | Unknown selector `0xFE`, zero descriptions, no GUID tail; unknown raw selector retained. |
| `S046-C2S-01F1-SAVE-EMBLEM` | `msg-save-guild-emblem-client.hex` | 28 | `0x01F1` C→S | Full NPC GUID followed by five raw emblem u32s. |
| `S046-S2C-01F1-EMBLEM-ERROR` | `msg-save-guild-emblem-server.hex` | 4 | `0x01F1` S→C | One raw result u32; request and response bodies differ. |
| `S046-SC-03FD-PERMISSIONS` | `msg-guild-permissions-server.hex` | 61 | `0x03FD` S→C | Rank, rights, money limit, purchased-tab u8, six ordered tab-rights/slot-limit pairs. |
| `S046-SC-03FF-EVENT-LOG-EMPTY` | `msg-guild-event-log-empty.hex` | 1 | `0x03FF` S→C | Count-zero response. |
| `S046-SC-03FF-EVENT-LOG-BRANCHES` | `msg-guild-event-log-server.hex` | 92 | `0x03FF` S→C | Five entries: type 2 (no second GUID), type 3 (second GUID + rank), unknown `0xFE` (default second-GUID/no-rank), type 6 (no second GUID), type 4 (second GUID + rank). Raw GUIDs, rank bytes, and age words preserved. |

## Malformed-count regression

| Fixture ID | File | Bytes | Opcode / direction | Expected error and invariant |
| --- | --- | ---: | --- | --- |
| `S046-SC-008A-ROSTER-U32-MAX-MEMBER-COUNT` | `smsg-guild-roster-u32-max-member-count.hex` | 10 | `0x008A` S→C | Member count `u32::MAX`, empty MOTD/info strings, zero ranks. Decoder rejects at checked minimum-member-region feasibility (or checked multiplication overflow on narrower targets), before allocating/iterating the member vector. Named test `roster_u32_max_member_count_is_rejected_before_allocation`. |

## Independent write expectations

Each write ID below binds a separately constructed public message value to the listed independent literal file; encoded length is checked against that same literal. Rows cover all 31 implemented directions. `0x0092` includes each selector branch, and `0x03FF` S→C includes empty and selector-shaped record sequences.

| Opcode | Direction | Write fixture ID | Literal file |
| --- | --- | --- | --- |
| `0x0054` | C→S | `S046-0054-CS-QUERY-WRITE` | `cmsg-guild-query.hex` |
| `0x0055` | S→C | `S046-0055-SC-QUERY-WRITE` | `smsg-guild-query-response.hex` |
| `0x0082` | C→S | `S046-0082-CS-INVITE-WRITE` | `cstring-x.hex` |
| `0x0083` | S→C | `S046-0083-SC-INVITE-WRITE` | `smsg-guild-invite.hex` |
| `0x0084` | C→S | `S046-0084-CS-ACCEPT-WRITE` | `empty.hex` |
| `0x0085` | C→S | `S046-0085-CS-DECLINE-WRITE` | `empty.hex` |
| `0x0086` | S→C | `S046-0086-SC-DECLINE-WRITE` | `cstring-x.hex` |
| `0x0087` | C→S | `S046-0087-CS-INFO-REQUEST-WRITE` | `empty.hex` |
| `0x0088` | S→C | `S046-0088-SC-INFO-WRITE` | `smsg-guild-info.hex` |
| `0x0089` | C→S | `S046-0089-CS-ROSTER-REQUEST-WRITE` | `empty.hex` |
| `0x008A` | S→C | `S046-008A-SC-ROSTER-MIXED-WRITE` | `smsg-guild-roster-mixed.hex` |
| `0x008B` | C→S | `S046-008B-CS-PROMOTE-WRITE` | `cstring-x.hex` |
| `0x008D` | C→S | `S046-008D-CS-LEAVE-WRITE` | `empty.hex` |
| `0x008E` | C→S | `S046-008E-CS-REMOVE-WRITE` | `cstring-x.hex` |
| `0x008F` | C→S | `S046-008F-CS-DISBAND-WRITE` | `empty.hex` |
| `0x0090` | C→S | `S046-0090-CS-LEADER-WRITE` | `cstring-x.hex` |
| `0x0091` | C→S | `S046-0091-CS-MOTD-WRITE` | `cmsg-motd.hex` |
| `0x0092` | S→C | `S046-0092-SC-EVENT-PROMOTION-WRITE` | `smsg-guild-event-promotion.hex` |
| `0x0092` | S→C | `S046-0092-SC-EVENT-3-WRITE` | `smsg-guild-event-joined.hex` |
| `0x0092` | S→C | `S046-0092-SC-EVENT-4-WRITE` | `smsg-guild-event-left.hex` |
| `0x0092` | S→C | `S046-0092-SC-EVENT-12-WRITE` | `smsg-guild-event-signed-on.hex` |
| `0x0092` | S→C | `S046-0092-SC-EVENT-13-WRITE` | `smsg-guild-event-signed-off.hex` |
| `0x0092` | S→C | `S046-0092-SC-EVENT-UNKNOWN-WRITE` | `smsg-guild-event-unknown-empty.hex` |
| `0x0093` | S→C | `S046-0093-SC-COMMAND-RESULT-WRITE` | `smsg-guild-command-result.hex` |
| `0x01F1` | C→S | `S046-01F1-CS-SAVE-EMBLEM-WRITE` | `msg-save-guild-emblem-client.hex` |
| `0x01F1` | S→C | `S046-01F1-SC-EMBLEM-ERROR-WRITE` | `msg-save-guild-emblem-server.hex` |
| `0x0231` | C→S | `S046-0231-CS-RANK-WRITE` | `cmsg-guild-rank.hex` |
| `0x0232` | C→S | `S046-0232-CS-ADD-RANK-WRITE` | `cstring-x.hex` |
| `0x0233` | C→S | `S046-0233-CS-DELETE-RANK-WRITE` | `empty.hex` |
| `0x0234` | C→S | `S046-0234-CS-PUBLIC-NOTE-WRITE` | `cmsg-public-note.hex` |
| `0x0235` | C→S | `S046-0235-CS-OFFICER-NOTE-WRITE` | `cmsg-officer-note.hex` |
| `0x02FC` | C→S | `S046-02FC-CS-INFO-TEXT-WRITE` | `cmsg-info-text.hex` |
| `0x03FD` | C→S | `S046-03FD-CS-PERMISSIONS-REQUEST-WRITE` | `empty.hex` |
| `0x03FD` | S→C | `S046-03FD-SC-PERMISSIONS-WRITE` | `msg-guild-permissions-server.hex` |
| `0x03FF` | C→S | `S046-03FF-CS-EVENT-LOG-REQUEST-WRITE` | `empty.hex` |
| `0x03FF` | S→C | `S046-03FF-SC-EVENT-LOG-EMPTY-WRITE` | `msg-guild-event-log-empty.hex` |
| `0x03FF` | S→C | `S046-03FF-SC-EVENT-LOG-BRANCHES-WRITE` | `msg-guild-event-log-server.hex` |

Boundary and malformed checks supplement literals: public decoders accept every researched CString content maximum and reject maximum-plus-one for each field, including nested roster/event strings; constructors also check native boundaries. Tests cover three event descriptions versus four, ten roster ranks versus eleven, maximum ten-rank decode, count feasibility failures before nested iteration, all 255 representable event-log entries, and direct construction/access of flat permission/info records. Event-log count 101..=255 remains valid codec input despite the native UI storing only the first 100 entries. `0x0081 CMSG_GUILD_CREATE` intentionally has no body fixture; its source candidate is not native build-12340 wire evidence and it is reviewed catalog-only.
