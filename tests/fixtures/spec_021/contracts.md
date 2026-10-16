# SPEC-021 reviewed field contracts

Build12340; wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native image SHA256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
LLVM18 cached .text, Binana `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.
All scalars LE; raw float words and unknown flags retained. Complete local
bodies reject trailers; native exact EOF is not established. No capture claimed.

## Positive native paths

`CGUnit_C__Initialize`742220..742BA3 registers all28 server rows.
Speed callbacks741BC0..741C25 read packed GUID76DC20 then float47B440;
state callbacks741C30..741C80 read only packed GUID. Their nested dispatchers
740A60..740B80 and740BA0..740CD3 select operation from opcode, never read more
body bytes. GUID helper76DC20..76DC7F reads mask then selected octets low-first.
`OnSplineSyncEvent`716940..71699A reads float then packed GUID, opposite speed
order. AC has no0388 operational writer; native receiver agrees with gtker.

| Rows | Native registration callsites | Body | AC operational source |
| --- | --- | --- | --- |
|02FE/02FF/0300/0302|742860/742870/742880/742890|packed GUID, f32|Unit.h653..661 NPC table; Unit.cpp11325..11328|
|0385/0386/0301/0303/045E|7428A0/7428B0/7428C3/7428D3/7428E3|packed GUID, f32|same NPC writer; pitch absent from gtker|
|031A/04D3/04D4/0304|742757/742767/742777/742787|packed GUID|Unit.cpp14514..14516,16535..16537|
|0305/0306/0307/0308|74279A/7427AA/7427BA/7427CA|packed GUID|Unit.cpp16637..16639,16690..16692|
|0309/030A/030B/030C|7427DA/7427EA/7427FD/74280D|packed GUID|Unit.cpp16725..16727; Creature.cpp3359..3361|
|030D/030E/0422/0423|74281D/74282D/74283D/74284D|packed GUID|Creature.cpp3348..3350; Unit.cpp16596..16598|
|0388|742936|f32, packed GUID|no AC writer found; native receiver positive|
|00DD/02AE|742515/742525|monster record below|MoveSplineInit.cpp114..124,160..170|

Canonical state lengths1..9, speed/sync5..13. Corresponding gtker declarations
are movement/smsg/smsg_spline_*.wowm (run speed: smsg_spline_run_speed.wowm).
Shared codecs `world/shared/smsg_spline_*_vanilla_tbc_wrath.rs`, flight speed
`*_tbc_wrath.rs`; flying/gravity/sync are `world/wrath/*.rs`.
Reviewed read_inner/write_into_vec/size agree except031A: gtker erroneously
uses full GUID. AC packed writer and native741C3F override it. Only run speed
has attached source fixture (shared build tags, not native capture).

02C9 C→S: `CGUnit_C__SendSplineDone`71F210..71F2B7 passes02C9 to
71EF80;71EF94 writes opcode,71EFAC writes packed mover GUID,71EFF7 invokes
7164B0..716506 which writes MovementInfo via4F4ED0.71F257 appends u32 spline
counter then71F263 sends. Native selector helpers990370/990420/7151F0 exclude extra ACK counter/
speed for02C9; AC TaxiHandler.cpp204..216 explicitly reads packed GUID,
MovementInfo, counter. gtker cmsg_move_spline_done.wowm:9 and Wrath
read_inner/write_into_vec/size omit outer GUID. Correct canonical length35..101.
Reuse SPEC-018 corrected integer fall-time and physical jump slots A/B.
Fixture base S021-02C9-CS, named missing-prefix regression required.

## Monster records

`OnMonsterMoveEvent`73F590..73F65E reads mover packed GUID,02AE-only transport
packed GUID and seat octet at73F5E7/73F5F5, then ordinary metadata octet73F616.
Dispatch73F64E enters `CGUnit_C__OnMonsterMove`73C8E0..73D29D.
AC MoveSplineInit::Launch/Stop agrees on signed seat before metadata.
Common remainder: XYZ12, spline IDu32, selectoru8.0 normal;1 STOP;2 XYZ12
facing point;3 full GUID8 target;4 float4 angle. STOP skips all movement data
(73CA64..73CA88); moving forms require it. Unknown selector rejected locally
as unsupported layout with raw octet (not inferred NORMAL).

Movement: flagsu32; bit00200000 independently adds animationu8/timeu32;
durationu32; bit00000800 independently adds accelerationf32/timeu32; countu32.
Native73CA8A..73CAE9 and AC MovementPacketBuilder.cpp43..90 agree; integer
time words may have sign bit set. AC mutually exclusive setter policy is not
wire constraint. ENTER_CYCLE00100000 selects no extra fields.

Path flags &00042000 !=0: max(count,1) full XYZ vectors. Otherwise destination
XYZ always, followed by count.saturating_sub(1) packedu32 offsets. Native
73CBCB..73CC07/73CC5A..73CCE1 and73CE07..73CECA establish zero/one/many
branches. Cyclic73CECF..73CF37 copies internal nodes, reads no additional bytes.
AC WriteCatmullRomCyclicPath puts fake point inside count (ground last zero,
flying first); preserve raw node order, do not add/remove fake points locally.
AC normal validated Launch excludes smooth count0; native receive layout still
requires one vector. gtker util/functions/wrath.rs count0 empty branch is wrong
for both path modes. Existing README fixtures retain exact independent vectors.
Packed helper7152B0..715324 sign extends11/11/10 bits; quarter scaling before
midpoint subtraction. AC ByteBuffer::appendPackXYZ quantizes toward zero but
wraps excessive input; local constructor rejects unencodable/nonfinite offsets.

Sizes including count: full4+12*max(n,1); packed16+4*n.saturating_sub(1).
Check byte feasibility before reservation/iteration; no oracle allocation cap.
Zero count distinguished from count1 though both carry one full vector.
`SplinePath` constructors derive positive counts and explicitly represent zero
with its mandatory vector, preventing contradictory raw count/content pairs.
`MovingSpline` construction validates three flag/payload couplings once.
Separate create-object spline layout remains SPEC-026-only.

## Research progress and limits

Extractor executed for all29 exact names with --all-literals --max-refs10000;
outputs and complete literal instruction windows retained under
`/var/tmp/spec021-research/`. [Completed native review](native-review.md) records incidental-hit classification,
ACK/speed selector exclusion and deferred vehicle path74C040→748170→747990.
Positive native receivers/sender establish admission; no row is catalog-only.
No native execution, original server writer, strict native EOF, hosted CI or
fuzz assurance claimed.
