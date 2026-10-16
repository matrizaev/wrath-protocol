# SPEC-021 native endpoint and literal review

Identity, pinned sources, admitted field contracts and exact registration
callsites: [contracts.md](contracts.md). All29 rows admitted:28 S→C,02C9 C→S.
No catalog-only exclusion. Research uses static disassembly, not execution.

## Reproduction and index findings

For each exact name in SPEC-021 scope, run:

```sh
python3 .upstream/native-12340/extract-message-evidence.py "$name" --max-refs 10000
python3 .upstream/native-12340/extract-message-evidence.py "$name" --all-literals --max-refs 10000
```

All29 queries executed in this pass. Focused immediate index gives zero for
all29; function-name index supplies only00DD's73C8E0/73F590. Direct handler map
has one registration for each server row, none for02C9. Full .text fallback
resolves callbacks absent from excerpt index. Relevant send index entries:
71F263 in SendSplineDone is genuine;6B5C6A in SendWho is unrelated (0388 at
6B5633 is stack allocation, not opcode). No missed sender is inferred from a
focused-index miss. Shared movement builder/selector paths are traced below.

## Material nested paths

02C9:71F229→71EF80 writes opcode then packed GUID at71EFAC→76DD00, forwarding
to76DC80's mask writer.71EFBC does not append ACK index:990370..99041F tests
explicit ACK set, excluding02C9.990420..9904DA also excludes02C9; builder's
other gate concerns state, not new fields.7164B0..716506 invokes4F4ED0 for
MovementInfo;7151F0..715261 excludes02C9 from float-tail set. Only caller
71F257 appends final spline counter. Native MovementInfo reader/writer
4F4D40/4F4ED0, shared scalar readers47B340/47B3C0/47B400/47B440 and packed
reader76DC20 retain SPEC-018's integer fall-time and raw physical jump slots.
AC TaxiHandler::HandleMoveSplineDoneOpcode consumes same fields; sanitization,
taxi state and ACK correlation do not become codec policy.

00DD/02AE: deferred vehicle branch is not a second wire layout.
73F633→74C040..74C0DD selects deferred execution through already-decoded
transport/seat and local vehicle state (74BCB0..74BE0E;74BE10..74C034).
748170..7481DB computes remaining bytes from store+10 minus cursor+14,
borrows those bytes through47B6B0, copies exactly that region via47B280 into
new CDataStore, and resets its read position through vtable+1C.747990..7479DB
chooses00DD/02AE from saved transport, then7479C4 calls73C8E0 on copied
suffix. No extra wire selector, optional header or different path parser.
Normal path73F64E calls identical parser directly. Local missing-unit, seat,
vehicle-animation and timing exits are execution/discard policy, not valid
short forms. Cyclic state copies after73CECF read no further body bytes.

Speed/state dispatchers740A60..740B80 and740BA0..740CD3 take parsed scalar
arguments only, not a store/cursor. Jump tables distinguish opcode actions,
not new body branches. Their movement-state setters receive no body handle.
Sync716940..71699A reads float first, then GUID;98B5D0 receives parsed float,
not byte input. Thus missing AC0388 writer does not leave layout ambiguous.

## Exhaustive literal-hit disambiguation

Addresses are hex VAs. Each server row has its registration push listed in
contracts (five bytes before registration call), plus corresponding shutdown
ClearMessageHandler push in742BB0..743100. Those are registration/cleanup,
not body writes. The following accounts for every remaining literal occurrence;
rows with no other hits are0305,031A,0309. Numbers are not presumed opcodes.
Instruction windows were located in complete searchable .text.

| Row | Other hits and interpretation |
| --- | --- |
|02C9|5383C4/538736/53A8BE call BattlenetUI::SendScriptEvent5326D0..5326F1 (script event ID);6DDCB9 calls DisplayError5216F0..5218AC (error ID/table);71F229 genuine sender above;8E23AB source-line argument before allocation8CFF30|
|0388|4DD59C/4DD5C5 are script-function array loop extents;6B5633 stack reservation in SendWho, not its outgoing opcode|
|00DD|4ADB6F JPEG scan-header octet via4ACF40;4F3121 allocation source line;55C10C bound after opcode offset subtractionFFFFFD45 in LFG dispatcher, not00DD case;7479AD deferred receiver replay above;87155F allocation source line;9210C8 allocation source line|
|02AE|5389A6 script event5326D0;587AD6/759E19 object lookup source lines before4D4DB0;73F5D9 genuine transport selector;7479A6 deferred replay;8E7D4A allocation source line|
|04D3|4A7F41 UI allocation/error reporting line;910869 allocation source line|
|04D4|73EEFF movement-event opcode comparison, no body read;99940F allocation byte count (990830..990877 calls allocator and memset), not packet|
|030A|6E7BC4 spell-record identifier;8FA6F6/8FA71E animation data channel via8F9FE0/8FA030, no transport store|
|0306|57323B/7234DC object lookup source lines before4D4DB0|
|0422|740BBC parsed opcode dispatcher;93A0C5 allocation source line|
|0307|74CCB6 object lookup source line|
|030D|497F7B allocation source line;8FA779/8FA78E animation data channel;912777 allocation source line|
|030E|8F3A52 allocation source line;8FA7B5 animation channel|
|030B|48EF0D/4F607D/55DDDD keycode-to-name compare tables;8CACAC/936992 allocation source lines;8FA741/8FA756 animation data channels|
|030C|4034F3/579E53/6CC983 stack reservation;48EF98/4F6108/55DE68 keycode conversion;50FB69/7DBDE8 console keycode value;8CACE3 allocation source line|
|0304|581E83 minimap render stack reservation|
|0423|740C7C parsed opcode dispatcher subtraction|
|0308|526536 stack reservation in unrelated receive dispatch;99F0E3 object offset arithmetic;9D2BB2/9D2CE2 global container initialization sizes|
|0386|4EDB8B/4EDC6C model animation ranges via82C7C0;6F8721 object lookup source line;740B27 parsed opcode selector|
|0385|4DFE1F model component default channel;4EDD3A/4EDD3F/4EDDB3/4EDDC0/4EDDC5 model animation ranges;740A68 parsed opcode selector|
|045E|740B2F parsed opcode selector;765BC0 allocation free/source-line argument76E5A0|
|02FF|50FA41/7DBFF4 keycode offset after integer string parse76F0D0;5B30D7 allocation source line|
|02FE|74A222/74CC79 object lookup source lines|
|0302|8CAC59 allocation source line|
|0303|86A517 Windows message comparison in OsWindowProc;912714 allocation source line|
|0301|890910 character classification/conversion mode;8952D7 numeric formatting mask, neither is packet code|

0300 has89 hits (including registration/cleanup). Remaining87:

- Bit-field transforms:40C1A7/40C24A/40C3C8/40C555/40C622,
  4117DC/41193A. No opcode store or network call; masked300 is bit set.
- LZMA allocation formulas4635DB/46401E; WDataStore allocation bucket sizes
  4661A6/466236/46631F/46637B/46649D/466517.
- UI/model masks489C1C/4A0C9E/4E7569/4E75A2/4E75C7/4E75FE/
  4EA468/4EA563/4EA684/517E42. Keycode tables48EF18/4F6088/55DDE8.
-507460 source-line free argument;51FBC8 screen dimension threshold;
  54F165 format dimension;58A80F array initialization extent.
- Input/camera bit masks5F9833/5F9868/5F986F/5FA1AD/5FA1B4/5FA216/
  5FA317/5FA337/5FA358/5FA3A7/5FA4A0/5FA4A7/5FA4F3/5FA548/
  5FA5B2/5FA5D3/5FA624/602791/602828/60282F/75A5E1.
-61FB33/6D3843 stack reservation;74D1C0/74D665/74E1FA/75006A/7500EF
  combat-log filter masks, not movement opcodes.
-769E7C/76A395/76ACDD display dimensions;781CA8 model object flag mask;
  7B94CD allocation/cache extent passed687660.
-892A19/893ED6/893FA1/89418E/89425C/894FCC/9C4130 x87 control-word/
  numeric formatting operations;9C4629 mathematical table index.
-96A390/96C88C UI default flags;9933F3/993A86 compression format tag/mode.
-9A5336/9A5346/9A534E/9A5356/9A539E/9A53C6/9A5406 are jump-table data
  decoded linearly as far calls, not reachable opcode writers.
-9CD9CA display dimensions;9D2BF2/9D2E82 global container setup sizes.

This is bounded review of matching original client, not proof that no custom
server can use other forms. All scope rows have positive endpoints, so no
absence argument or universal nonexistence claim is used. Native original
server writers and exact EOF policy remain unknown; local complete-body EOF
follows repository contract. No hosted CI/fuzz assurance.
