# SPEC-071 progression message review

Pins: native build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## `SMSG_EXPLORATION_EXPERIENCE` (`0x01F8`, S→C)

- Native handler-map entry registers opcode `0x01F8` to `OnPlayerEvent`
  (`0x006E2E90..0x006E418F`) at `0x006E88C3`. In the handler, opcodes
  `0x0112..0x0219` select through byte table `0x006E41F4` and target table
  `0x006E4190` (`0x006E2F93..0x006E2FAA`). For `0x01F8`, index `0xE6`
  selects byte `0x15` at `0x006E42DA`, whose target entry at `0x006E41E4`
  points to `0x006E36EA`. That case reads two u32 words through
  `0x0047B3C0` at `0x006E36F0` and `0x006E36FB`, then uses the first as an
  area key and the second as experience. Reusable registered-handler excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006E2E90_OnPlayerEvent.asm`;
  case/table instructions are retained in
  `.upstream/native-12340/client-12340.text.disassembly.txt`. This establishes
  field widths/order, not packet EOF policy.
- AzerothCore `Player::SendExplorationExperience`,
  `Entities/Player/PlayerMisc.cpp:161–168`, writes `uint32(Area)` followed by
  `uint32(Experience)`; packet size is eight bytes.
- Pinned wowm `world/exp/smsg_exploration_experience.wowm:1–5` declares `Area`
  then u32 experience for build 3.3.5. Its generated Wrath codec writes two
  u32 words and requires an exact eight-byte body.
- Contract: fixed eight-byte body with raw u32 area and experience words;
  preserve all values without area-catalog or gameplay validation. Fixtures
  `XP-EXPLORATION-ZERO/RAW/MAX` and public test
  `exploration_experience_preserves_two_raw_words` cover exact bytes, zero/raw/
  maximum words, all strict prefixes and trailing data. Native EOF trace remains untraced.
