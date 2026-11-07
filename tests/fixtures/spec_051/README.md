# SPEC-051 battlegrounds and PvP fixtures

Owning spec: [SPEC-051](../../../specs/implemented/SPEC-051-battlegrounds-and-pvp.md).
Native/source adjudication: [review dossier](../../../docs/evidence/spec-051-review.md).

All accepted literals below are independently constructed synthetic build-12340
body expectations, not captures or oracle-generated output. Pins: native client
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

`tests/spec_051.rs` reads and writes each accepted file through public codecs,
and asserts `encoded_body_len()` equals literal length for every admitted
message direction and conditional fixture. Its boundary helper checks every strict prefix and a trailing-byte extension
for complete-body forms. Empty bodies reject a nonempty suffix. Variable bodies
also have explicit count-feasibility and receiver-capacity tests. See named test
and expected field values alongside each case below. Fixture bytes are not
captures and do not establish gameplay validity or authorization.

## Accepted literal index

| Fixture ID / file | Opcode, direction | Bytes | Case and assertion |
| --- | --- | ---: | --- |
| `S051-CS-02E3-HEALER` `cmsg-area-spirit-healer-queue.hex` | `0x02E3` C→S | 8 | Full healer GUID; `battlefield_requests_and_spirit_healer_bodies_match_independent_literals`. |
| `S051-CS-023C-LIST` `cmsg-battlefield-list.hex` | `0x023C` C→S | 6 | Battleground type `0x11223344`, raw location `0x7F`, raw experience selector `0xFF`; `battlefield_list_and_toggle_preserve_native_order_and_raw_selectors`. |
| `S051-CS-04DF-ENTRY-RESPONSE` `cmsg-battlefield-mgr-entry-response.hex` | `0x04DF` C→S | 5 | Queue ID plus raw acceptance octet; `manager_messages_and_join_requests_match_exact_fixed_width_bodies`. |
| `S051-CS-04E7-EXIT` `cmsg-battlefield-mgr-exit-request.hex` | `0x04E7` C→S | 4 | Queue ID; `battlefield_manager_exit_state_and_queue_request_are_exact`. |
| `S051-CS-04E3-QUEUE-REQUEST` `cmsg-battlefield-mgr-queue-request.hex` | `0x04E3` C→S | 4 | Raw queue ID; same named test. Native sender evidence in `BattlefieldInfo.cpp::BattlefieldMgrQueueRequest`. |
| `S051-CS-04E2-QUEUE-RESPONSE` `cmsg-battlefield-mgr-queue-response.hex` | `0x04E2` C→S | 5 | Queue ID plus raw acceptance octet; `manager_messages_and_join_requests_match_exact_fixed_width_bodies`. |
| `S051-CS-02D5-PORT` `cmsg-battlefield-port.hex` | `0x02D5` C→S | 9 | Opaque 8-byte queue selector plus raw action byte; `battlefield_requests_and_spirit_healer_bodies_match_independent_literals`. |
| `S051-CS-02D3-STATUS-EMPTY` `cmsg-battlefield-status-empty.hex` | `0x02D3` C→S | 0 | Empty status refresh; `active_empty_battleground_handlers_require_empty_bodies`. |
| `S051-CS-02D7-BATTLEMASTER` `cmsg-battlemaster-hello.hex` | `0x02D7` C→S | 8 | Full battlemaster GUID; `battlemaster_greeting_and_join_requests_match_exact_widths`. |
| `S051-CS-0358-ARENA-JOIN` `cmsg-battlemaster-join-arena.hex` | `0x0358` C→S | 11 | Full GUID and three raw selector bytes; same named test. |
| `S051-CS-02EE-BG-JOIN` `cmsg-battlemaster-join.hex` | `0x02EE` C→S | 17 | Full GUID, type, instance ID, raw group selector; same named test. |
| `S051-CS-02E1-LEAVE` `cmsg-leave-battlefield.hex` | `0x02E1` C→S | 8 | Opaque queue selector; `battlefield_requests_and_spirit_healer_bodies_match_independent_literals`. |
| `S051-CS-03E4-REPORT-AFK` `cmsg-report-pvp-afk.hex` | `0x03E4` C→S | 8 | Full reported-player GUID; `pvp_afk_queue_removed_and_empty_handlers_have_exact_layouts`. |
| `S051-CS-0253-TOGGLE-EMPTY` `cmsg-toggle-pvp-empty.hex` | `0x0253` C→S | 0 | Native toggle sender; `battlefield_list_and_toggle_preserve_native_order_and_raw_selectors`. |
| `S051-CS-0253-TOGGLE-RAW` `cmsg-toggle-pvp-raw.hex` | `0x0253` C→S | 1 | Raw setter octet `0xFF`; same named test. |
| `S051-CS-02D6-INSPECT-HONOR` `msg-inspect-honor-client.hex` | `0x02D6` C→S | 8 | Target GUID; `inspect_honor_server_uses_native_mixed_width_reads_not_reference_words`. |
| `S051-SC-02D6-INSPECT-HONOR-MIXED` `msg-inspect-honor-server-native-mixed-width.hex` | `0x02D6` S→C | 25 | GUID, rank `u8`, two kill counts `u16`, three honor/count words `u32`; same named regression. |
| `S051-CS-02E9-POSITIONS-EMPTY` `msg-player-positions-client-empty.hex` | `0x02E9` C→S | 0 | Empty request; `active_empty_battleground_handlers_require_empty_bodies`. |
| `S051-SC-02E9-POSITIONS-EMPTY` `msg-player-positions-server-empty.hex` | `0x02E9` S→C | 8 | Zero teammate and carrier counts; `player_position_counts_use_u32_and_native_array_bounds`. |
| `S051-SC-02E9-POSITIONS-MULTIPLE` `msg-player-positions-server-multiple.hex` | `0x02E9` S→C | 72 | Two teammate and two carrier records; preserves float bit patterns including signed zero, NaN payload, and infinity; same named test. |
| `S051-CS-02E0-PVP-LOG-EMPTY` `msg-pvp-log-client-empty.hex` | `0x02E0` C→S | 0 | Empty log request; `pvp_log_client_empty_and_both_server_record_variants_round_trip_literals`. |
| `S051-SC-02E4-HEALER-TIME` `smsg-area-spirit-healer-time.hex` | `0x02E4` S→C | 12 | Full healer GUID and raw timer; `battlefield_requests_and_spirit_healer_bodies_match_independent_literals`. |
| `S051-SC-023D-LIST-MULTIPLE` `smsg-battlefield-list-multiple.hex` | `0x023D` S→C | 41 | Nonrandom response with two instance IDs; `battlefield_list_decodes_both_random_shapes_and_multiple_instances`. |
| `S051-SC-023D-LIST-RANDOM` `smsg-battlefield-list-random.hex` | `0x023D` S→C | 46 | Nonzero random selector and selected reward tail; same named test. |
| `S051-SC-04E5-EJECT-PENDING` `smsg-battlefield-mgr-eject-pending.hex` | `0x04E5` S→C | 5 | Queue ID plus raw remove selector; `battlefield_manager_request_response_and_ejection_messages_are_exact`. |
| `S051-SC-04E6-EJECTED` `smsg-battlefield-mgr-ejected.hex` | `0x04E6` S→C | 7 | Queue ID and three raw ejection bytes; same named test. |
| `S051-SC-04E0-ENTERED` `smsg-battlefield-mgr-entered.hex` | `0x04E0` S→C | 7 | Queue ID and three raw state bytes; same named test. |
| `S051-SC-04DE-ENTRY-INVITE` `smsg-battlefield-mgr-entry-invite.hex` | `0x04DE` S→C | 12 | Queue ID, area ID, expiry word; `manager_messages_and_join_requests_match_exact_fixed_width_bodies`. |
| `S051-SC-04E1-QUEUE-INVITE` `smsg-battlefield-mgr-queue-invite.hex` | `0x04E1` S→C | 5 | Queue ID and raw warmup octet; same named test. |
| `S051-SC-04E4-QUEUE-RESPONSE` `smsg-battlefield-mgr-queue-request-response.hex` | `0x04E4` S→C | 11 | Two words and three raw selector bytes; `battlefield_manager_request_response_and_ejection_messages_are_exact`. |
| `S051-SC-04E8-STATE-CHANGE` `smsg-battlefield-mgr-state-change.hex` | `0x04E8` S→C | 8 | Distinct old/new raw state words; `battlefield_manager_exit_state_and_queue_request_are_exact`. |
| `S051-SC-014B-PORT-DENIED-EMPTY` `smsg-battlefield-port-denied-empty.hex` | `0x014B` S→C | 0 | Active message-specific handler performs action without body reads; `active_empty_battleground_handlers_require_empty_bodies`. |
| `S051-SC-02D4-STATUS-IN-PROGRESS` `smsg-battlefield-status-in-progress.hex` | `0x02D4` S→C | 44 | Nonzero queue data, `u32` selector 3, map, joined-queue word, two timers and raw faction; `battlefield_status_uses_u32_selector_and_distinct_timer_branches`. |
| `S051-SC-02D4-STATUS-NONE` `smsg-battlefield-status-none.hex` | `0x02D4` S→C | 12 | Zero queue descriptor; same named test. |
| `S051-SC-02D4-STATUS-UNKNOWN` `smsg-battlefield-status-unknown.hex` | `0x02D4` S→C | 23 | Nonzero descriptor and unknown raw `u32` selector with no status tail; same named test. |
| `S051-SC-02D4-STATUS-WAIT-JOIN` `smsg-battlefield-status-wait-join.hex` | `0x02D4` S→C | 39 | Selector 2 with map, opaque joined-queue word and removal timer; same named test. |
| `S051-SC-02D4-STATUS-WAIT-QUEUE` `smsg-battlefield-status-wait-queue.hex` | `0x02D4` S→C | 31 | Selector 1 with distinct average-wait and time-in-queue words; same named test. |
| `S051-SC-04A6-THROTTLED-EMPTY` `smsg-battleground-info-throttled-empty.hex` | `0x04A6` S→C | 0 | Active handler displays its notification without body reads; `active_empty_battleground_handlers_require_empty_bodies`. |
| `S051-SC-02EC-PLAYER-JOINED` `smsg-player-joined.hex` | `0x02EC` S→C | 8 | Joined-player full GUID; same named test. |
| `S051-SC-02ED-PLAYER-LEFT` `smsg-player-left.hex` | `0x02ED` S→C | 8 | Left-player full GUID; same named test. |
| `S051-SC-028C-PVP-CREDIT` `smsg-pvp-credit.hex` | `0x028C` S→C | 16 | Honor word, victim GUID, rank word; `inspect_honor_server_uses_native_mixed_width_reads_not_reference_words`. |
| `S051-SC-02E0-PVP-LOG-ARENA` `smsg-pvp-log-arena.hex` | `0x02E0` S→C | 68 | Arena team blocks, winner branch, and arena score records; `pvp_log_client_empty_and_both_server_record_variants_round_trip_literals`. |
| `S051-SC-02E0-PVP-LOG-BG` `smsg-pvp-log-battleground.hex` | `0x02E0` S→C | 87 | Two battleground score records with unequal objective counts; same named test. |
| `S051-SC-0170-QUEUE-REMOVED-ONE` `smsg-pvp-queue-removed.hex` | `0x0170` S→C | 4 | Raw reason value 1; `pvp_afk_queue_removed_and_empty_handlers_have_exact_layouts`. |
| `S051-SC-0170-QUEUE-REMOVED-ZERO` `smsg-removed-from-pvp-queue-zero.hex` | `0x0170` S→C | 4 | Zero raw reason; `pvp_afk_queue_removed_and_empty_handlers_have_exact_layouts`. |
| `S051-SC-0170-QUEUE-REMOVED-RAW` `smsg-removed-from-pvp-queue.hex` | `0x0170` S→C | 4 | Distinct raw reason `0xA1B2C3D4`; same named test. |
| `S051-SC-03E5-AFK-RESULT` `smsg-report-pvp-afk-result.hex` | `0x03E5` S→C | 11 | Three raw result bytes plus GUID; `pvp_afk_queue_removed_and_empty_handlers_have_exact_layouts`. |
| `S051-SC-046F-PVP-KILL-THREE-U32` `smsg-quest-pvp-kill-three-u32.hex` | `0x046F` S→C | 12 | Quest ID, current kill count, required count (`players_slain` in wowm); `quest_pvp_kill_decodes_exact_three_word_body`. |

## Malformed count regressions

Synthetic build-12340 bodies; each must fail feasibility validation before allocating its counted array.

| Fixture ID / file | Opcode, direction | Length | Expected failure and test |
| --- | --- | ---: | --- |
| `S051-MALFORMED-02E9-TEAMMATE-RESERVE-CARRIER` `malformed-teammate-count-missing-carrier-count.hex` | `0x02E9` S→C | 20 | One teammate record without the required following carrier-count word; returns `CountInfeasible`. `teammate_count_requires_carrier_count_before_reserving_records`. |
| `S051-MALFORMED-02E0-BG-OBJECTIVE-RESERVES-SCORE` `malformed-pvp-objective-count-consumes-later-score.hex` | `0x02E0` S→C | 98 | First battleground score declares ten objectives, but objective bytes plus the minimum later score do not fit; returns truncation. `pvp_objective_count_reserves_later_score_before_allocating_values`. |
| `S051-MALFORMED-02E0-ARENA-OBJECTIVE-RESERVES-SCORE` `malformed-pvp-arena-objective-count-consumes-later-score.hex` | `0x02E0` S→C | 113 | First arena score declares ten objectives, but objective bytes plus the minimum later score do not fit; returns truncation. Same named regression. |
| `S051-MALFORMED-02E0-SC-BG-OBJECTIVE-U32-MAX` `malformed-pvp-bg-objective-count-u32-max.hex` | `0x02E0` S→C | 42 | Minimal battleground log with one score and objective count `u32::MAX`; checked byte feasibility fails before allocation. `maximum_objective_counts_reject_before_array_allocation`. |
| `S051-MALFORMED-02E0-SC-ARENA-OBJECTIVE-U32-MAX` `malformed-pvp-arena-objective-count-u32-max.hex` | `0x02E0` S→C | 57 | Minimal arena log with one score and objective count `u32::MAX`; checked byte feasibility fails before allocation. Same named regression. |

## Malformed arena-name decoder regression

| Fixture ID / file | Opcode, direction | Length | Expected failure and test |
| --- | --- | ---: | --- |
| `S051-MALFORMED-02E0-SC-ARENA-TEAM-NAME-96-CONTENT` `malformed-pvp-arena-team-name-96-content.hex` | `0x02E0` S→C | 128 | First arena name has 96 content bytes followed by NUL, exceeding native 96-byte destination (95 content bytes plus NUL); decoder returns `MissingTerminator` at offset 25 before reading later fields. `arena_team_names_accept_native_capacity_and_reject_capacity_plus_one`. |

## Unresolved research bytes

`unresolved/msg-inspect-honor-server-six-u32-candidate.hex` (32 bytes) records
the discarded six-`u32` interpretation. `unresolved/smsg-quest-pvp-kill-three-u32-candidate.hex`
(12 bytes) is retained as a comparative source literal; wowm, generated
wow_messages, and AzerothCore agree on three `u32`s. Neither unresolved file is
an accepted packet fixture, malformed-input expectation, or read by tests. The
accepted `0x046F` body is 12 bytes; native consumes only the first two words and
does not establish suffix rejection. See the [SPEC-051 dossier](../../../docs/evidence/spec-051-review.md#admitted-codec-rows).

## Evidence limits

The native image and disassembly are identity-bound by SHA-256 in the linked
dossier/cache manifest. Static traces establish the reviewed body operations;
they are not packet captures, runtime execution, generic EOF policy, or hosted
CI/fuzz assurance. Fixture literals are synthetic. The codec tests exercise
public APIs and retain unknown wire octets without applying gameplay rules.
