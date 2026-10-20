# SPEC-071 standalone music/sound message review

Pins: native build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## `SMSG_PLAY_MUSIC` (`0x0277`, S→C) and `SMSG_PLAY_SOUND` (`0x02D2`, S→C)

- Native registration index maps `0x0277` and `0x02D2` to shared handler
  `0x00526530` (`message-handler-excerpts.tsv` rows 50–51; call sites
  `0x0052B5AE` and `0x0052B5C1`). In its dispatch, opcodes in
  `0x0216..0x02F4` select through byte table `0x00526F24` and target table
  `0x00526EF0` (`0x00526680..0x00526697`). For `0x0277`, index `0x61` selects
  byte `0x03` at `0x00526F85`; target entry `0x00526EFC` points to
  `0x005267FC`, whose case reads one u32 through `0x0047B3C0` at
  `0x00526803`. For `0x02D2`, index `0xBC` selects byte `0x09` at
  `0x00526FE0`; target entry `0x00526F14` points to `0x00526820`, whose case
  reads one u32 through `0x0047B3C0` at `0x00526827`. Later calls pass each raw
  word to the music/sound handling path; no second body read appears in either
  case. Cached instructions are in
  `.upstream/native-12340/client-12340.text.disassembly.txt`. Static reads do not
  establish transport EOF policy.
- AzerothCore typed packet `WorldPackets::Misc::PlayMusic::Write` and
  `Playsound::Write` in `Server/Packets/MiscPackets.cpp:48–69` each writes one
  u32 sound-kit ID; constructors set packet size to four in `MiscPackets.h:61–90`.
  Legacy `Object.cpp:2145` music and `Map.cpp:3257` sound paths were also
  inspected. `SMSG_PLAY_OBJECT_SOUND` remains separate and carries an object
  GUID; its layout is not copied here.
- Pinned wowm `world/world/smsg_play_music.wowm:1–5` and
  `world/world/smsg_play_sound.wowm:1–6` each declare one u32 sound ID for all
  tagged versions; generated Wrath codecs agree on exact four-byte bodies.
- Contract: preserve one raw little-endian u32 sound ID for each opcode, with
  no sound-kit catalog validation. Fixtures `S057-0277-SC-PLAY-MUSIC-ZERO/RAW/MAX`
  and `S057-02D2-SC-PLAY-SOUND-ZERO/RAW/MAX`; test
  `standalone_music_and_sound_preserve_raw_u32_ids` covers exact values, all
  strict prefixes, trailing bytes, and arbitrary inputs. Native EOF policy
  remains unproven.
