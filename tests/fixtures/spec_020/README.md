# SPEC-020 completed body contracts and fixtures

Target: unmodified WoW 3.3.5a build12340, Windows x86. Static instruction
review, not execution or captures. All98 rows resolved:80 admitted opcode rows /
81 directions implemented,18 reviewed catalog-only/nonblocking rows without codecs.
[Final contracts](contracts.md) enumerate every admitted field table/direction;
[catalog review](catalog-review.md) records bounded exclusions and opposite MSG
candidates. This dossier retains the four initial fixed-body source/native reviews;
[native-controls.md](native-controls.md) retains four further endpoint traces.
[Computed-opcode correction](native-computed-opcodes.md) admits native00E0
previously missed by literal screening and records remaining-exclusion recheck.
33 public tests and one doctest cover full scope; no fuzz or hosted-CI assurance.

## Source identity

Actual read-only checkout HEADs verified:
- wow_messages fork: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native image SHA256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Cache README/manifest inspected: LLVM18.1.3 full .text, VMA00401000,
  size005DD3B3, Binana722143ab4d4d007e05ca7e40b5403ceabd7f2cbf.

Ran native extractor with every one of98 exact names, `--all-literals
--max-refs 100000`; output includes handler map, function-name candidates and
send-call correlations. Extraction alone is not review. Full literal/context
review initially completed for0194,0257,026A,048A. Subsequent
[full contract review](contracts.md) and [bounded catalog review](catalog-review.md)
close all other rows. Index results alone never establish admission or exclusion.

## Frozen four-row contracts

All multibyte values little-endian. No selectors, counts, optional records,
remainder arrays or input-driven allocations. Complete local decoders reject
all strict prefixes and trailing bytes. Native exact-EOF rejection unknown.
Scalar maxima and zero remain valid syntax regardless of application policy.
All four are C→S only; no server body admitted.

| Opcode / name | Fields in body order | Exact size | Disposition / fixture base |
| --- | --- | --- | --- |
|0194 CMSG_QUESTLOG_REMOVE_QUEST|slot:u8 at0|1|admitted / S020-0194-CS|
|0257 CMSG_AUCTION_REMOVE_ITEM|auctioneer:full Guid at0; auction_id:u32 at8|12|admitted / S020-0257-CS|
|026A CMSG_SET_ACTIVE_MOVER|mover:full Guid at0|8|admitted / S020-026A-CS|
|048A CMSG_REMOVE_GLYPH|glyph socket slot:u32 at0|4|admitted / S020-048A-CS|

wow_messages declarations inspected under `wow_message_parser/wowm/world/`:
`quest/cmsg_questlog_remove_quest.wowm`,
`auction/cmsg/cmsg_auction_remove_item.wowm`,
`client_set/cmsg_set_active_mover.wowm`, `spell/cmsg_remove_glyph.wowm`.
Wrath runtime re-exports resolve to
`wow_world_messages/src/world/shared/cmsg_{questlog_remove_quest,auction_remove_item,set_active_mover}_vanilla_tbc_wrath.rs`
and `world/wrath/cmsg_remove_glyph.rs`. Inspected `read_inner`,
`Message::{size_without_header,write_into_vec,read_body}` and directional traits.
They agree on exact1/12/8/4-byte bodies. No source fixtures attached to0194,
0257,048A.026A source test is tagged1.12 despite generated Wrath test; not a
build12340 capture. Shared `util/functions/base.rs::read_u8_le/read_u32_le/
read_u64_le` uses read_exact + LE conversion; `shared.rs::read_guid` wraps u64.

AC registrations `Server/Protocol/Opcodes.cpp` route each to named handlers;
registrations do not impose gameplay eligibility. Actual readers inspected:
- `Server/Packets/QuestPackets.cpp:113::QuestLogRemoveQuest::Read` reads Slot;
  `QuestPackets.h:182` declares uint8. `QuestHandler.cpp:396` checks quest-log
  membership only after reading. Do not impose MAX_QUEST_LOG_SIZE on wire.
- `Handlers/AuctionHouseHandler.cpp:594::HandleAuctionRemoveItem` reads
  ObjectGuid then uint32 before trial-account/interaction/ownership policy.
- `Handlers/MovementHandler.cpp:780::HandleSetActiveMoverOpcode` reads
  ObjectGuid before comparing caller world/mover state.
- `Handlers/CharacterHandler.cpp:1609::HandleRemoveGlyph` reads uint32 slot
  before MAX_GLYPH_SLOT_INDEX/content checks. Reference calls field glyph;
  native/AC show socket slot, not glyph spell/content ID.
`Entities/Object/ObjectGuid.cpp:76::operator>>` reads uint64, not PackedGuid.
`shared/Packets/ByteBuffer.h:239..261` integer operators delegate to read<T>;
`:351..368` advances sizeof(T) after bounds check and endian conversion.
No disagreement on admitted syntax. Native sender evidence independently agrees.

## Native sender traces

Addresses hexadecimal VAs in full `.text`, not just indexed excerpts:
-0194: `CGPlayer_C__QuestLogRemoveQuest`006D4F80..006D4FF3.
 006D4FAB writes opcode via0047B0A0,006D4FB7 writes one slot byte through
 0047AFE0;006D4FC3 sends. Subsequent branches only destroy local store.
-0257: `Script_CancelAuction`0059DDF0..0059DF53.
 UI/input/funds/list checks can return before packet creation; no shorter body.
 0059DF15 writes opcode,0059DF1F writes full auctioneer (high/low stack words)
 through0047B100,0059DF2B writes auction ID via0047B0A0;
 0059DF3B sends,0059DF46 destroys store. No conditional body fields.
-026A: `CGUnit_C__InitActiveMover`00717C50..00717D83 emits opcode at00717C91,
 full GUID at00717CA6, sends00717CB2. `CGUnit_C__SetActiveMover`
 00729010..00729219 independently emits same shape at0072913B/0072914B,
 sends00729157. Same-mover/null/lookup branches are runtime send policy,
 not empty or alternate body layouts. Old-mover notification is separate02D1.
-048A: `Script_RemoveGlyphFromSocket`005B7660..005B7738 converts UI one-based
 index to zero-based slot, checks local socket6/content policy, writes opcode
 005B770C and one u32 slot005B7715, sends005B7721. No glyph ID tail.

Shared CDataStore writers inspected0047AFE0..0047B032 (one byte),
0047B0A0..0047B0F2 (four bytes),0047B100..0047B159 (eight bytes, low word
then high). They reserve through vtable+0C if necessary, append at cursor+10,
advance by1/4/8, and return. No protocol selector or extra bytes introduced.
Sender006B0B50's forwarding contract is already reviewed in SPEC-019 dossier;
no header bytes belong in these body fixtures.

## Exhaustive literal disambiguation for four admitted rows

Every hit reviewed in full .text surrounding control flow. No index miss is
used as absence proof. Lists below include all10/6/12/3 literal hits respectively.
-0194:006D4F89 is sender.004354C3,0089D866 stack-size operands;
 00685467 object-member offset.0056D544,0056FDF7 feed UI event0081B530;
 005A0577 feeds UI error005216F0.00634309 is sequential static-DB load ID
 between0193/0195.0086FAB3 compares platform error before cleanup via IAT,
 not a packet reader/writer.008F2247 initializes runtime global descriptor.
-0257:0059DF0D sender.004EDB72/004EDC53/004EDD26 pass model geoset range
 bounds01F5..0257 to0082C7C0, not CDataStore.005218D9 passes UI error ID
 to005216F0.005EE039 emits rune UI event0081B530 with format pointer.
-026A:00717C69/00729121 senders.00521A85 is UI referral error005216F0.
 0054ACEE/0054AE2C/0054B8E5/0054B907/0054B9C8/0054B9EA/
 0054CBD4/0054CBFD are arena UI event0081B530, with formatted unit tokens;
 nearby0054CC40 sends distinct02D3, not026A.00728D29 is source-line argument
 to object lookup004D4DB0. Function-name candidates006EE870 and00747F40
 are local mover callbacks, not alternate wire writers.
-048A:005B76EA sender.007FA6AB source-line argument to object lookup004D4DB0;
 009144BA runtime diagnostic with source pointer009144BF and008CFF30 call.

Linear disassembly can decode data as instructions. Static bounded review is
not universal absence proof or native execution. No catalog-only disposition
is asserted here.

## Independent fixtures

Each literal file is synthetic build12340 C→S **body**, no opcode/header.
Independently chosen asymmetric words detect narrowing/full-vs-packed mistakes.
Stable IDs append `-{READ,WRITE,LENGTH,PREFIX,TRAIL,UNKNOWN,BOUNDARY}` to bases.

| File | Fixture ID | Bytes | Expected fields |
| --- | --- | --- | --- |
|quest-remove.hex|S020-0194-CS-RAW|1|slot FE (policy-invalid, structurally valid)|
|auction-remove.hex|S020-0257-CS-RAW|12|auctioneer A123456789ABCDEF; auction ID87654321|
|active-mover.hex|S020-026A-CS-RAW|8|GUID A123456789ABCDEF, full eight bytes|
|glyph-remove.hex|S020-048A-CS-RAW|4|socket slot87654321, no six-slot wire cap|

No scalar maximum-plus-one exists in same-width public input; one extra body
byte tests forbidden tail. Tests also cover zero/max independently, each prefix,
framing/direction, arbitrary bytes, structured raw values and failure followed
by successful parsing. Fuzz infrastructure absent; no fuzz assurance claimed.

## Additional positive endpoints resolved

[Native-controls review](native-controls.md) now freezes033E/033F server
commands,045D client pitch-rate ACK and0518 server collision-height update.
Native instruction traces close formerly positive leads; missing gtker bodies
are documented gaps, not exclusions. Three additional literal files and public
`tests/spec_020_controls.rs` cover exact bytes, all130 MovementInfo shapes,
GUID/counter extremes, scalar bits, all prefixes/tails, direction/framing and
arbitrary/structured properties. Retained proptest seed records a test-only
compact-hex fixture-reader failure, not a production codec defect.

Remaining scope is closed in [final contracts](contracts.md) and
[bounded endpoint review](catalog-review.md). No unresolved row remains.
SPEC-018/019 prerequisites are implemented.

## Remaining independent literal files

These nine files complement the four fixed-request files above and three
files in native-controls.md (16 total). All are synthetic build12340 bodies,
not captures or oracle encoder output. The final-contract table assigns every
opcode to its explicit fixture shape; substitute OP/direction in stable IDs.

| File | Fixture shape / direction | Bytes | Independently chosen values |
| --- | --- | ---: | --- |
|rate-command.hex|S020-OP-SC-RATE-COMMAND|11|P A100000000000023; counter87654321; negative-zero parameter|
|run-command.hex|S020-00E2-SC-RUN-COMMAND|12|same P/counter; metadataFE; negative-zero speed|
|movement.hex|S020-OP-CS-or-SC-MOVEMENT|33|P A100000000000023 then30-byte all-zero M|
|counter-ack.hex|S020-OP-CS-COUNTER-ACK|37|same P/counter then30-byte zero M|
|knockback-command.hex|S020-00EF-SC-KNOCKBACK|23|same P/counter; slots80000000/7FC12345/3F800000/C0000000|
|knockback-update.hex|S020-00F1-SC-KNOCKBACK|49|same P then zero M, same four suffix slots, no counter|
|client-control.hex|S020-0159-SC-RAW-OCTET|4|same P then raw noncanonical trueFE|
|raw-position.hex|S020-00E1-CS-RAW-POSITION|16|x/y/z/o bits80000000/7FC12345/7FA54321/FF800000|
|charm-port.hex|S020-00E0-CS-COMPUTED-CONSOLE|16|x/y/z/o bits3FA00000/C0200000/40700000/80000000; independent native computed sender|

`transition-control.hex` also independently covers the twelve other counter
commands and both time-skip bodies. `pitch-rate-ack.hex` covers every scalar ACK;
`collision-height-update.hex` covers other rate broadcasts. Reuse is explicit
same-field-table evidence, not a claim that opcode directions/layouts follow names.
Every M-bearing kind additionally covers all130 independent SPEC-018 literals,
with independently constructed nested fields, sparse/zero/full outer GUID,
minimum/maximum sizes, every prefix/tail and raw masks/float words. Named
regressions retain all native corrections. Local `make check` passes; no features
exist. Fuzz infrastructure and hosted CI remain unavailable.
