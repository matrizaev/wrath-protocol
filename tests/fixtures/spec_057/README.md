# SPEC-057 presentation fixtures

Hand-specified independent synthetic literals for admitted build-12340 message
bodies. Files contain plaintext bodies only, not framed packets, captures, or
bytes generated from an upstream codec. The archived wire contract is
[`SPEC-057`](../../../specs/implemented/SPEC-057-world-state-and-client-presentation.md);
native/source findings are in
[`docs/evidence/spec-057-review.md`](../../../docs/evidence/spec-057-review.md);
cinematic and audio rows also retain their focused source notes at
[`spec-071-cinematic-review.md`](../../../docs/evidence/spec-071-cinematic-review.md)
and [`spec-071-audio-review.md`](../../../docs/evidence/spec-071-audio-review.md).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S057-0043-SC-GAME-TIME-UPDATE` | `game-time-update.hex` | 8 | `SMSG_GAMETIME_UPDATE`, S→C, `0x0043` | Asymmetric encoded-time/timezone words. |
| `S057-0045-SC-GAME-TIME-SET` | `game-time-set.hex` | 8 | `SMSG_GAMETIME_SET`, S→C, `0x0045` | Distinct raw time and timezone words. |
| `S057-0047-SC-GAME-SPEED-SET` | `game-speed-set.hex` | 4 | `SMSG_GAMESPEED_SET`, S→C, `0x0047` | Non-finite f32 payload bits preserved exactly. |
| `S057-0049-SC-SERVER-TIME` | `server-time.hex` | 8 | `SMSG_SERVERTIME`, S→C, `0x0049` | Asymmetric raw encoded-time and tick words. |
| `S057-00F9-CS-OPENING-CINEMATIC-EMPTY` | `cinematic-empty.hex` | 0 | `CMSG_OPENING_CINEMATIC`, C→S, `0x00F9` | Empty body from native opcode-only sender. |
| `S057-00FA-SC-TRIGGER-CINEMATIC-U32` | `cinematic-sequence.hex` | 4 | `SMSG_TRIGGER_CINEMATIC`, S→C, `0x00FA` | Asymmetric sequence value `0x11223344`. |
| `S057-00FA-SC-TRIGGER-CINEMATIC-ZERO` | `cinematic-sequence-zero.hex` | 4 | same | Zero raw sequence value. |
| `S057-00FA-SC-TRIGGER-CINEMATIC-MAX` | `cinematic-sequence-max.hex` | 4 | same | Unknown/max raw u32 sequence value. |
| `S057-00FB-CS-NEXT-CAMERA-EMPTY` | `cinematic-empty.hex` | 0 | `CMSG_NEXT_CINEMATIC_CAMERA`, C→S, `0x00FB` | Empty body from native sender. |
| `S057-00FC-CS-COMPLETE-CINEMATIC-EMPTY` | `cinematic-empty.hex` | 0 | `CMSG_COMPLETE_CINEMATIC`, C→S, `0x00FC` | Empty body from native sender. |
| `S057-01FD-CS-CHANGE-PLAYER-DIFFICULTY` | `change-player-difficulty.hex` | 4 | `CMSG_CHANGEPLAYER_DIFFICULTY`, C→S, `0x01FD` | Raw u32 selector outside gameplay enum. |
| `S057-020E-SC-DIFFICULTY-RESULT-0` | `difficulty-result-0.hex` | 5 | `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT`, S→C, `0x020E` | Selector 0, one-byte tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-1` | `difficulty-result-1.hex` | 8 | same | Selector 1, u32 tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-2` | `difficulty-result-2.hex` | 4 | same | Selector 2, no tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-3` | `difficulty-result-3.hex` | 4 | same | Selector 3, no tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-4` | `difficulty-result-4.hex` | 4 | same | Selector 4, no tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-5` | `difficulty-result-5.hex` | 4 | same | Selector 5, no tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-6` | `difficulty-result-6.hex` | 8 | same | Selector 6, u32 tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-7` | `difficulty-result-7.hex` | 4 | same | Selector 7, no tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-8` | `difficulty-result-8.hex` | 8 | same | Selector 8, u32 tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-9` | `difficulty-result-9.hex` | 4 | same | Selector 9, no tail. |
| `S057-020E-SC-DIFFICULTY-RESULT-UNKNOWN` | `difficulty-result-unknown.hex` | 4 | same | Unknown raw selector, no native tail read. |
| `S057-0277-SC-PLAY-MUSIC-ZERO` | `play-music-zero.hex` | 4 | `SMSG_PLAY_MUSIC`, S→C, `0x0277` | Zero raw sound ID. |
| `S057-0277-SC-PLAY-MUSIC-RAW` | `play-music-raw.hex` | 4 | same | Raw sound ID `0x12345678`. |
| `S057-0277-SC-PLAY-MUSIC-MAX` | `play-music-max.hex` | 4 | same | Maximum raw sound ID. |
| `S057-02C2-SC-INIT-STATES-EMPTY` | `world-states-init-empty.hex` | 14 | `SMSG_INIT_WORLD_STATES`, S→C, `0x02C2` | Zero state count, raw map/zone/area IDs. |
| `S057-02C2-SC-INIT-STATES-MULTI` | `world-states-init.hex` | 30 | same | Two state/value pairs and raw identifiers. |
| `S057-02C2-SC-INIT-STATES-ONE-MAX-IDS` | `world-states-init-one-max-ids.hex` | 22 | same | One record and `u32::MAX` map, zone and area IDs. |
| `S057-02C3-SC-UPDATE-WORLD-STATE` | `world-state-update.hex` | 8 | `SMSG_UPDATE_WORLD_STATE`, S→C, `0x02C3` | Asymmetric state/value words. |
| `S057-02D2-SC-PLAY-SOUND-ZERO` | `play-sound-zero.hex` | 4 | `SMSG_PLAY_SOUND`, S→C, `0x02D2` | Zero raw sound ID. |
| `S057-02D2-SC-PLAY-SOUND-RAW` | `play-sound-raw.hex` | 4 | same | Raw sound ID `0x12345678`. |
| `S057-02D2-SC-PLAY-SOUND-MAX` | `play-sound-max.hex` | 4 | same | Maximum raw sound ID. |
| `S057-02F4-SC-WEATHER` | `weather.hex` | 9 | `SMSG_WEATHER`, S→C, `0x02F4` | Unknown u32 weather ID, exact float bits, noncanonical abrupt byte `FE`. |
| `S057-02F5-SC-PLAY-TIME-WARNING` | `play-time-warning.hex` | 8 | `SMSG_PLAY_TIME_WARNING`, S→C, `0x02F5` | Combined raw flags and negative seconds. |
| `S057-0329-CS-SET-DUNGEON-DIFFICULTY` | `set-dungeon-difficulty-client.hex` | 4 | `MSG_SET_DUNGEON_DIFFICULTY`, C→S, `0x0329` | Raw u32 request value. |
| `S057-0329-SC-SET-DUNGEON-DIFFICULTY` | `set-dungeon-difficulty-server.hex` | 12 | same, S→C | Three raw u32 words; third word 2 proves noncanonical Bool32 preservation. |
| `S057-0403-SC-FORCE-DISPLAY-UPDATE-PACKED-GUID` | `force-display-update-packed-guid.hex` | 9 | `SMSG_FORCE_DISPLAY_UPDATE`, S→C, `0x0403` | Packed GUID with selected nonzero octets. |
| `S057-0403-SC-FORCE-DISPLAY-UPDATE-SELECTED-ZERO` | `force-display-update-selected-zero.hex` | 2 | same | Mask selects a zero octet; decoded GUID canonicalizes on write. |
| `S057-0403-SC-FORCE-DISPLAY-UPDATE-ZERO-CANONICAL` | `force-display-update-zero-canonical.hex` | 1 | same | Canonical re-encoding of selected-zero fixture; empty packed GUID mask. |
| `S057-0412-SC-OVERRIDE-LIGHT` | `override-light.hex` | 12 | `SMSG_OVERRIDE_LIGHT`, S→C, `0x0412` | Three asymmetric raw words. |
| `S057-0424-SC-SUMMON-CANCEL-EMPTY` | `summon-cancel-empty.hex` | 0 | `SMSG_SUMMON_CANCEL`, S→C, `0x0424` | Empty body for active native cancel event. |
| `S057-050A-SC-CAMERA-SHAKE` | `camera-shake.hex` | 8 | `SMSG_CAMERA_SHAKE`, S→C, `0x050A` | Two asymmetric raw u32 words. |

The one-record `u32::MAX` identifier fixture is checked at every truncation
boundary in `counted_world_state_bodies_check_boundaries_and_preserve_raw_words`.
Maximum world-state count has an independently assembled 524294-byte expected
body in `world_state_count_maximum_and_maximum_plus_one_are_checked`; count
65535 succeeds and constructor count 65536 fails. The counted decoder checks
remaining-byte feasibility before allocation. Exact fixture bytes, every fixed
layout truncation point, forbidden suffixes, conditional result branches,
encoded lengths and arbitrary-input behavior run through public APIs in
`tests/spec_057.rs`.

`unresolved/README.md` quarantines two former synthetic `SMSG_FORCE_ANIM`
candidate bodies. They are not accepted valid fixtures or malformed examples;
the active native handler is a no-op stub and does not establish a codec body.

No real-client execution, captures, fuzz assurance, or hosted-CI result is
claimed. Static native code does not establish packet framing or general EOF
policy. Complete-body APIs reject trailing bytes by local policy unless a
message-specific native `IsRead` check is explicitly identified in the evidence
dossier. The repository has no approved fuzz target/smoke infrastructure yet.
