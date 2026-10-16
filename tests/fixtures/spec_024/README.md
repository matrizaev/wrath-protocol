# SPEC-024 vehicle-message evidence

Target: unmodified WoW 3.3.5a build 12340. Source revisions, per-row
comparisons, wire decisions, native endpoint review and independent-byte
provenance are recorded in:

- [Reviewed body contracts and fixture matrix](contracts.md)
- [Pinned wow_messages/AzerothCore comparison](source-review.md)
- [Native build-12340 endpoint/literal review](native-review.md)

Hex files are hand-frozen expected bodies, not oracle-generated outputs,
network captures, native-client execution, or evidence of server acceptance.
`tests/spec_024.rs` exercises public READ, WRITE, LENGTH, every strict prefix,
trailing rejection, canonicalization, direction/framing, post-failure reuse,
all 256 signed seat octets in both seat-bearing codecs, and arbitrary-input
properties for each implemented message. The three reviewed
catalog-only rows intentionally have no body fixtures or codecs.

## Fixture index

| ID | File | Bytes | Independent body observation |
| --- | --- | ---: | --- |
| `S024-046D-CS-MIN` | [dismiss-min.hex](dismiss-min.hex) | 31 | Zero packed mover GUID + base MovementInfo; minimum admitted body length |
| `S024-046D-CS-FULL` | [dismiss-full.hex](dismiss-full.hex) | 97 | Full packed mover GUID + all conditional MovementInfo branches and unknown mask bits |
| `S024-0476-CS-EMPTY` | [request-exit-empty.hex](request-exit-empty.hex) | 0 | Exact empty request |
| `S024-0477-CS-EMPTY` | [request-prev-seat-empty.hex](request-prev-seat-empty.hex) | 0 | Exact empty request |
| `S024-0478-CS-EMPTY` | [request-next-seat-empty.hex](request-next-seat-empty.hex) | 0 | Exact empty request |
| `S024-0479-CS-HIGH` | [switch-high.hex](switch-high.hex) | 4 | Sparse high-octet GUID, seat -2 |
| `S024-0479-CS-ZERO` | [switch-zero.hex](switch-zero.hex) | 2 | Zero GUID, seat -1 |
| `S024-0479-CS-FULL` | [switch-full.hex](switch-full.hex) | 10 | Every GUID octet selected, seat -2 |
| `S024-0479-CS-NONCANONICAL` | [switch-noncanonical.hex](switch-noncanonical.hex) | 3 | Selected zero GUID octet; decodes zero GUID and emits canonical two-byte form |
| `S024-0479-CS-CANONICAL` | [switch-canonical.hex](switch-canonical.hex) | 2 | Canonical zero GUID and seat -2 |
| `S024-049B-CS-MIN` | [vehicle-change-min.hex](vehicle-change-min.hex) | 33 | Zero packed outer/accessory GUIDs, base MovementInfo, seat -1 |
| `S024-049B-CS-FULL` | [vehicle-change-full.hex](vehicle-change-full.hex) | 107 | Both GUIDs full, all MovementInfo branches, seat -128 |
| `S024-049D-SC-EMPTY` | [cancel-aura-empty.hex](cancel-aura-empty.hex) | 0 | Exact empty notification |
| `S024-04A7-SC-ZERO` | [player-data-zero.hex](player-data-zero.hex) | 5 | Zero packed target GUID, vehicle ID 0 |
| `S024-04A7-SC-MAX` | [player-data-full.hex](player-data-full.hex) | 13 | Full packed target GUID, vehicle ID `u32::MAX` |
| `S024-04A8-CS-FULL` | [player-enter.hex](player-enter.hex) | 8 | Full GUID `0x8877665544332211` |
| `S024-04A9-CS-FULL` | [eject-passenger.hex](eject-passenger.hex) | 8 | Full GUID `0x0102030405060708` |

`023F`, `0240`, and `04A5` are reviewed catalog-only/nonblocking dispositions:
no expected packet bytes are invented. Decoder fuzz infrastructure and a
reproducible fuzz smoke run do not yet exist; arbitrary-input property tests are
not fuzz assurance.
