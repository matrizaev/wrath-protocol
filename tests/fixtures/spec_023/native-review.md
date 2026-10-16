# SPEC-023 native endpoint and catalog-only review

Identity/revisions and final field contracts: [contracts.md](contracts.md).
All21 exact names queried through cached extractor with focused and
`--all-literals --max-refs 10000` modes. Handler map, function-name index,
focused immediate index, exhaustive literal crossrefs and send-call index
compared; all candidates checked against full `.text`, including unnamed code.
Ignored cache `spec-023/literal-contexts.txt` preserves every numeric hit's
instruction window; [literal-review.tsv](literal-review.tsv) records each hit's
classification. No unreviewed positive packet endpoint was excluded.

## Five reviewed catalog-only / nonblocking rows

| Opcode/name | wow_messages | AC | Native bounded finding |
|---|---|---|---|
|01A6 CMSG_TAXICLEARALLNODES|no body/codec/helper/test|Opcodes.h452,cpp553 NULL/NEVER, no body|14 literal hits; allocation/debug line IDs, pet UI event, player error ID and DSP stride. No matched sender/receiver|
|01A7 CMSG_TAXIENABLEALLNODES|no body/codec/helper/test|h453,cpp554 NULL/NEVER, no body|4 hits: allocation line, addon UI event, DB load line, player error ID. No matched sender/receiver|
|01A8 CMSG_TAXISHOWNODES|no body/codec/helper/test|h454,cpp555 NULL/NEVER, no body|59 hits: allocation/free lines, LFG size, UI event/error ID, graphics structure size/offset and memset. No matched sender/receiver|
|0241 CMSG_TAXICLEARNODE|no body/codec/helper/test|h607,cpp708 NULL/NEVER, no body|6 hits: allocation line, squelch error and calendar UI event IDs. Calendar GetEvent's nearby send does not use0241|
|0242 CMSG_TAXIENABLENODE|no body/codec/helper/test|h608,cpp709 NULL/NEVER, no body|4 hits: Comsat error, calendar UI events and allocator/free line. No matched sender/receiver|

All five retained as metadata, no typed codec or fabricated empty fixture.
None relies on NULL/NEVER or index misses alone. Native016F has positive
registration and word reader, so is admitted despite its missing Wrath source.

The misleading player-dispatch hits006E3BA1/006E3BEA/006E3BF1 are arguments
to error presenter005216F0, not transmitted opcodes. Reviewed presenter
005216F0..005218A9 indexes error-text/sound table, formats UI text and returns;
no CDataStore writer/network send. Branch006E3BE3 indexes four error IDs through
006E4428; it does not index packet opcodes. DB loader006337D0's values at
0063443B/4C/5D are diagnostics, loading individual DB stores, not protocol sends.
0241 at005B9413 is UI event0081B530 after independently sending
calendar event query; its name-token correlation is not a taxi endpoint.

## Material indirect/computed producers

Reused and checked original [console registration/dispatch review](../spec_016/native-bootme.md#claimed-console-endpoint-and-indirect-paths)
and [computed console sender correction](../spec_020/native-computed-opcodes.md).
42 direct console registration calls include40 literal names,14-entry table
and CVar route; no taxi clear/enable/show command registered. Missing-name
fallback has no installed sender. This closes that bounded command route,
not arbitrary whole-program absence. Original initialized strings were scanned
and retained as `spec-023/taxi-mount-strings.tsv`: no historical clear/enable
node command names. `taxi` is also a UI/frame label, not proof of a console send.

Positive original taxi producer chains were inspected rather than assuming
absence of literal opcodes closes computed paths:

- `CGTaxiMap::TakeTaxi005914B0..005915D3`: all validation/return branches;
  selected express0059159D calls006D6430, direct005915CA calls006D63A0.
  Both builders serialize fixed opcode operands, no base-plus-offset generation
  of01A6/01A7/01A8/0241/0242. Fare checks and invalid UI slot exits are policy.
- Player interaction006DDD2F calls006D62A0 (0493) and006DDDDE calls006D6320
  (01AC); full-text direct-call search finds these query/enable callsites.
  Status updater006D5130 writes01AA. Their body helpers are full GUID writers,
  not old node-index command builders.
- `Script_SetTaxiBenchmarkMode00517B50..00517BDB` writes0389 then raw byte;
  `CGUnit_C::Dismount007412E0..007413E9` writes0375 then immediately sends;
  special animation0072EC99..0072ECCE writes0171 then immediately sends.
  Shared Send006B0B50 forwards existing store, not opcode-name dispatch.
- Original registered receivers: OnPlayerEvent006E2E90 tables006E41F4/006E4190
  resolve016E→006E343E,016F→006E3468,01A9→006E3305,01AB→006E32E4,
  01AE→006E3326,01AF→006E304F. Five excluded command values have no matched
  receiver or sender. Native unit callbacks0172/03AC read full/packed GUID
  respectively, before presentation exits; these do not admit opposite directions.

The all-function-name mount overlaps are presentation/model/animation routines,
not extra result-body readers; registered callbacks trace to result u32 readers
and no tail. All send calls in correlated unrelated functions (PickupItem,
Calendar GetEvent, CancelAutoRepeat) were disambiguated from UI/error constants.
No guessed opposite direction follows from such correlation.

## Limits and reopening

This is bounded manual static instruction/dataflow review, not a whole-program
formal nonexistence proof, packet capture or native server writer. Linear decode
may contain embedded tables; initialized player jump tables were resolved from
identity-verified PE bytes retained by SPEC-022 and reproduced by
`cache-spec-023-evidence.py`. Native EOF behavior remains unestablished.
AC14-word output and native selector/chunk reader establish chosen mask contract;
custom client DBC replacement is outside unmodified12340 scope.

No remaining concrete untraced wire lead was identified for five exclusions in
these reviewed routes. New native send/receive/capture evidence reopens row.
Codec/fixture denominator is16 admitted rows/directions, not all21 metadata slots.
