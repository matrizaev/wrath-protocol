# SPEC-020 bounded catalog and opposite-direction review

Pins, native image/disassembly identity and toolchain: [contracts.md](contracts.md).
This is static bounded endpoint review, not execution, captures or universal
nonexistence proof. Final disposition of each of the18 rows below is
**reviewed catalog-only / nonblocking**; retain metadata, no guessed empty codec,
opaque typed success or body fixture. New concrete wire evidence reopens row.

## Sources and native routes

Exact-name searches of pinned wow_messages .wowm, generated Wrath/shared codecs,
helpers/tests found no body or runtime implementation for these18. AC game-source
search found only Opcodes.h assignments and Opcodes.cpp registrations, no body
reader/writer. Registrations are NULL inbound or server metadata; neither source
absence nor STATUS is used alone to conclude exclusion. Exact pairs are listed
in COVERAGE.md and original owning scope table, with pinned source line locators.

Reran/viewed all-literal extractor corpus for all owned names, max-refs100000.
For each excluded row, handler map and opcode/function-name overlaps reveal no
matching endpoint. Reused and reviewed original lower registration, dispatcher,
transport and indirect console paths from [SPEC-017 bounded review](../spec_017/native-catalog-review.md)
and [SPEC-016 BOOTME review](../spec_016/native-bootme.md):
006B0B80→00631FA0 registers explicit opcode/callback,00631FE0 dispatches existing
callbacks or skips unhandled stores,00464F50 connection switch contains no branch
for these18. Eight nonstatic registration callsites resolve to unrelated opcodes,
not arbitrary computed selectors. Complete CGUnit registration00742220..00742BA3
has actual controls/updates (including D9/0341/0342), none of these18.
Console00769100/00768900/007658A0 and CVar00767680 do not synthesize arbitrary
opcodes from names. However, registered callbacks can compute opcodes: the
former00E0 exclusion missed `charmport`004071F0→00406F90, which computes00E0
and sends four floats. It is now admitted, not among these18. See
[computed-opcode correction and producer recheck](native-computed-opcodes.md).
Original command table/fallback routes plus concrete callback/producer review,
not a generic resolver's absence, support the remaining bounded dispositions.
006B0B50/00632B50 forward existing stores rather than manufacture packet opcodes.

Shared outgoing builders007413F0/0071F0C0/0071EF80 are parameterized; therefore
checked actual movement producers006ED0F0..006ED72F and006EF860..006F0A99,
transport callback006EB0B0, raw-position00407520, active-mover00729010 and
metadata senders. Queued internal event numbers are not opcode literals.
Generic allowlists mentioning D7/02D8/02D9 do not construct those messages:
009904E0 has predicates only, and007413F0's D7..DA comparisons permit generic
callers but provide no producer. No unresolved concrete indirect producer was
identified; predicates alone are not admitted packets.

## Literal screening and material disambiguation

Full literal corpus includes unrelated small numbers, embedded tables decoded
as instructions, stack sizes, strides and shift counts. Screened all direct
0047B0A0 word-write calls with last push since prior call/return, including
register-backed immediate assignment within60 instructions. No last-argument
candidate writes any of these18. This screen previously missed computed00E0;
it is not sufficient exclusion evidence without actual producer dataflow. Also screened movement-builder calls and their
literal-producing callers (opcode is not always last pushed argument). This is
bounded dataflow review, not whole-program constant propagation. Material call
contexts are summarized below; unconnected arithmetic/compare/stride values do
not become wire operands merely through numeric equality.

| Opcode / exact catalog name | Literal hits | Reviewed non-wire observations |
| --- | ---: | --- |
|000D CMSG_MOVE_CHARACTER_CHEAT|698|No registration/name route or word-writer candidate.006ECEA8/006F108D queue internal turn-stop event13; resulting network opcode BE, not000D. Tracking-state comparisons00721FA8/0072907F and bit shifts are local state. Correlated active-mover sends are026A/02D1; Disable sends are distinct opcodes, not13.|
|000E SMSG_MOVE_CHARACTER_CHEAT|437|No registration/name route or word-writer candidate.006EF1CE shifts extra flags14 (swim/fly permission), not opcode; unit animation/equipment type14 and geometry shifts are not transport selectors.|
|00C4 MSG_MOVE_TOGGLE_LOGGING|65|492521 initializes local field; repeated ECX=C4 followed by REP MOVSL copies310-byte records.4AD230→4ACF40 allocates JPEG working state;583672→4C4E10 sound lookup;6473C8 is expected DB field count;6D61BB→5216F0 UI error.741E89/742121 feed object update-field callback registration4D5BA0/4D5C40, not6B0B80.8CADBE/8D77D0/927834/9451BE are string/source/allocator arguments, no wire writer.|
|00C8 MSG_MOVE_TOGGLE_FALL_LOGGING|85|Sound structures initialize C8 locals;4EFC74/5E32D0 clear C8-byte buffers.703C9D/703DC0 UI errors;741D01/741FF1 are update-field callback loops, not message registration.6FD23E caps local trajectory iteration at200.855482 and85ED20 callers use200-sized graphics buffers; tail allocator/source/error args are unrelated.|
|00CC MSG_MOVE_SET_RUN_SPEED_CHEAT|25|Stack reservations dominate.5875E8 UI error;5ADC0F object lookup diagnostic, equipment-set actual send distinct opcode;871528 allocation;8E65FE buffer clear;8EF61A/90DAB2 allocator source lines.|
|00CE MSG_MOVE_SET_RUN_BACK_SPEED_CHEAT|3|587539 UI error;770EF7 allocator argument;7FD294 is linear decode OUT data, not packet creation.|
|00D0 MSG_MOVE_SET_WALK_SPEED_CHEAT|68|Calendar D0-byte buffers, source-line allocation arguments and local cache flags;40346B allocation;79EED9 object allocation diagnostic.73EDCB compares switch extent D0 after subtracting02DD, not opcodeD0.|
|00D2 MSG_MOVE_SET_SWIM_SPEED_CHEAT|5|46C327 allocator/source,5EF7CC object lookup/source;7FB630 and remaining data are not word writers.|
|00D4 MSG_MOVE_SET_SWIM_BACK_SPEED_CHEAT|41|645ED8/6481D8 expected DB field count;741DED/7420A9 update-field callback,755B3B object lookup;78D458/7DA5E4/7DAA37 allocation;834904 buffer clear;922506 allocator source.|
|00D6 MSG_MOVE_SET_ALL_SPEED_CHEAT|5|46D180 allocator source;572EE6 object lookup/source;8E6AA7 allocator;902F32 local exception state.|
|00D7 MSG_MOVE_SET_TURN_RATE_CHEAT|11|46C35D/46D19D allocator source;4F57BB passes countD7 into4F56C0, which copies20-byte records and loops (004F56C0..004F5713), not serializer;59788E lookup/source;91AB67/921091 allocator source.74144B is generic range predicate, no originating packet.|
|02D8 CMSG_MOVE_START_SWIM_CHEAT|23|537D81 UI event ID to530C60;68FDF7/690170/6A1B79/6A1D00 buffer clears;92B8DF allocator source;9D2EA2 platform error;99050D allowlist predicate only.|
|02D9 CMSG_MOVE_STOP_SWIM_CHEAT|3|535A11 UI error5216F0;9364D9 allocator/source;990514 allowlist predicate only.|
|037D MSG_MOVE_SET_FLIGHT_SPEED_CHEAT|0|No literal, registration, named or concrete indirect producer.|
|037F MSG_MOVE_SET_FLIGHT_BACK_SPEED_CHEAT|2|6F14E0/728D6C both source-line arguments to object lookup4D4DB0.|
|03AB CMSG_MOVE_SET_RUN_SPEED|1|46ABF8 passes source line03AB and source pointer into allocator8D02B0, not serializer.|
|045A MSG_MOVE_SET_PITCH_RATE_CHEAT|0|No literal, registration, named or concrete indirect producer.|
|04C5 CMSG_GM_REMOVE_ACHIEVEMENT|1|91080D source-line argument to allocator8CFF30. Script_RemoveTrackedAchievement005B48D0..005B490A removes local tracking; no packet creation/send.|

Counts are index observations, not sufficiency proofs; source contexts/dispatch
supply classification. Numeric grouping of data-as-instructions is not assumed
executable control flow. Source/allocator helpers4D4DB0,8CFF30 and8CFFF0,
memset40BB80 and UI-error5216F0 have previously reviewed non-network behavior.
Retained18 dispositions were rechecked against concrete computed/deferred
movement producers and console callback branches in the linked correction
review. No further concrete unresolved producer was identified. No payload
bytes invented for these rows. Debug/custom/other-build clients are not covered.

## MSG directions without native client endpoints

SC admission for EC/ED/F1/02B0/0319/03AD/04D2/037E/045B and all new SC
CD/CF/D1/D3/D5/D8/D9/0341/0342/0518 comes from original receivers plus AC
writers where available. `msg` alone does not establish CS. For F7/02B1/0380,
reviewed pinned gtker body/dispatch claims both directions; AC inbound is
server-only or Handle_NULL and operational writes are ACK broadcasts. Original
full-literal indexes contain only registration/shutdown or unrelated constants,
no client opcode writer; shared outgoing producer tables and scalar-tail selector
never emit these three values. Thus their CS declaration candidates are closed
as reviewed nonblocking directions, not guessed codecs. SC bodies remain admitted.
B6 has independent original006EFAE0 sender and00742240 receiver and remains
bidirectional. Generic movement forwarders do not synthesize any of the omitted
MSG values. Reopen opposite-direction admission on concrete build12340 producer,
receiver, capture or unresolved material indirect path.
