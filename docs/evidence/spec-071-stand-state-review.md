# SPEC-043 stand-state message review

**Scope:** Direct native/source evidence for SPEC-043's required client request
and server update. This review was assembled during SPEC-071 triage; no bounded
SPEC-071 evidence exception applies, and canonical ownership remains SPEC-043.

## Pinned sources

- AzerothCore WotLK: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Native build 12340 SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

## `CMSG_STANDSTATECHANGE`, `0x0101`, C→S

- Native sender `CGPlayer_C__ChangeStandState`,
  `0x006DCB40..0x006DCCB7`, writes opcode `0x0101` at `0x006DCC63` and one
  `CDataStore::Put(u32)` value at `0x006DCC74`, then sends at `0x006DCC84`.
  Earlier caller-side state limits are not codec validity rules.
- AzerothCore registration is `Opcodes.cpp:388`; receiver
  `WorldSession::HandleStandStateChangeOpcode`, `Handlers/MiscHandler.cpp:560`,
  reads one u32. Its switch restricting gameplay-accepted values is not wire
  validation.
- wow_messages declaration `cmsg_standstatechange.wowm:2–5` describes u32,
  but generated `cmsg_standstatechange_vanilla_tbc_wrath.rs` casts u32 to u8
  then converts to a semantic enum. That cast can discard high bits and enum
  conversion rejects values. Native and AzerothCore support raw u32 wire width;
  codec retains all bits.
- Contract: exactly four little-endian bytes. Fixture:
  `S043-0101-CS-STANDSTATECHANGE-U32`.

## `SMSG_STANDSTATE_UPDATE`, `0x029D`, S→C

- Native handler registration at `0x007428F3` selects
  `StandStateMessageHandler`, `0x0073F540..0x0073F588`. It reads one u8 via
  `CDataStore::Get(u8)` at `0x0073F54F`, then forwards the value to
  `CGUnit_C__UpdateClientStandState` at `0x0073F57A`.
- AzerothCore `Unit::SetStandState`, `Entities/Unit/Unit.cpp:13135`, writes
  exactly one u8. Opcode is registered server-to-client at `Opcodes.cpp:800`.
- wow_messages `smsg_standstate_update.wowm:3–5` declares `UnitStandState`; its
  generated Wrath codec reads one u8 and converts it to enum. The protocol
  codec keeps the raw octet rather than applying enum/gameplay policy.
- Contract: exactly one byte. Fixture:
  `S043-029D-SC-STANDSTATE-UPDATE-U8`.

## Disposition and limits

Both required stand-state codecs are implemented in
`src/world/messages/social/stand_state.rs`, exported by the SPEC-043 facade, and
covered by independent synthetic literals in `tests/fixtures/spec_043/README.md`
and public tests `tests/spec_043.rs`. Native observations establish widths and
directions; no capture or native EOF behavior is claimed. SPEC-071's four-row
source-consensus exception is unrelated.
