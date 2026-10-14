# Shared primitive review for build 12340

Mandatory pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Native artifact identity/reproduction: [login dossier](login-native-12340.md).
No native execution/capture claim. Byte fixtures are independent synthetic data.

## Reviewed scalar, GUID and vector helpers

- gtker util/functions/base.rs read_u8/i8/u16/u32/u64/i32/f32 and
  shared.rs read_guid/read_packed_guid/write_packed_guid/packed_guid_size;
  source tests and generated vector2d/vector3d/vector4d codecs in shared.rs.
- AC ByteBuffer.h append<T>/read<T>/integer operators, readPackGUID:387–412,
  appendPackGUID:503–522, ObjectGuid.cpp full and packed stream operators;
  Position.cpp PositionXY/XYZ/XYZO stream operators. Integer words little-endian,
  signed two's complement; full GUID8, packed1+popcount(mask), low-octet first.
  Both GUID readers accept selected zero octets; both writers omit them.
  Canonicalization is deliberate, not byte-for-byte round-trip for all inputs.
- Vector2/3/4 have2/3/4 IEEE754 words (8/12/16). Vector4 fourth word is orientation,
  not a quaternion w component. AC host floating validation/position normalization
  is not raw-word protocol validity. Preserve signed zero/NaN payload/Inf words.
- Native movement flags are low32 then extra16: AC WorldSession.cpp
  ReadMovementInfo/WriteMovementInfo, Object.h MovementInfo; gtker Wrath
  common_movement_3_3_5.wowm and manual MovementInfo. Combined u48 is an exact
  six-byte view, not a reason to add speculative widths or a version abstraction.
- Packed relative vector: AC ByteBuffer.h appendPackXYZ:494–501 and movement
  PacketBuilder::WriteLinearPath; gtker shared.rs vector3d_to_packed /
  packed_to_vector3d. Wire signed11/11/10 quarter-unit components. Reference
  decoder loses signedness and fractional parts by unsigned masks/integer division.
  SPEC-021 regression already freezes word800037FF => units(-1,6,-512).
  Shared primitive preserves raw packed word and exact signed integer units;
  no unchecked f32-to-integer quantizer or spline path policy is added here.
- Packed rotation: AC GameObject.cpp UpdatePackedRotation:2243–2253 and
  Object.cpp BuildMovementUpdate rotation word; gtker Wrath movement_block.rs
  read/write packed_local_rotation and wowm smsg_update_object_3_3_5.wowm.
  Exact eight-byte LE raw word. z occupies bits0..20, y21..41, x42..63;
  signed scales2^20/2^20/2^21 after w-sign canonicalization in AC writer.
  Shared raw type preserves every word; quaternion normalization/conversion
  is not part of codec. No fabricated reject for non-unit raw words.

## Strings and Bool behavior

- AC ByteBuffer.h string/string_view/char* writers append NUL; native CDataStore
  getter0047B480 consumes through NUL or invalidates caller's bounded capacity.
  General WireCString carries bytes excluding first terminator, rejects embedded
  terminator in its constructor. It has no universal256 cap or UTF8 requirement.
  Specific native realm capacity256 is reviewed in SPEC-005.
- gtker base.rs read_c_string_to_vec caps256, may stop without terminator and
  consume/discard another byte; do not copy its hidden cap/acceptance behavior.
- Explicit sized-NUL helper: gtker read_sized_c_string_to_vec(size:u32) subtracts1
  unchecked at zero, allocates before feasibility and parses final byte as Bool
  (accepts01, panics on others). AC Chat.cpp BuildChatPacket writes u32
  string.length()+1 then ByteBuffer NUL string. Native ChatMessageReceived
  0050BE70..0050C3BE reads those selected u32 sizes then exact spans through
  CDataStore getter0047B6B0. Count includes terminator, minimum1, no alignment.
  WireSizedNul stores region excluding final required00, preserving interiorNUL
  and nonUTF8 bytes because explicit count, unlike an unsized CString. Reject
  size0/nonzero final byte through typed errors, never call Bool reader.
- u8/u16-counted binary strings/reports/files in SPEC-002..006 retain exact raw
  bytes, includingNUL; count excludes any terminator. Their field-specific
  wrappers/bounds remain with those messages; no redundant universal String type.
- AC bool extraction is signed-char>0, while gtker Bool8/16/32 panics outside0/1.
  Neither proves universal native Bool semantics. No global Bool coercion,
  validation or mode API. Field owners retain raw width or freeze specific bool
  behavior from their own evidence. Shared scalar methods never panic onFE.

## Packed calendar correction

gtker wow_world_base manual/shared/datetime_vanilla_tbc_wrath.rs treats high
8 bits as year, validates civil ranges and weekday consistency. AC
ByteBuffer.cpp ReadPackedTime:95–108 uses a5-bit year, but discards weekday and
converts through mktime; AppendPackedTime:137–141 uses native-style masks/shifts.
Neither civil-date checking nor host-time conversion is raw wire validation.

Original **WowTime::WowDecodeTime0076C970..0076CA45** inspected:

| Raw bits | Width | Native component | All-ones interpretation |
| --- | ---: | --- | --- |
| 0..5 | 6 | minute | 63 -> -1/unspecified |
| 6..10 | 5 | hour | 31 -> -1 |
| 11..13 | 3 | weekday | 7 -> -1 |
| 14..19 | 6 | zero-based day | 63 -> -1 |
| 20..23 | 4 | zero-based month | 15 -> -1 |
| 24..28 | 5 | year offset | 31 -> -1 |
| 29..30 | 2 | unnamed component | 3 -> -1 |
| 31 | 1 | not read by this helper | raw bit preserved |

Each component is masked, compared to its all-ones value and stored as -1 or raw
integer. No Gregorian validation, weekday recomputation or total-word rejection.
Native encoder0076CA50..0076CAA7 packs the same masks including bits29..30.
PackedCalendarTime therefore accepts **every u32**, preserves bit31 too, offers
raw bit access plus Option<u8> components with all-ones mapped to None. Years
above2030 are not guessed by treating bits29..31 as part of the five-bit field;
unknown two-bit component is not assigned an invented timezone meaning.

## NamedGuid is not a generic native wire primitive

Gtker manual/shared/tbc_wrath_named_guid.rs::NamedGuid::{read,write_into_vec,size}
uses fullGUID and, iff nonzero, an unprefixed UTF8 NUL name. That is **not** the
Wrath chat receiver contract. AC Chat.cpp BuildChatPacket:277–359 writes optional
**u32-sized-NUL** receiver names selected by chat kind and GUID kind, not merely
GUID!=0. Original ChatMessageReceived0050BE70..0050C3BE corroborates:

- monster branches0050C2B4..0050C311 read GUID, test player/pet bit patterns,
  then selected u32 count and exact span;
- battleground-system branches0050C216..0050C25E test player, not pet exemption,
  then selected u32 count and exact span;
- other chat branches have their own independently selected fields.

Do **not** add gtker's NamedGuid helper to shared primitives or treat its absence
as unfinished generic helper research. SPEC-044 owns concrete context-selected
receiver fields using Guid/WireSizedNul. This corrects a false source abstraction,
not an exclusion of native messages or permission to skip full chat research.
SPEC-009 can freeze primitive contracts without inventing a universal record
that native layouts do not share. Complete message/direction/native applicability
review still belongs to SPEC-044, not to a generic GUID parser.

## Counts, IDs and first use

Counts are native field widths with checked arithmetic, remaining-byte feasibility
and fallible reservation. Sentinel/remainder arrays are message-specific layouts,
not speculative generic collection wrappers. Require progress in their owning
codecs and preserve enclosing boundaries. Numeric spell/item/money IDs and masks
get their first concrete semantic types with actual owning messages, not a DBC
catalog or generic parser/type framework in SPEC-009. Framing BE/extended-header
helpers are introduced with SPEC-011's real frame user, not unused here.
