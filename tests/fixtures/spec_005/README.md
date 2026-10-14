# SPEC-005: realm request, footer and advertised-build cases

Status: **native contract reviewed; public codecs and exact-byte regressions implemented**.
Build 12340, login protocol 8, complete packets including opcode 10. Synthetic
bytes independently assembled from field arithmetic, not captures or encoder
output. Request C→S; replies S→C.

| ID | File | Bytes | Expected public fields |
| --- | --- | --- | --- |
| REALM-REQUEST | [request.hex](request.hex) | 5 | raw request word 0 |
| REALM-EMPTY-ZERO | [empty-zero.hex](empty-zero.hex) | 11 | declared body 8, raw header 0, zero records, footer bytes 00 00 |
| REALM-EMPTY-AC | [empty-ac.hex](empty-ac.hex) | 11 | same fields, footer bytes 10 00 |
| REALM-ADVERTISED-BUILD | [advertised-build.hex](advertised-build.hex) | 32 | declared body 29, raw header 0, one record, footer 10 00; record fields below |

Advertised record, 21 bytes:

| Field | Expected value |
| --- | --- |
| realm type / locked / flags | 0 / 1 / 04 (SPECIFY_BUILD) |
| raw name / address, excluding NUL | `41` (A) / `31 3a 32` (1:2) |
| population word | 3F800000 (1.0) |
| character count / category / realm ID | 2 / 1 / 7 |
| advertised version / build | 3.3.5 / 12340, five bytes `03 03 05 34 30` |

Length field excludes opcode and its own u16. Reply length is
`11 + sum(12 + name_bytes + address_bytes + selected_build_bytes)`.
Both footer values must survive byte-identical re-encoding; do not normalize to
reference's zero constant or reject AC's footer. This preserves opaque metadata,
not application interpretation. Original native reader preserves these words.
Do not resolve addresses, validate game-content IDs, or interpret population
through reference's lossy named bucket type.

For these positives assert each public field, independent constructed writes,
exact lengths, every strict prefix and forbidden trailing data. Additional
[native cases](native-cases.md) fix unequal multi-realm records, raw non-UTF8,
other flags/locked octets, nonfinite population words, string255/256, protected
footer failures, signed-zero population bits and u16 maximum body. The public
SPEC-005 test suite exercises the reviewed positive and malformed cases; fixture
counts do not substitute for review or tests. [Original native evidence](../../../docs/evidence/login-native-12340.md)
records exact reader/helpers, artifact identity and two-source comparison.

## Source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/login/cmd_realm/client.wowm`,
  `server.wowm:283–309` and both protocol-8 tests;
  `wow_login_messages/src/logon/version_2/cmd_realm_list_client.rs`,
  `version_8/cmd_realm_list_server.rs`, `write_into_vec`, `read_inner`, `size`;
  `version_8/realm.rs`, record read/write/size and SPECIFY_BUILD presence helper.
  Order/count/selected-build widths agree. Server reader ignores size and both
  padding words; writer always emits zero footer, losing a nonzero input.
  One attached protocol-8 fixture advertises build 5875, not a 12340 capture.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/apps/authserver/Server/AuthSession.cpp`,
  `AuthSession::InitHandlers`, `ReadHandler`, `HandleRealmList:730–844`: request
  boundary is five bytes; post-BC writer emits u8 type/locked/flags, names, f32 population,
  u8 count/category/realm ID, selected version u8/u8/u8/u16; raw footer 10 00;
  u32 zero header and u16 record count; u16 body size excludes first three bytes.
  `ByteBuffer::operator<<(std::string_view)` appends NUL. Server lock, realm
  eligibility, endpoint choice and advertised-build policy are not codec rules.

[Owning plan](../../../.codex/spec-005-implementation-plan.md).
