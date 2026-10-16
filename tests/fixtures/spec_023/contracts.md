# SPEC-023 reviewed contracts — build 12340

Research pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` (verified HEADs).
Native Windows x86 image SHA256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Static instructions, not execution/captures. Native exact EOF is unknown;
complete local codecs reject tails. No gameplay eligibility restrictions.

## Frozen admission/field table

Every scalar little-endian. Full GUID is eight bytes; packed GUID is mask plus
selected octets, canonical output omits zero octets. Numeric catalogs and status
bytes retain all bits, including unknown values; they select no extra tails.

| Opcode / direction | Body in wire order | Length | Native reviewed endpoint |
|---|---|---|---|
|016E SC|mount result u32|4|006E83BC → OnPlayerEvent006E343E..006E3467 → 00401170 u32 → 006CEDF0..006CEE0C; no selected tail|
|016F SC|dismount result u32|4|006E83CD → 006E3468..006E3491 → 00401170 → 006CEE10..006CEE2C; no selected tail|
|0171 CS|empty|0|0072EC99..0072ECCE writes opcode then sends006B0B50, no body|
|0172 SC|full GUID|8|007426D4 → 0071CB30..0071CB98 full read0047B400 before object/UI exits|
|01A9 SC|display u32; if nonzero: full GUID, nearest node u32; mask14 u32|60 if zero,72 otherwise|006E8741 → 006E3305 → 006D6050..006D628E; nonzero branch006D6075..006D60A8; mask loop006D60AB..006D61AF|
|01AA CS|full GUID|8|006D5130..006D51E6, write006D5196/send006D51A2|
|01AB SC|full GUID, known u8|9|006E8730 → 006E32E4 → 006D5FC0..006D6046; byte006D5FED, nonzero test006D602C|
|01AC CS|full GUID|8|006D6320..006D6397; write006D635D/send006D6369|
|01AD CS|full GUID, source u32,destination u32|16|006D63A0..006D642D; writes006D63DB/E7/F3/send006D63FF|
|01AE SC|reply u32|4|006E8755 → 006E3326..006E334F → 00401170 →006CEE90..006CEEB9; all results stop after word|
|01AF SC|empty|0|006E88A1 →006E304F..006E3076; UI notification only, no reads|
|0312 CS|full GUID, count u32, count node u32|12+4N|006D6430..006D64D1; count006D6478, loop006D6485..6496; no old total-cost word|
|0375 CS|empty|0|007412E0..007413E9, opcode00741343 then immediate send0074134F|
|0389 CS|mode u8|1|00517B50..00517BDB, byte00517B9F/send00517BAB|
|03AC SC|packed GUID|1..9 canonical|00742966 →00741A40..00741AEE, packed helper0076DC20 first; no later body reads|
|0493 CS|full GUID|8|006D62A0..006D6317; write006D62DD/send006D62E9|

Mask width: AC `DBCStructure.h:2248` fixes TaxiMaskSize14;
`PlayerTaxi::AppendTaximaskTo:116..128` writes all14 u32 in increasing order
in both known/all branches. `SendTaxiMenu`'s old reserve expression8*4 is not
wire length. Native consumes eight-byte chunks (two consecutive u32 words),
loop bound from `C9EA9C`; `CGTaxiMap::InitializeGame005938D9..00593904` derives
chunk count as `(TaxiNodes maximum ID >> 6)+1`. This agrees with standard Wrath
448-bit mask; it is not remainder-sized. No custom DBC/context/version support.
Display zero still reads mask, omits GUID/node; nonzero values all select menu.
AC only emits display1; no AC agreement claimed for display0 branch.

Express count derives from owned nodes. Check u32 count conversion, checked4*N
and12+4*N at construction; decoding proves4*N <= remaining before reservation
or iteration. Zero accepted, no route length, fare or node membership policy.
Native UI uses signed positive loop count; no negative-count sender admission
is inferred from invoking low-level writer with invalid application arguments.

## Mandatory source comparison

All15 Wrath declarations in active spec appendix inspected with matching
`read_inner`, `write_into_vec`, `size` (or fixed `SIZE`) and Wrath re-exports.
Paths under `wow_world_messages/src/world/shared/` use suffix
`_vanilla_tbc_wrath.rs`, except dismount/cancel/benchmark `_tbc_wrath.rs`;
express and enable are `world/wrath/cmsg_activatetaxiexpress.rs` and
`cmsg_enabletaxi.rs`. All have zero attached applicable message tests.
`.wowm` paths remain in owning spec. Historical dismountresult declaration and
`shared/smsg_dismountresult_vanilla.rs` are Vanilla-only, not Wrath agreement.
Original receiver above independently admits its4-byte Wrath body.

AC `Handlers/TaxiHandler.cpp` reviewed in full: status query27..33,
SendTaxiStatus35..58, query60..83, menu85..108, learn127..150,
discover152..163, express165..201, activation272..300, reply302..310.
GUID requests/replies, single/express order and empty new-path agree.
`MiscHandler.cpp::HandleCancelMountAuraOpcode1475..1494` reads nothing;
`HandleSetTaxiBenchmarkOpcode1580..1588` reads raw u8, zero/nonzero policy.
`MovementHandler.cpp::HandleMountSpecialAnimOpcode816..822` reads nothing and
writes full GUID; `Unit.cpp::Dismount10589..10591` writes packed GUID.
`ObjectGuid.h` full stream operators delegate u64, `ByteBuffer.h` scalar
operators use LE append/read; packed helpers reviewed under SPEC-009/021.
No matching exercised AC mount-result/dismount-result writer exists; tables
alone do not prove bodies. Native reads resolve gap without claiming agreement.
All21 AC `Opcodes.h` and `Opcodes.cpp` rows inspected; NULL/NEVER not exclusions.

Corrections: gtker SHOWTAXINODES's unconditional GUID/node and remainder array
miss zero branch/fixed mask. Closed mount/reply enums and Bool byte lose unknown
metadata; local newtypes/raw bytes retain it. Old express total-cost declaration
belongs1/2, not Wrath. No ongoing generator, oracle dependency or speculative helper.

## Research artifacts and bounded exclusions

Ignored `.upstream/native-12340/spec-023/` holds per-name extractor results
(all literals, focused references, handler/symbol/send indexes), complete literal
context screening and function windows. Existing SPEC-022 original tables
`player-low-selectors`006E41F4 / `player-low-targets`006E4190 resolve all six
player callbacks above. Full `.text` searched, not just named handler excerpts.
See [native review](native-review.md) for every literal and five reviewed
catalog-only/nonblocking command rows. Positive016F was admitted, not excluded.

Independent fixture base for each admitted row:
`S023-OPCODE-{CS,SC}-BRANCH-{READ,WRITE,LENGTH,PREFIX,TRAIL,UNKNOWN,BOUNDARY}`.
Literal bodies and branch matrix: [README](README.md). These are hand-derived,
not captures or oracle output. Fuzz infrastructure absent; arbitrary/structured
properties do not claim fuzz assurance. Reopen exclusions on concrete new wire
evidence; bounded review never proves universal nonexistence.
