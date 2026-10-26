# SPEC-058 Warden outer-body fixtures

These six independent literals specify only the opaque `encrypted_data` body
remainder for build 12340. They are synthetic representation fixtures, not
captures or encrypted command vectors. Their expected values are byte arrays;
no oracle encoder generated them.

## Evidence and chosen contract

Pinned sources: native Windows x86 build-12340 PE SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages fork
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

- **S→C `0x02E6 SMSG_WARDEN_DATA`:** native `ReceiveWardenData`
  `0x007DA850–0x007DA8BF` compares the message ID to `0x02E6` at
  `0x007DA854`, computes `m_size - m_read` at `0x007DA86E–0x007DA877`,
  passes that length to `GetDataInSitu` (`0x0047B6B0`) at
  `0x007DA87A–0x007DA880`, then passes pointer and length to the active module
  callback at `0x007DA899–0x007DA8A5`. `WardenClient_Initialize`
  `0x007DA8C0–0x007DA92C` registers opcode and handler at
  `0x007DA901–0x007DA917`.
- **C→S `0x02E7 CMSG_WARDEN_DATA`:** native
  `WardenClient::OurLibrary::Data` `0x007DAAB0–0x007DAB70` writes opcode
  `0x02E7` through the four-byte writer `0x0047B0A0` at
  `0x007DAAE9–0x007DAAF5`, then iterates the supplied length and copies each
  supplied byte through the one-byte writer `0x0047AFE0` at
  `0x007DAAF6–0x007DAB12`, before calling `ClientServices__Send`
  `0x006B0B50` at `0x007DAB19–0x007DAB24`.
- Pinned wowdecomp Win32 `WoW/Source/Game/GameClient/Win32/WardenClient.cpp`
  `ReceiveWardenData` at lines 686–701 corroborates remainder receive;
  `WardenClient::OurLibrary::Data` at lines 757–767 corroborates supplied-byte
  send. This reconstruction is secondary evidence, not a substitute for native
  instructions.
- Pinned AzerothCore `WorldSession::HandleWardenDataOpcode`,
  `src/server/game/Warden/Warden.cpp:320–355`, receives `CMSG_WARDEN_DATA` and
  consumes/decrypts bytes at the server boundary. Its decrypted command cases
  are not adopted. `Opcodes.h:772–773` and `Opcodes.cpp:873–874` provide
  registration corroboration only.
- Pinned wow_messages `wow_message_parser/wowm/world/warden/{smsg,cmsg}_warden_data.wowm:1–6`
  each declares `u8[-] encrypted_data`. Its generated readers/writers in
  `wow_world_messages/src/world/shared/{smsg,cmsg}_warden_data_vanilla_tbc_wrath.rs`
  corroborate the remainder field and byte-preserving writer. The generated
  `body_size > 65535` rejection is not adopted as a body-layer/native Warden
  validity cap.

The local codecs preserve the complete supplied body without parsing or
transforming it. These findings do not establish native frame EOF policy,
inner command semantics, cryptographic compatibility, authentication, or
OS-specific module behavior.

## Accepted fixture index

All bytes below are **payload bodies**, not opcodes, headers, or frames. Read
assertions compare decoded public `encrypted_data`; write assertions construct
messages separately and compare exact bytes. Every sequence is valid at this
remainder layer, including all strict prefixes and an appended byte.

| Fixture ID | File | Direction / opcode | Bytes | Expected `encrypted_data` |
| --- | --- | --- | ---: | --- |
| `S058-02E6-SC-EMPTY` | `smsg-empty.hex` | S→C / `0x02E6` | 0 | `[]` |
| `S058-02E6-SC-ZERO` | `smsg-zero.hex` | S→C / `0x02E6` | 1 | `[00]` |
| `S058-02E6-SC-MIXED` | `smsg-mixed.hex` | S→C / `0x02E6` | 5 | `[00, 7F, 80, FF, 00]` |
| `S058-02E7-CS-EMPTY` | `cmsg-empty.hex` | C→S / `0x02E7` | 0 | `[]` |
| `S058-02E7-CS-ZERO` | `cmsg-zero.hex` | C→S / `0x02E7` | 1 | `[00]` |
| `S058-02E7-CS-MIXED` | `cmsg-mixed.hex` | C→S / `0x02E7` | 5 | `[00, 7F, 80, FF, 00]` |

The body has no count prefix, selector, conditional branch, or message-body
suffix. Frame limits remain owned by `world::framing`; no Warden-specific body
cap is introduced. No plaintext, crypto, or module compatibility is tested or
claimed.
