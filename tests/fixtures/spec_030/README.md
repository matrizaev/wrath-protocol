# SPEC-030 provisional spell-body fixtures

All literals are hand-authored from field tables recorded in
[`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md)
and the pinned source contract. They are synthetic representation tests, not
captures. Target is unmodified build 12340; files contain message bodies only,
without opcode or frame headers.

| Fixture ID | File | Message / direction | Bytes | Expected fields |
| --- | --- | --- | ---: | --- |
| `S030-012E-CS-CAST-REQUEST-RAW-TARGETS` | `cast-spell-no-trajectory.hex` | `CMSG_CAST_SPELL`, C→S | 10 | Raw cast flags `FC`; unknown target-mask bit preserved; no trajectory branch |
| `S030-012E-CS-CAST-REQUEST-MOVEMENT` | `cast-spell-movement.hex` | `CMSG_CAST_SPELL`, C→S | 56 | Raw flags, trajectory f32 words, present movement marker, opcode/GUID, and 30-byte `MovementInfo` |
| `S030-012F-CS-CANCEL-RAW` | `cancel-cast.hex` | `CMSG_CANCEL_CAST`, C→S | 5 | counter `FE`, spell ID `0x11223344` |
| `S030-0130-SC-CAST-FAILED-RAW-TAILS` | `cast-failed-details.hex` | `SMSG_CAST_FAILED`, S→C | 6/10/14 each | all 15 source selector octets, plus zero/one/two raw tail words independent of result |
| `S030-0131-SC-SPELL-START-NATIVE-TARGET-128` | `spell-start-all-fields.hex` | `SMSG_SPELL_START`, S→C | 218 | Coexisting object/item/source/destination/string target fields, 128 raw string bytes, and every native suffix group |
| `S030-0131-SC-SPELL-START-NO-OPTIONALS` | `spell-start-no-optionals.hex` | `SMSG_SPELL_START`, S→C | 19 | Empty optional groups and preserved unknown target-mask bit |
| `S030-0132-SC-SPELL-GO-NATIVE-TARGET-128` | `spell-go-all-fields.hex` | `SMSG_SPELL_GO`, S→C | 238 | Two hits, reflect/non-reflect misses, 128 raw string bytes, variable rune cooldown, all native suffix groups and destination trailer |
| `S030-0132-SC-SPELL-GO-NO-OPTIONALS` | `spell-go-no-optionals.hex` | `SMSG_SPELL_GO`, S→C | 21 | Zero hit/miss counts, no suffixes, preserved unknown target-mask bit |
| `S030-0133-SC-FAILURE-PACKED-GUID` | `spell-failure.hex` | `SMSG_SPELL_FAILURE`, S→C | 15 | packed GUID `0x1122334455667788`, raw extra count `FE`, spell ID `0xAABBCCDD`, result `7F` |
| `S030-02A6-SC-FAILED-OTHER-SPARSE-GUID` | `spell-failed-other.hex` | `SMSG_SPELL_FAILED_OTHER`, S→C | 8 | packed GUID `0x0100000000000000`, extra count `02`, spell ID `0x11223344`, result `FE` |
| `S030-0139-SC-CHANNEL-START` | `channel-start.hex` | `MSG_CHANNEL_START`, S→C | 17 | packed GUID `0x0102030405060708`, spell ID `0x11223344`, duration `0x55667788` |
| `S030-013A-SC-CHANNEL-UPDATE` | `channel-update.hex` | `MSG_CHANNEL_UPDATE`, S→C | 6 | packed GUID `0x000000000000AA00`, remaining time `0xFEDCBA98` |

The first 16 `cast-failed-details.hex` lines cover result octets `66`, `65`,
`83`, `82`, `1D`, `1E`, `1F`, `81`, `AC`, `64`, `93`, `36`, `37`, `96`, `B5`,
and unknown `FE`; final three lines prove zero/one/two raw tail words do not
validate against the result selector. Other files contain one body each. The
three target-bearing message fixtures include NUL followed by nonzero bytes in
the fixed 128-byte raw STRING field, with suffixes after the field. Thirteen
public tests in `tests/spec_030.rs` compare independently constructed values
with exact bytes, assert exact lengths, every representative truncation point,
trailing-byte rejection, raw-bit preservation, selector/count boundaries, and
arbitrary-input properties. Proptest covers current decoders; no approved fuzz
target or smoke command exists, so no fuzz assurance is claimed.
