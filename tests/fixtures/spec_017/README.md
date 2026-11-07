# SPEC-017 fixture dossier

Synthetic, independently constructed build-12340 world **body** literals;
not native captures or oracle output. Two-source/native comparison:
[archived SPEC-017](../../../specs/implemented/SPEC-017-queries-and-template-responses.md).
25 admitted opcode rows /26 bodies, including both0216 directions. Eight
[reviewed catalog-only / nonblocking rows](native-catalog-review.md) have no
codec or invented payload fixture. Exact instruction ranges, pins, source gaps
and receiver-based decisions appear in owning spec. Final item/inspect contracts
supersede earlier provisional research states. Fixture IDs below expand to READ/WRITE/LENGTH/
PREFIX/TRAIL/BOUNDARY assertions unless noted.

| ID | Opcode / direction | Body | Length | Expected value / branch |
| --- | --- | --- | --- | --- |
| S017-0050-CS-FULL-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY} | 0050 C→S | [`name-request.hex`](name-request.hex) | 8 | full GUID 0x0102030405060708, zero and maximum valid |
| S017-005A-CS-PAGE-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL} | 005A C→S | [`page-text-request.hex`](page-text-request.hex) | 12 | key 0x1234, full GUID 0x0102030405060708 |
| S017-005B-SC-MISSING-{READ,WRITE,LENGTH,PREFIX,TRAIL} | 005B S→C | [`page-text-missing.hex`](page-text-missing.hex) | 4 | high-bit marker, no tail |
| S017-005B-SC-EMPTY-PRESENT-{READ,WRITE,LENGTH,PREFIX,TRAIL} | 005B S→C | [`page-text-present.hex`](page-text-present.hex) | 9 | key 0x1234, empty present text, next key 0x12345678 |
| S017-0147-SC-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY} | 0147 S→C | [`instance-lock-warning.hex`](instance-lock-warning.hex) | 9 | raw milliseconds 0x12345678, mask 0x89ABCDEF, final octet 0xA5; zero/max accepted |
| S017-01CE-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL} | 01CE C→S | [`empty.hex`](empty.hex) | 0 | no fields; nonempty body trailing |
| S017-01CF-SC-TWO-WORDS-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY} | 01CF S→C | [`query-time-response.hex`](query-time-response.hex) | 8 | raw server time 0x12345678, reset interval 0x98BADCFE |
| S017-02E2-CS-FULL-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY} | 02E2 C→S | [`area-spirit-healer-request.hex`](area-spirit-healer-request.hex) | 8 | full GUID 0x0102030405060708; zero and maximum valid |
| S017-04F6-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL} | 04F6 C→S | [`empty.hex`](empty.hex) | 0 | no fields; nonempty body trailing |
| S017-04F7-SC-TIME-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY} | 04F7 S→C | [`ui-time-response.hex`](ui-time-response.hex) | 4 | time `0x12345678` |

## Item-template and inspect-update continuation literals

All IDs below expand to READ/WRITE/LENGTH/PREFIX/TRAIL/UNKNOWN/BOUNDARY.
`tests/spec_017.rs` and `tests/spec_017_inspect.rs` separately construct expected
public values. Native image SHA-256 and both mandatory pins/functions are in
owning spec. Original receiver establishes syntax; no original server sender
or capture claimed for negative item counts/high inspect bits. Local exact EOF
is not a claim about native EOF. No UTF-8/content-membership restrictions.

| ID base | Opcode/direction | File / independent derivation | Length | Fields/branch |
| --- | --- | --- | --- | --- |
| S017-0058-SC-PRESENT |0058 SC|[item-present.hex](item-present.hex)|443|Key12345678, three raw words, A/BB/empty/FF names, 21 full-width words, count2, unequal signed stats, complete scaling/damage/resistance/five-spell/description/links/three-socket/seven-word tail. Final holiday ABCDEF07. |
| S017-0058-SC-ZERO |0058 SC|[item-zero.hex](item-zero.hex)|427|Same template, count0, no stat records. |
| S017-0058-SC-NEGATIVE |0058 SC|[item-negative.hex](item-negative.hex)|427|Same template, count80000000 interpreted i32::MIN, no records; bit31 does not select billions of stats. |
| S017-0058-SC-MISSING |0058 SC|[template-missing.hex](template-missing.hex)|4|Marked key92345678, no template. |
| S017-0115-SC-EMPTY |0115 SC|[inspect-empty.hex](inspect-empty.hex)|5|Zero packed GUID/mask, no slots. |
| S017-0115-SC-HIGH-MASK |0115 SC|[inspect-high-mask.hex](inspect-high-mask.hex)|5|Outer FFF80000 retained, no slot bodies for high13 bits. |
| S017-0115-SC-SPARSE |0115 SC|[inspect-sparse.hex](inspect-sparse.hex)|41|GUID0100000000000008, mask80040001; slots0/18, IDs-1/MIN; enchantments0/15 and1 (present zero); raw u16/GUID/u32 tails. |
| S017-0115-SC-FULL |0115 SC|Independent literal13-byte prefix and53-byte record repeated19 times in `inspect_all_slots_and_all_submask_bits_independent_maximum_fixture`|1020|Full GUID, full outer mask, every enchantment bit0..15, all19 slots and terminal word. No production encoder used to build expected bytes. |

0058 derivation: present minimum421 = key4 + class/subclass/sound12 + four
NULs4 +21 words84 + count4 + scaling8 + damage24 + resistances28 + delay/
ammo/range12 + spells120 + bonding4 + description NUL1 + links64 + sockets24
+ final28. Fixture adds four name bytes, two description bytes and16 stat bytes:
443. Zero/negative omit16 =>427. After count require8*N + minimum313-byte
suffix before allocation. Named count-feasibility regression mutates count to
1/11/i32::MAX with insufficient bytes and requires typed truncation; signed
-1/-2/MIN retain no records. Structured11/23-record cases do not impose local
cache's ten-record storage limit. Unknown/high catalog words and float payloads
survive, including level8102030B, trigger81000004, school89ABCDEF.

0115 derivation: prefix packed GUID3 + mask4; slot0 =4+2+4+2+3+4=19;
slot18 =4+2+2+2+1+4=15; total41. Maximum =9+4+19*(4+2+32+2+9+4)=1020.
Selected-zero GUID fixtures canonicalize; raw high bits and signed IDs survive.
GUID mismatch/null-cache discard paths never create short wire alternatives.
Fixed optional arrays bound loops to19/16, no wire-count allocations.

Final local full gate: `make check` passes;63 focused fixture/property tests
(56 query +7 inspect/catalog),13 architecture tests. Hosted CI/fuzz infrastructure
remain unavailable. No native execution or capture assurance.

## Template and item-name reply literals

All bodies below are hand-written, not oracle encoder output. Native/AC and
wow_messages pins/functions/conflicts are frozen in owning spec's reviewed
response-contract section. High-bit missing fixture is shared across three
opcodes, not a generic response codec. IDs expand to READ/WRITE/LENGTH/PREFIX/
TRAIL/UNKNOWN/BOUNDARY. Local complete decoding rejects tails; native EOF
behavior remains unknown. Raw strings have no inferred UTF-8/255-byte cap.

| ID base | Opcode/direction | File | Length | Expected fields |
| --- | --- | --- | --- | --- |
| S017-02C5-SC-PRESENT | 02C5 S→C | [item-name-present.hex](item-name-present.hex) | 11 | item 12345678, FF/41 name, full inventory word 89ABCDEF |
| S017-005F-SC-PRESENT | 005F S→C | [gameobject-present.hex](gameobject-present.hex) | 150 | key 12345678, raw type FFFFFFFF, display 10203040, unequal four names, I/C/U strings, 24 distinct data words 01020301..01020318, float 7FC00001, six unequal quest words ending FFFFFFFF |
| S017-0061-SC-PRESENT | 0061 S→C | [creature-present.hex](creature-present.hex) | 93 | key 12345678, unequal names, S/I strings, flags 80000001, type FFFFFFFF, family 89ABCDEF, rank 10203040, two credits/four models, floats 7FC00001/80000000, leader FE, six quests and final movement 98BADCFE |
| S017-{02C5,005F,0061}-SC-MISSING | each S→C | [template-missing.hex](template-missing.hex) | 4 | key 12345678 with high bit set; no template/string/inventory tail |

Named regressions: `item_name_response_inventory_is_u32_not_u8`,
`gameobject_response_has_twenty_four_data_words_and_full_wrath_tail`,
`creature_response_preserves_family_word_leader_octet_and_final_movement`,
`template_response_high_bit_not_remaining_length_selects_missing`.
Public tests use separately constructed present/missing values; all strict
prefixes, missing-NUL, extra bytes, invalid constructor high bits, zero/max
unmarked keys, present-empty/long raw strings and structured/arbitrary inputs.
No fuzz assurance or native capture claimed.

## Name and corpse reply branch literals

| ID base | Opcode/direction | File | Length | Expected fields |
| --- | --- | --- | --- | --- |
| S017-0051-SC-MISSING | 0051 S→C | [name-missing.hex](name-missing.hex) | 4 | packed GUID 0x0100000000000008; result 3; no tail |
| S017-0051-SC-PRESENT | 0051 S→C | [name-present.hex](name-present.hex) | 11 | same GUID, result zero, raw FF name, empty realm, FA/FB/FC catalogs, declined zero |
| S017-0051-SC-DECLINED | 0051 S→C | [name-declined.hex](name-declined.hex) | 21 | same prefix, declined A5, names A/empty/BC/raw FE/D |
| S017-0216-CS-EMPTY | 0216 C→S | [`empty.hex`](empty.hex) | 0 | no body writes |
| S017-0216-SC-MISSING | 0216 S→C | [corpse-missing.hex](corpse-missing.hex) | 1 | zero result only, no unknown word |
| S017-0216-SC-FOUND | 0216 S→C | [corpse-found.hex](corpse-found.hex) | 25 | result 1; map 12345678; XYZ bits 3F800000/80000000/7FC00001; corpse map 89ABCDEF; unknown 10203040 |

These independent synthetic literals expand to READ/WRITE/LENGTH/PREFIX/TRAIL/
BOUNDARY cases. Tests exhaust 1..255 result/declined octets, selected-zero GUID
canonicalization, all representative strict prefixes, all five selected strings,
raw catalog values, long names and arbitrary/structured inputs. Native receive
ranges `006357D0..006359D6` and `005266F2..005267D7`, native empty-request
sender `00524AB3..00524AE1`, source pins and both mandatory oracle comparisons
appear in owning spec's reviewed-contract sections. No capture or native exact
EOF claim. Missing-NUL/truncation and trailing bytes return typed errors without
caller state changes. Fuzz infrastructure remains absent.

## Additional independent literals

| ID base | Opcode/direction | File | Length | Expected fields |
| --- | --- | --- | --- | --- |
| S017-02C4-CS-FIXED | 02C4 C→S | [item-name-request.hex](item-name-request.hex) | 12 | u32 item 0x12345678, full GUID 0x0102030405060708 |
| S017-0056-CS-FIXED | 0056 C→S | [item-request.hex](item-request.hex) | 4 | item entry 0x12345678; no Vanilla GUID tail |
| S017-005E-CS-FIXED | 005E C→S | [gameobject-request.hex](gameobject-request.hex) | 12 | entry 0x12345678, full GUID 0x0102030405060708 |
| S017-0060-CS-FIXED | 0060 C→S | [creature-request.hex](creature-request.hex) | 12 | entry 0x12345678, same full GUID |
| S017-017F-CS-FIXED | 017F C→S | [npc-text-request.hex](npc-text-request.hex) | 12 | text key 0x12345678, same full GUID |
| S017-0243-CS-FIXED | 0243 C→S | [item-text-request.hex](item-text-request.hex) | 8 | full GUID 0x0102030405060708 |
| S017-0244-SC-PRESENT | 0244 S→C | [item-text-present.hex](item-text-present.hex) | 11 | zero selector, full GUID, raw FF text then NUL |
| S017-0244-SC-MISSING | 0244 S→C | [item-text-missing.hex](item-text-missing.hex) | 1 | result 1, no tail; all nonzero octets share structure and retain bits |
| S017-04B6-CS-FIXED | 04B6 C→S | [corpse-map-request.hex](corpse-map-request.hex) | 4 | raw word 0x12345678 |
| S017-04B7-SC-FIXED | 04B7 S→C | [corpse-map-response.hex](corpse-map-response.hex) | 16 | float words 3F800000, 80000000, 7FC00001, FF800000 |

Item-name request 02C4: native constructor `009CB6E0..009CB6FC`, field stores
`00675F08..00675F17`, sender `00668AD0..00668B73` and exercised call
`0067C469..0067C46C` select u32 + full GUID. Both pinned AC
`HandleItemNameQueryOpcode` and shared wow_messages
`cmsg_item_name_query_vanilla_tbc_wrath.rs` read/write/size agree; no attached
reference test. Public fixture, all prefixes, trailing data, zero/max, frame/
direction and arbitrary/structured properties implemented. Response not claimed.

Native cache constructors choose opcode and GUID-presence flag, then individual
SendSingleQuery functions write the selected request body (details in spec).
0056 has no GUID; 005E/0060/017F have full GUID after u32; 0243 is full GUID
only. AC operational reads and pinned wow_messages read/write/size agree.
04B6 sender writes one word; 04B7 registered native switch branch reads three
float words plus fourth, matching AC writer and wow_messages declaration.
Item-text zero/nonzero native branch establishes selector behavior; AC emits
zero and one only, while wow_messages rejects other octets despite identical
native no-tail structure. Neither reference's UTF-8 conversion nor short length
cap becomes native validity. Tests also cover long 8001-byte text, present
empty text, all nonzero results, raw extreme IDs/GUIDs and IEEE-754 words.
Public codec tests now total 43; local `make check` passes. Fuzz infrastructure
and hosted CI remain unavailable; these literals are not native captures.

Source pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Original client SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Original writer `0x00548760..0x005487C5` sends opcode only; registered
receiver `0x0052B765` dispatches through `0x00526530` to `0x00526E8C`,
which reads u32 via `0x0050F420`. AzerothCore
`MiscHandler.cpp::HandleWorldStateUITimerUpdate` and
`MiscPackets.cpp::UITime::Write`, plus wow_messages
`world/wrath/{cmsg,smsg}_world_state_ui_timer_update.rs::{read_inner,write_into_vec,size_without_header}`
provide server read/write and secondary codec evidence. The empty body and
four-byte word agree; native reader EOF policy is unknown. Complete local
body decoding rejects trailing bytes under shared contract. Time values
are preserved without application clock validation.

Area spirit healer request derives from native sender
`CGGameUI__SetAreaSpiritHealer` `0x00523EB0..0x00523F73`, opcode writer
`0x0047B0A0` and full GUID writer `0x0047B100`. AC
`MiscHandler.cpp::HandleAreaSpiritHealerQueryOpcode:1640–1660` reads full
ObjectGuid; pinned wow_messages `cmsg_area_spirit_healer_query.wowm` and
shared `cmsg_area_spirit_healer_query_vanilla_tbc_wrath.rs` read/write/size
full GUID. Client UI sends only nonzero GUID; local wire codec accepts zero.
Second native literal remains unclassified; exact EOF unknown.

Instance lock warning derives from native registration `0x006E8BFF` →
`OnPlayerEvent` switch `0x006E2F93..0x006E2FAA` → branch
`0x006E38F4..0x006E3923`, with two LE-u32 reads via `0x00401170`
and one byte read via `0x00464560`. Pinned AC `Maps/Map.cpp:2104–2110`
writes uint32 timeout, uint32 mask, uint8 final field; pinned wow_messages
`queries/smsg_instance_lock_warning_query.wowm` and Wrath codec
`smsg_instance_lock_warning_query.rs::{read_inner,write_into_vec,size_without_header}`
agree on nine bytes. The AC-chosen timeout and final zero are policy, not
native constraints. Other literal occurrences have not been exhaustively
traced; this fixture is synthetic, not a capture. Native exact-EOF unknown.

Name request derives from original cache constructor `0x009CB770..0x009CB791`, full-GUID
writer/send `0x00668CE0..0x00668D93`; pinned AC
`QueryPackets.cpp::NameQuery::Read` consumes full GUID and pinned wow_messages
`queries/cmsg_name_query.wowm` plus shared
`cmsg_name_query_vanilla_tbc_wrath.rs` read/write/size eight bytes.
No count or conditional fields. Full source findings and limitations in owning spec.

Server-time request derives from original `CGQuestLog__EnterWorld`
`0x005E6FA9..0x005E6FD7` and `CGQuestLog__Update` `0x005E6D79..0x005E6D9F`
(opcode-only sends). Reply derives from registered callback
`CGQuestLog__OnQueryTimeResponse` `0x005E08A0..0x005E08E0` (two u32 reads).
Pinned AC `QueryPackets.cpp::TimeQueryResponse::Write` and
`QueryPackets.h::TimeQuery::Read` agree with pinned wow_messages shared
`cmsg_query_time_vanilla_tbc_wrath.rs` and
`smsg_query_time_response_tbc_wrath.rs`; existing wow_messages response
fixture is Vanilla-only, so not a Wrath independent byte fixture.

Page request bytes derive from full-GUID writer `0x00668F00..0x00668F74`,
constructor `0x009CB800..0x009CB81E`; pinned wow_messages
`queries/cmsg_page_text_query.wowm` and shared `cmsg_page_text_query_tbc_wrath.rs`,
AC `QueryHandler.cpp::HandlePageTextQueryOpcode` read key + full GUID. Response
missing/ordinary branches derive from original `ReceivePageText` `0x006352A0` →
`PageTextCache_C__AddItems` `0x0067E570..0x0067E73C` →
`PageTextCache_C__Unpack` `0x0098E4D0`; supplemental TrinityCore 3.3.5
`92127cd6252edb96fbfa36540db0eba17d0031fa`
`QueryPackets.cpp::QueryPageTextResponse::Write:98–106` writes high-bit-only
missing body. Pinned AC emits ordinary-key policy text on missing content; pinned
wow_messages `smsg_page_text_query_response.wowm` and shared Rust codec
assume unconditional text/next word and a 264-byte reader cap. Neither restriction
is native wire validity. Text is raw bytes, not automatically UTF-8; fixtures
are synthetic contract tests, not captures. Native EOF behavior is unknown;
complete local decoders reject tails. Fuzz infrastructure remains absent.
