# SPEC-017 partial fixture dossier

Synthetic, independently hand-written build-12340 world **body** literal;
not a native capture or oracle output. Two-source/native comparison:
[active SPEC-017](../../../specs/SPEC-017-queries-and-template-responses.md)
(`0x04F6/0x04F7` review). The remaining query opcodes have no accepted local
fixtures and no completed codec.

| ID | Opcode / direction | Body | Length | Expected value / branch |
| --- | --- | --- | --- | --- |
| S017-04F6-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL} | 04F6 C→S | empty | 0 | no fields; nonempty body trailing |
| S017-04F7-SC-TIME-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY} | 04F7 S→C | [`ui-time-response.hex`](ui-time-response.hex) | 4 | time `0x12345678` |

Source pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Original client SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Original writer `0x00548760..0x005487C5` sends opcode only; registered
receiver `0x0052B765` dispatches through `0x00526530` to `0x00526E8C`,
which reads u32 via `0x0050F420`. AzerothCore
`MiscHandler.cpp::HandleWorldStateUITimerUpdate` and
`MiscPackets.cpp::UITime::Write`, plus wow_messages
`world/wrath/{cmsg,smsg}_world_state_ui_timer_update.rs::{read_inner,write_into_vec,size_without_header}`
provide server read/write and secondary codec evidence. The empty body and
four-byte word agree; native reader EOF policy is unknown. Complete local
body decoding rejects trailing bytes under shared contract. Time values
are preserved without application clock validation.
