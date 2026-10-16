# SPEC-024 reviewed wire contracts

Target: unmodified WoW 3.3.5a build 12340. Source pins: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native identity and endpoint
findings: [native review](native-review.md). These contracts describe packet
bodies only; world framing remains separate.

| Opcode / direction | Reviewed body | Canonical length | Disposition / evidence |
| --- | --- | --- | --- |
| `023F` S→C | no codec | — | Reviewed catalog-only/nonblocking. AzerothCore slot is `STATUS_NEVER`; no wow_messages declaration or bounded native endpoint. |
| `0240` C→S | no codec | — | Reviewed catalog-only/nonblocking. AzerothCore slot is `STATUS_NEVER/Handle_NULL`; no wow_messages declaration or bounded native endpoint. |
| `046D` C→S | packed mover GUID; `MovementInfo` | `1 + popcount(mover GUID mask) + MovementInfo length` (31–97) | AzerothCore handler and native movement sender establish body. wow_messages empty declaration is corrected; see ORACLE-024-DISMISS. |
| `0476` C→S | empty | 0 | wow_messages declaration, AzerothCore ignored packet argument, and native sender agree. |
| `0477` C→S | empty | 0 | wow_messages declaration, AzerothCore opcode branch, and native sender agree. |
| `0478` C→S | empty | 0 | wow_messages declaration, AzerothCore opcode branch, and native sender agree. |
| `0479` C→S | packed vehicle GUID; signed seat octet | `2 + popcount(mask)` (2–10) | AzerothCore explicit case and native sender override wow_messages full GUID/u8/9-byte candidate. |
| `049B` C→S | packed vehicle GUID; `MovementInfo`; packed accessory GUID; signed seat octet | `3 + popcount(vehicle mask) + MovementInfo length + popcount(accessory mask)` (33–107) | wow_messages and AzerothCore order agree; AzerothCore names seat `int8`; native appends accessory GUID and raw seat octet after common movement body. |
| `049D` S→C | empty | 0 | wow_messages declaration, AzerothCore zero-length writers, and native registered no-read handler agree. |
| `04A5` C→S | no codec | — | Reviewed catalog-only/nonblocking. AzerothCore slot is `STATUS_NEVER/Handle_NULL`; no wow_messages declaration or bounded native endpoint. |
| `04A7` S→C | packed target GUID; `u32 vehicle_id` | `5 + popcount(mask)` (5–13) | wow_messages, AzerothCore writers, and native registered reader agree. |
| `04A8` C→S | full little-endian `u64` vehicle GUID | 8 | wow_messages, AzerothCore reader, and native sender agree. |
| `04A9` C→S | full little-endian `u64` player GUID | 8 | wow_messages, AzerothCore reader, and native sender agree. |

`MovementInfo` is the validated shared build-12340 record from SPEC-018: 30–88
bytes; u32 movement mask, u16 extra mask, timestamp, XYZO, independently
selected transport/pitch/fall/jump/spline fields. Unknown mask bits and float
words remain raw. The only vehicle-added outer field before it is a packed GUID.
A transport GUID nested inside `MovementInfo` remains distinct from that outer
mover/vehicle GUID.

Seat fields are one raw wire octet. API models their AzerothCore `int8`
interpretation as `VehicleSeat(i8)`; every bit pattern including `0x80` and
`0xFF` survives. No seat occupancy, ownership, permission, vehicle policy,
movement eligibility, or gameplay validation belongs in these codecs.

Packed GUIDs decode selected zero octets but re-encode canonically with those
zero octets omitted. Full GUID fields always remain eight bytes. Fixed-width
integers are little-endian. Empty-body decoders reject any trailing byte;
complete message decoders reject trailing bytes for all bodies. Native EOF
behavior is not claimed. Failed reads expose no partial message. Writers reserve
exact output capacity and return owned bytes only on success.

## Independent local fixtures

All expected bytes are hand-frozen and independent of either oracle encoder.
No packet capture is claimed.

| Fixture | File | Bytes | Expected body |
| --- | --- | ---: | --- |
| `S024-046D-CS-MIN` | `dismiss-min.hex` | 31 | Zero packed mover GUID, base 30-byte MovementInfo |
| `S024-046D-CS-FULL` | `dismiss-full.hex` | 97 | Full packed mover GUID; all MovementInfo optional branches, unknown mask bits, raw float words |
| `S024-0476-CS-EMPTY` | `request-exit-empty.hex` | 0 | Empty body |
| `S024-0477-CS-EMPTY` | `request-prev-seat-empty.hex` | 0 | Empty body |
| `S024-0478-CS-EMPTY` | `request-next-seat-empty.hex` | 0 | Empty body |
| `S024-0479-CS-HIGH` | `switch-high.hex` | 4 | Existing reviewed sparse-GUID / negative-seat regression |
| `S024-0479-CS-ZERO` | `switch-zero.hex` | 2 | Existing reviewed zero-GUID regression |
| `S024-0479-CS-FULL` | `switch-full.hex` | 10 | Existing reviewed all-octets regression |
| `S024-0479-CS-NONCANONICAL` | `switch-noncanonical.hex` | 3 | Existing selected-zero GUID input; canonical output is separate |
| `S024-0479-CS-CANONICAL` | `switch-canonical.hex` | 2 | Existing canonical zero-GUID output |
| `S024-049B-CS-MIN` | `vehicle-change-min.hex` | 33 | Zero packed GUIDs, base MovementInfo, seat `-1` |
| `S024-049B-CS-FULL` | `vehicle-change-full.hex` | 107 | Full packed GUIDs, all MovementInfo branches, seat `-128` |
| `S024-049D-SC-EMPTY` | `cancel-aura-empty.hex` | 0 | Empty body |
| `S024-04A5-CS-CATALOG` | — | — | No body fixture; reviewed catalog-only |
| `S024-04A7-SC-ZERO` | `player-data-zero.hex` | 5 | Zero GUID, vehicle id 0 |
| `S024-04A7-SC-MAX` | `player-data-full.hex` | 13 | Full packed GUID, vehicle id `u32::MAX` |
| `S024-04A8-CS-FULL` | `player-enter.hex` | 8 | Full GUID `0x8877665544332211` |
| `S024-04A9-CS-FULL` | `eject-passenger.hex` | 8 | Full GUID `0x0102030405060708` |

Public tests assert independent READ, WRITE, LENGTH, all strict prefixes,
trailing rejection, failure reuse, opcode direction and arbitrary-input
behavior. The noncanonical 0479 case explicitly compares against its separate
canonical output. MovementInfo's conditional branches also have independent
SPEC-018 fixtures and property coverage.
