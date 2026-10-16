# SPEC-020: Movement controls and acknowledgements

Status: implemented. Prerequisites SPEC-018/019 are implemented.

## Delivered scope

All98 assigned opcode rows have final dispositions: **80 admitted wire opcode
rows /81 directions**, with encode and decode for each; **18 reviewed catalog-only
/ nonblocking rows**, with metadata but no guessed codec. Only00B6 is admitted
in both directions. Owning names/aliases and exact numeric inventory remain in
[COVERAGE.md](../COVERAGE.md). No row remains a provisional research classification.

[Final field tables, source/native comparisons and fixtures](../../tests/fixtures/spec_020/contracts.md)
are normative and supersede former source-layout candidates. They enumerate
every admitted opcode/direction, field order/width, nested boundary, length and
correction. [Bounded endpoint review](../../tests/fixtures/spec_020/catalog-review.md)
closes each catalog-only row and unadmitted opposite MSG direction without
claiming universal nonexistence. Missing handlers alone were never exclusions.

Implemented under `world::messages::movement_control`:

| Public payload | Typed kinds / native opcodes | Direction |
| --- | --- | --- |
| ServerCounterCommand | DE DF E8 EA F2 F3 F4 F5 0343 0344 04CE 04D0 |SC|
| ServerRateCommand | E4 E6 02DA 02DC 02DE 0381 0383 045C 0516 |SC|
| SmsgForceRunSpeedChange | E2, including distinct metadata octet |SC|
| ServerMovementUpdate | B6 D9 EC ED F7 02B0 02B1 0341 0342 03AD 04D2 |SC|
| ServerRateUpdate | CD CF D1 D3 D5 D8 037E 0380 045B |SC|
| ClientMovementEvent | B6 02CA 02D1 0346 038D |CS|
| ClientCounterAck | E9 EB F0 04CF 04D1 |CS|
| ClientScalarAck | E3 E5 E7 F6 02CF 02D0 02DB 02DD 02DF 0340 0345 0382 0384 0517 |CS|
| SmsgMoveKnockBack / MsgMoveKnockBack | EF / F1, independent four-float suffix slots |SC|
| SmsgClientControlUpdate | 0159, raw zero/nonzero octet |SC|
| CmsgMoveTimeSkipped / MsgMoveTimeSkipped | 02CE / 0319 |CS / SC|
| CmsgMoveCharmPortCheat / CmsgMoveSetRawPosition | E0 / E1, independently reviewed x/y/z/orientation float words |CS|
| SmsgMoveSetCanTransitionBetweenSwimAndFly / SmsgMoveUnsetCanTransitionBetweenSwimAndFly | 033E / 033F |SC|
| CmsgForcePitchRateChangeAck / MsgMoveSetCollisionHgt | 045D / 0518 |CS / SC|
| CmsgQuestlogRemoveQuest / CmsgAuctionRemoveItem / CmsgSetActiveMover / CmsgRemoveGlyph | 0194 / 0257 / 026A / 048A |CS|

Catalog-only/nonblocking:000D,000E,00C4,00C8,00CC,00CE,00D0,00D2,00D4,
00D6,00D7,02D8,02D9,037D,037F,03AB,045A,04C5. No empty packet,
opaque typed success or fixtures manufactured for these18. F7/02B1/0380
reference client-direction candidates close as reviewed nonblocking directions;
native server bodies remain implemented. Concrete new native evidence reopens
these bounded dispositions. Registration availability is not wire validity.

Excluded: sockets, connection/session orchestration, application conversions,
persistence, simulation, authorization, counter matching and anticheat policy.
No later spec or global typed world dispatch implemented.

## Wire contracts and corrections

Body codecs exclude headers/opcodes. All multibyte fields little-endian.
Packed GUIDs accept selected-zero octets and write canonical masks. Mover GUID,
transport GUID, counters and nested movement records remain distinct values.
MovementInfo conditionals reuse corrected SPEC-018:30–88 bytes, raw u32 fall
time, physical jump slots A/B and four-byte pitch. No event-name/flag consistency
requirement. Counters, floats, GUIDs, masks and unknown scalar bits are lossless.

Counter commands are P/u32 (5–13 bytes); rate commands P/u32/f32 (9–17), with
E2's independent raw u8 (10–18). Movement updates/events P/M (31–97); scalar
broadcasts P/M/f32 (35–101). Counter ACKs P/u32/M (35–101); scalar ACKs
P/u32/M/f32 (39–105). Knockback command P/u32/f32[4] (21–29); broadcast
P/M/f32[4] (47–113). These suffixes are unconditional, independent of M's jump.
Control P/u8 (2–10); time skip P/u32 (5–13); charm-port and raw position exactly16. Initial
assigned request lengths1/12/8/4 are frozen in the initial fixture dossier.

ORACLE-020 records native corrections: EC/ED require outer P; F0/F6/02CF/
02D0/02D1/0345/0382/0384 use P, not full GUID;02CA/0346/038D also require P.
0345 apply tail is native float0/1, not integer Bool32. Other flag ACK tails
are preserved float words too, never normalized.0159 retains noncanonical nonzero
octets. Missing gtker CD/CF/D1/D3/D5/D8/D9/033E/033F/0341/0342/045D/0518
bodies are independently admitted from original native endpoints, with AC
agreement only where an operational path exists. No two-source agreement is
claimed for missing paths. Native EOF behavior and trig labels remain unknown,
not inferred wire restrictions or unresolved layout blockers.

## Review corrections: computed opcodes and error context

[Computed-opcode review](../../tests/fixtures/spec_020/native-computed-opcodes.md)
reopens and admits00E0 C→S. Original registered `charmport` callback004071F0
passes1 into00406F90, which computes `0xC6 + 0x1A`, writes00E0 at00407187,
then XYZ/orientation float words and sends through00406F40→00632B50. Former
literal-only exclusion missed this concrete path. No matching gtker body or
operational AC reader/writer exists; native instructions establish exact16-byte
body without GUID/counter/map/M. Public `CmsgMoveCharmPortCheat` and independent
`S020-00E0-CS-COMPUTED-CONSOLE` bytes/regression implement it. Remaining18
exclusions and omitted MSG directions were rechecked through concrete producer,
arithmetic-selector, deferred and console routes recorded in that dossier;
no further concrete unresolved sender was identified. Bounded static review,
not whole-program proof. No later-spec codec added.

Primitive failure wording now covers both GUIDs and vectors, retaining original
error variant/source. Named public regression verifies00E0/00E1 truncation/tail
diagnostics no longer falsely identify a GUID failure.

## Architecture and failure effects

Canonical owner is `world::messages::movement_control`. Hand-maintained concrete
payloads reuse checked Reader/Writer, Guid/F32Bits/Vector4 and validated
MovementInfo. Typed opcode-kind enums identify independently reviewed equal-field
layouts; they are opcode identities, not permission flags or payload bit enums.
Different layouts stay distinct types. No packet DSL, generator, generic parser,
dynamic registry, dependencies, new byte primitives, lint exceptions or
framing/runtime ownership. Existing dedicated increment types stay available.

No input-driven count/allocation exists beyond GUID8 and bounded M conditionals.
Private fields/typed kinds protect prefix/tail structure; validated M is not
revalidated. Complete decoders reject every strict prefix and forbidden trailing
byte, leave input/caller state unchanged, expose no partial value. Exact checked
length/capacity precedes serialization; returned errors expose no partial output.
No cipher state involved. Errors preserve primitive/M sources and enclosing
movement opcode. Caller framing handles unknown/wrong-direction opcodes before
choosing a typed kind; body APIs do not invent a generic dispatch/opaque fallback.

## Evidence and acceptance

Pinned wow_messages fork `c649e09477528a36472f8c05baff60c0fc7db4d6` and
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Matching definitions,
Wrath/shared runtime readers/writers/size calculations/helpers and source test
provenance reviewed per group and every listed opcode. Exact file/function,
native address, image/disassembly hash and missing-path findings are recorded in
[contracts](../../tests/fixtures/spec_020/contracts.md),
[initial four requests](../../tests/fixtures/spec_020/README.md),
[additional native endpoints](../../tests/fixtures/spec_020/native-controls.md),
[catalog endpoint review](../../tests/fixtures/spec_020/catalog-review.md),
[computed-opcode correction](../../tests/fixtures/spec_020/native-computed-opcodes.md),
[ORACLE-020](../KNOWN-ORACLE-BUGS.md#oracle-020-missing-transition-commands-pitch-ack-and-collision-update)
and [oracle locators](../ORACLE-LOCATORS.md). Static instruction review, no execution
or captures. Synthetic expected bytes test reviewed contracts independently of
oracle encoders, never substitute for native ambiguity resolution.

33 public tests across `tests/spec_020{,_controls,_complete}.rs` plus one doctest:
16 independent literal files, all130 independent SPEC-018 conditional record
shapes for every M-bearing kind, all representative prefixes/tails, GUID zero/
sparse/full/noncanonical, raw float words, counter extrema, distinct opcodes,
framing/directions, failure-then-success and arbitrary/structured properties.
Named regressions cover packed prefixes, float-one flag ACK, raw0159 octets,
run metadata, no-counter scalar updates and unconditional knockback suffix.
Independent catalog metadata snapshot and all98 dispositions reconciled.

Local completion gate: `make check` (nightly format, all-target/all-feature
Clippy with warnings denied, all-feature tests including architecture/doctests,
warning-denied rustdoc), focused architecture/catalog/SPEC-020 tests and
`git diff --check`. No features exist, so no additional feature matrix.
Hosted CI unavailable; fuzz infrastructure absent. Arbitrary-input properties
are not fuzz assurance. These limitations do not claim native EOF or execution.
