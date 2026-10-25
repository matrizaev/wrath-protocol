# SPEC-057 unresolved candidate bodies

These synthetic bodies were created for a provisional `SMSG_FORCE_ANIM` codec
and are retained only to document that discarded candidate. They are not
accepted valid-wire fixtures, malformed-wire examples, native captures, or
proof of the message body.

Native registration maps `SMSG_FORCE_ANIM` to the `Packet_SMSG_UNKNOWN_1240`
stub at `0x00714B20`. Its reviewed path reads a GUID and calls bounded
`CDataStore::GetString` into a 512-byte local, then returns without using either
value or performing an animation action. No paired native sender, wowm
`SMSG_FORCE_ANIM` declaration, or matching AzerothCore body writer was found.
The no-op stub does not establish a codec contract; see
[`docs/evidence/spec-057-review.md`](../../../../docs/evidence/spec-057-review.md#catalog-only-dispositions).

| File | Candidate bytes | Withdrawn interpretation |
| --- | ---: | --- |
| `force-anim.hex` | 10 | Full GUID plus one-byte `A` and NUL |
| `force-anim-empty-string.hex` | 9 | Full zero GUID plus empty NUL string |
