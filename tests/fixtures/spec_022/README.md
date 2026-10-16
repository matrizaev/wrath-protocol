# SPEC-022: transfer and teleport evidence

Implemented in `world::messages::transfer` and exercised by
[`tests/spec_022.rs`](../../spec_022.rs):16 opcode slots /17 directional bodies,
plus3 reviewed catalog-only/nonblocking rows with no codecs or guessed fixtures.
[Archived spec](../../../specs/implemented/SPEC-022-world-transfer-and-teleports.md)
and [final contracts](contracts.md) are authoritative. [Native follow-up](native-review.md)
retains original instructions, table bytes, source comparisons and historical
investigations; its former provisional gates are closed by final contracts.

Target build12340, body bytes only, no framing/opcode. **All bytes are independent
synthetic representation fixtures, not native captures or oracle encoder output.**
Directions and field contracts come from inspected source/native code; synthetic
expected bytes do not prove that every application value normally occurs.

## Literal inventory

| Fixture ID | File | Bytes | Fields / status |
| --- | --- | ---: | --- |
| WORLD-TELEPORT-NATIVE-WRITER | [world-teleport-native-writer.hex](world-teleport-native-writer.hex) |32| time11223344,map1,raw u64 zero,XYZO1/2/3/4; native/wow_messages shape, AC24-byte divergence |
| MOVE-TELEPORT-SERVER-TO-CLIENT-BASE | [msg-move-teleport-server-to-client.hex](msg-move-teleport-server-to-client.hex) |33| C5 S→C; mask03 + octets11/33 means GUID00003311; base M flags0,time11223344,XYZO1/2/3/4,integer fall01020304 |
| S022-00C6-CS-NATIVE-PORT | [teleport-cheat-client.hex](teleport-cheat-client.hex) |16| computed native C→S XYZO1.25/-2.5/3.75/-0; opposite S→C reviewed exclusion |
| S022-0157-SC-TWO-WORDS | [bind-zone-reply.hex](bind-zone-reply.hex) |8| ordered raw u32 words11223344/89ABCDEF; native reader, no gtker/AC body agreement |
| S022-02EB-SC-NO-AREA | [binder-confirm.hex](binder-confirm.hex) |8| full GUID8877665544332211, no area tail; native/AC agree, gtker incorrect |

Additional literals in [bodies.tsv](bodies.tsv), each independently hand-selected:

| ID | Bytes | Fields |
| --- | ---: | --- |
| S022-0009-CS |3| raw name58/FF + NUL |
| S022-003E-SC |20| map89ABCDEF + XYZO1.25/-2.5/3.75/-0 |
| S022-003F-SC-ABSENT |4| map89ABCDEF, no transport |
| S022-003F-SC-PRESENT |12| same map, entry11223344, source-map55667788; no presence byte |
| S022-0040-SC-PLAIN |5| map89ABCDEF,reason1,no argument |
| S022-0040-SC-EXPANSION |6| reason7,argumentFE |
| S022-0040-SC-DIFFICULTY |6| reason8,argumentFD |
| S022-0040-SC-UNIQUE |6| reason9,argumentFC |
| S022-00C7-CS |12| sparse P=8800000000330011,counter11223344,timeA1B2C3D4 |
| S022-00C7-SC |38| same P,counterA1B2C3D4,base M time11223344,XYZO1/2/3/4,fall01020304 |
| S022-00DC-CS |0| opcode-only acknowledgment |
| S022-0155-SC |20| XYZ1.25/-2.5/3.75,map89ABCDEF,area11223344 |
| S022-0158-SC |12| full GUID8877665544332211,area89ABCDEF |
| S022-01B5-CS |8| full GUID8877665544332211 |
| S022-0200-SC |4| raw error89ABCDEF, not a closed enum |
| S022-0370-CS |1| raw controlFE, no bool conversion |

Float words derive from exact IEEE-754 encodings3FA00000/C0200000/40700000/
80000000, not numeric casts. Integer/GUID fields use deliberately unequal/high
words. Earlier prose misidentified mask03/11/33 as sparse GUID00330011; bytes
were valid and unchanged. Named public regression freezes correct00003311 and
contrasts sparse mask05 semantics.

## Historical source-divergence candidates

| ID | File | Bytes | Status |
| --- | --- | ---: | --- |
| WORLD-TELEPORT-AC-READER-CANDIDATE | [unresolved/world-teleport-ac.hex](unresolved/world-teleport-ac.hex) |24| AC receiver omits native u64 and misaligns XYZO; not native client encoding; local32-byte decoder rejects it |
| S022-00C7-CS-ALTERNATE-FULL-GUID-CANDIDATE | [unresolved/teleport-ack-full-guid.hex](unresolved/teleport-ack-full-guid.hex) |16| full GUID8877665544332211,counter11223344,timeA1B2C3D4; alternate nonzero-manager branch not admitted for reviewed standard type0 connection |

Filenames preserve research history, not outstanding feature blockers. In
particular,16-byte candidate does not justify guessing packed versus full GUID
from body size; layouts can overlap. Final bounded applicability/disposition
review states reopening conditions without universal nonexistence proof.

## Acceptance matrix and named regressions

Each admitted ID has READ/WRITE/LENGTH/PREFIX/TRAIL/DIRECTION checks through
public codecs and framing.3F prefix4 is independently valid; other representative
strict prefixes fail. Tests cover all256 abort reasons and argument octets,
all256 LFG controls, raw words/float NaNs/infinities/signed zero, GUID0/sparse/full/
selected-zero canonicalization, empty/255/256/8001/70000-byte raw names and NUL
failures, typed nested/read sources, exact sizes and successful calls after
failures. No caller state/output buffer is mutated.

`both_server_movement_bodies_cover_all_130_literal_shapes_and_guid_boundaries`
constructs semantic M fields separately and embeds each SPEC-018 `shapes.tsv`
literal into C5/C7 server bodies with three outer GUID patterns. Independent IDs
are `S022-{00C5,00C7}-SC-S018-MI-SHAPE-*`. Counter/time remain unequal, inner
transport GUID distinct, all nested presence/unknown-bit combinations retained.
Structured nested and arbitrary-input properties supplement these golden cases.

Named source/native regressions:32-byte world teleport, computed C6 client port,
0157 two words,02EB no area, asymmetric C7 counter/time and no-tail worldport,
mask03 GUID interpretation and noncanonical packed GUID output.3 catalog-only
rows0154/0156/032E have evidence assertions, never packet fixtures/codecs.

Local `make check` passes17 public tests plus facade doctest, all existing tests,
architecture guards, nightly formatting, denied-warning Clippy and rustdoc.
Hosted CI/fuzz infrastructure unavailable; property tests are not fuzz assurance.

## Research cache

Pins and precise read/write/size/dispatch locators: [contracts.md](contracts.md)
and [native-review.md](native-review.md). Ignored `.upstream/native-12340/`
preserves identity-verified `client-12340.pe`,30 aligned re-disassembly windows,
initialized table/string bytes, PE mapping, reproducible research script/docs and
verified checksums. No `/tmp` acquisition dependency. Cached artifact is static
evidence only, not an executable dependency or build/test input. Follow
[artifact retention rule](../../../docs/oracles.md#native-artifact-retention).

[Completed implementation plan](../../../.codex/spec-022-implementation-plan.md).
