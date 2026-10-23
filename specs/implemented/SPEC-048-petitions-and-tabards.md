# SPEC-048: Petitions, charters and tabards

Status: **implemented and archived**.

Owner: `world::messages::guild::petition`. This spec covers all 16 owned opcode slots and 19 evidenced message directions for build 12340. It does not claim native packet-boundary/EOF behavior, captures, server-policy validity, hosted CI, or fuzz assurance.

## Scope and resolved rows

| Opcode | Message | Direction | Body / public type |
|---|---|---|---|
| `0x01BB` | `CMSG_PETITION_SHOWLIST` | C→S | full NPC GUID; `CmsgPetitionShowlist` |
| `0x01BC` | `SMSG_PETITION_SHOWLIST` | S→C | NPC GUID, `u8` count (0–10), six-`u32` entries; `SmsgPetitionShowlist` |
| `0x01BD` | `CMSG_PETITION_BUY` | C→S | NPC GUID + native petition record; `CmsgPetitionBuy` |
| `0x01BE` | `CMSG_PETITION_SHOW_SIGNATURES` | C→S | full item GUID; `CmsgPetitionShowSignatures` |
| `0x01BF` | `SMSG_PETITION_SHOW_SIGNATURES` | S→C | two GUIDs, petition ID, `u8` count, GUID/`u32` entries; `SmsgPetitionShowSignatures` |
| `0x01C0` | `CMSG_PETITION_SIGN` | C→S | charter GUID + raw `u8`; `CmsgPetitionSign` |
| `0x01C1` | `SMSG_PETITION_SIGN_RESULTS` | S→C | two GUIDs + raw `u32`; `SmsgPetitionSignResults` |
| `0x01C2` | `MSG_PETITION_DECLINE` | C↔S | one full GUID; `MsgPetitionDecline` |
| `0x01C3` | `CMSG_OFFER_PETITION` | C→S | raw `u32` + two GUIDs; `CmsgOfferPetition` |
| `0x01C4` | `CMSG_TURN_IN_PETITION` | C→S | GUID-only or GUID + five raw `u32`; `CmsgTurnInPetition` |
| `0x01C5` | `SMSG_TURN_IN_PETITION_RESULTS` | S→C | raw `u32`; `SmsgTurnInPetitionResults` |
| `0x01C6` | `CMSG_PETITION_QUERY` | C→S | raw petition-cache key + full GUID; `CmsgPetitionQuery` |
| `0x01C7` | `SMSG_PETITION_QUERY_RESPONSE` | S→C | native petition record; `SmsgPetitionQueryResponse` |
| `0x01F2` | `MSG_TABARDVENDOR_ACTIVATE` | C↔S | one full vendor GUID; `MsgTabardVendorActivate` |
| `0x02C1` | `MSG_PETITION_RENAME` | C↔S | petition GUID + raw NUL-terminated name; `MsgPetitionRename` |
| `0x038F` | `SMSG_OFFER_PETITION_ERROR` | S→C | active native GUID handler; `SmsgOfferPetitionError` |

`0x038F` is not catalog-only: native `CGPetitionInfo::InitializeGame` registers a message-specific handler which reads one GUID and performs a name-cache lookup. No AzerothCore game sender or wow_messages body declaration was found; that source absence does not override native evidence.

## Accepted wire invariants

- Integers are little-endian. GUID fields are full 8-byte values, not packed GUIDs. Client-direction opcode constants use `u32`; server-direction constants use `u16`. The same-layout bidirectional `Msg` types expose separate `CLIENT_OPCODE: u32` and `SERVER_OPCODE: u16` constants.
- `SMSG_PETITION_SHOWLIST` count field is `u8`; each entry is six raw `u32` words (24 bytes). For safe consumption by build 12340, accepted count is `0..=10`, so exact body length is `9 + 24*n` and maximum is 249 bytes. Native `OnPetitionShowList` writes the received count into a fixed ten-record array before `ShowPetitionList` clamps the count; values above ten can overrun that array and are rejected at decode, construction, and encoding.
- `SMSG_PETITION_SHOW_SIGNATURES` count is `u8`; each signature is full signer GUID + raw `u32` (12 bytes). Exact length is `21 + 12*n`, `0 <= n <= 255`.
- Native `CGPetition::Pack`/`Unpack` record is: `u32` ID, owner GUID, title CString, body CString, seven `u32` words, `u16` genders, three `u32` words, ten independent choice CStrings, MUID `u32`, charter type `u32`. Field names and exact order are documented in the [native review](../../tests/fixtures/spec_048/native-review.md#petition-record-used-by-0x01bd-and-0x01c7).
- Petition title/body/choice native destination capacities are 256/4096/64 bytes including NUL. Maximum content is 255/4095/63 bytes. Public record fields use `PetitionTitle`, `PetitionBodyText`, and `PetitionChoiceText`, whose private representations enforce these bounds at construction; length and encode paths recheck them defensively. Strings remain raw bytes; no UTF-8 conversion or guild/arena-name validation occurs. Record lengths are 74–5,054 bytes; buy body adds vendor GUID and is 82–5,062 bytes.
- `CMSG_PETITION_QUERY` starts with a raw `u32` petition cache key and then a full callback/item GUID. The wowm label `guild_id` is not promoted to application semantics.
- `CMSG_TURN_IN_PETITION` has exactly two native lengths: 8-byte GUID-only and 28-byte GUID plus five raw `u32` words. All-ones sentinel words are ordinary values; no selector or sentinel validation is added.
- Petition results, charter type, signature extras, emblem words, offer word, query key, and unknown list fields remain raw and lossless.
- `MSG_PETITION_DECLINE` and `MSG_TABARDVENDOR_ACTIVATE` use one same-layout `Msg` type in both directions. Petition-decline GUID meaning is direction-dependent. Rename body is an unbounded raw CString at the wire layer: native `GetString` uses a 96-byte local action buffer and clears it on overflow, but emits no parse error and the handler has no later fields. Codec preserves longer CStrings; gameplay name policy is excluded.
- Count feasibility is checked against remaining bytes before allocation/iteration. Showlist count is capped at ten by the supported client's fixed storage; signature count retains the full `u8` range 0–255. Complete-body methods use local readers/writers, reject truncation and trailing bytes, and return no partial output; exact trailing policy is library API behavior, not a native EOF finding. A `WireCString` allocation error can follow internal cursor advancement; message decoders use private local readers, expose no progress, and retry from the original body on a new reader.

## Architecture and implementation

The fixed root family is `world::messages::guild`; petition bodies live directly in `src/world/messages/guild/petition/mod.rs` and are re-exported from `guild/mod.rs`. This follows canonical family ownership; the earlier candidate path `world/messages/petition` is superseded. Petition codecs reuse the owning `GuildError` rather than introducing duplicate `PetitionError`.

Shared `Reader`/`WireCString` helpers were extended only for actual petition use: NUL scanning with a required suffix, and NUL scanning with both a NUL-inclusive wire limit and required suffix. Existing `Writer`, `Guid`, and checked length/error primitives are reused. No dependency, generator, framing logic, application adapter, socket/session runtime, or reference-code dependency was added.

## Evidence and source comparison

Native client identity, all 19 direction traces, handler registrations, field order/capacity evidence, all 363 exhaustive literal-hit counts/dispositions, and four-source comparisons are recorded in the [native/source dossier](../../tests/fixtures/spec_048/native-review.md). All 16 slots have supported bodies; none is catalog-only. Independent literal lengths, stable test IDs, branch purpose, and non-capture status are in the [fixture index](../../tests/fixtures/spec_048/README.md).

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`; wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`. Native control flow is decisive. For `0x01BC`, native `OnPetitionShowList` (`0x006D69F0`, loop `0x006D6A26..0x006D6A83`) writes the untrusted count to ten-record storage before the later clamp in `ShowPetitionList` (`0x005A22EB..0x005A22F5`); accept at most ten. The generated wow_messages reader permits 255, while AzerothCore emits one or three. Other confirmed source differences include ten CStrings versus wowm's ten-byte query-response array; native `u32` charter type versus generated enum narrowing; native petition buffer maxima versus generated body caps/UTF-8 strings; and the five-word turn-in tail absent from wowm/generated codec. ORACLE-048 is recorded in [KNOWN-ORACLE-BUGS.md](../KNOWN-ORACLE-BUGS.md).

## Fixtures, tests, and remaining limits

The runtime opcode catalog marks all 16 slots implemented with reviewed directions; `tests/fixtures/spec_010/catalog.tsv` is synchronized, and `tests/spec_010.rs` verifies successful resolution for all 19 message directions. There are 26 independent synthetic `.hex` fixtures, including a maximum 255-signature literal with independently specified entries. `tests/spec_048.rs` has eleven public integration tests for exact field reads, separately constructed exact-byte writes and lengths, both same-layout MSG directions, all fixture prefixes and forbidden suffixes, valid 8-byte turn-in prefix, zero/two/ten showlist counts, zero/two/255 signature counts, and maximum-plus-one counts, petition string capacities and maximum-plus-one constructor inputs, rename CStrings at 95/96 content bytes, unknown raw values, and arbitrary-input stability. Property tests supplement exact fixtures; no fuzz target or native capture exists.

Completion does not imply native transport boundaries, generic EOF behavior, AzerothCore gameplay policy, hosted CI, or fuzz assurance. Local gate results are recorded in `docs/bootstrap.md` and the implementation plan.
