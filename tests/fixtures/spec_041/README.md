# SPEC-041 selected gossip fixtures

Synthetic independent body literals for two native-reviewed SPEC-070
provisional codecs. Target is unmodified WoW 3.3.5a build 12340; no frame
headers or captures. Native review is in
[`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md).
Pinned sources: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` and
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Public tests are in
[`tests/spec_041.rs`](../../spec_041.rs).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S041-017B-CS-GOSSIP-HELLO-FULL-GUID` | `gossip-hello-guid.hex` | 8 | `CMSG_GOSSIP_HELLO`, C→S, `0x017B` | Full GUID `0x0102030405060708`; native sender, AzerothCore reader, wowm declaration and fixed-width codec agree. |
| `S041-017E-SC-GOSSIP-COMPLETE-EMPTY` | `gossip-complete-empty.hex` | 0 | `SMSG_GOSSIP_COMPLETE`, S→C, `0x017E` | Empty body; native receiver reads no payload, AzerothCore sends size zero, wowm declaration and fixed-size codec agree. |

The hello fixture is the literal little-endian u64 value, hand-authored
independently of oracle encoders. Its public test checks exact decode/encode,
length, every strict prefix and trailing-byte rejection. The empty notification
test checks zero-byte decode/encode and rejects a nonempty body. Arbitrary-input
properties cover both decoders; this is not fuzz assurance. Only these two
SPEC-041 bodies are provisionally implemented; remaining owner rows and full
SPEC-041 compatibility are incomplete.
