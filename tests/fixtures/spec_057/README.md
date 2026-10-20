# SPEC-057 presentation-message fixtures

Independent synthetic literals for SPEC-071 cinematic, standalone music, and
sound exchanges. Target is unmodified WoW 3.3.5a build 12340; fixtures contain
body bytes only, not frames or captures. Source/native reviews:
[`docs/evidence/spec-071-cinematic-review.md`](../../../docs/evidence/spec-071-cinematic-review.md)
[`docs/evidence/spec-071-audio-review.md`](../../../docs/evidence/spec-071-audio-review.md),
and [`docs/evidence/spec-071-progression-review.md`](../../../docs/evidence/spec-071-progression-review.md).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S057-00F9-CS-OPENING-CINEMATIC-EMPTY` | `cinematic-empty.hex` | 0 | `CMSG_OPENING_CINEMATIC`, C→S, `0x00F9` | Empty body on reviewed native sender path; no AC handler or wowm declaration. |
| `S057-00FA-SC-TRIGGER-CINEMATIC-U32` | `cinematic-sequence.hex` | 4 | `SMSG_TRIGGER_CINEMATIC`, S→C, `0x00FA` | Raw sequence ID `0x11223344`. |
| `S057-00FB-CS-NEXT-CAMERA-EMPTY` | `cinematic-empty.hex` | 0 | `CMSG_NEXT_CINEMATIC_CAMERA`, C→S, `0x00FB` | Empty response body. |
| `S057-00FC-CS-COMPLETE-CINEMATIC-EMPTY` | `cinematic-empty.hex` | 0 | `CMSG_COMPLETE_CINEMATIC`, C→S, `0x00FC` | Empty completion/skip body. |
| `S057-0277-SC-PLAY-MUSIC-ZERO` | `play-music-zero.hex` | 4 | `SMSG_PLAY_MUSIC`, S→C, `0x0277` | Zero raw sound ID. |
| `S057-0277-SC-PLAY-MUSIC-RAW` | `play-music-raw.hex` | 4 | `SMSG_PLAY_MUSIC`, S→C, `0x0277` | Raw sound ID `0x12345678`. |
| `S057-0277-SC-PLAY-MUSIC-MAX` | `play-music-max.hex` | 4 | `SMSG_PLAY_MUSIC`, S→C, `0x0277` | Maximum raw sound ID. |
| `S057-02D2-SC-PLAY-SOUND-ZERO` | `play-sound-zero.hex` | 4 | `SMSG_PLAY_SOUND`, S→C, `0x02D2` | Zero raw sound ID. |
| `S057-02D2-SC-PLAY-SOUND-RAW` | `play-sound-raw.hex` | 4 | `SMSG_PLAY_SOUND`, S→C, `0x02D2` | Raw sound ID `0x12345678`. |
| `S057-02D2-SC-PLAY-SOUND-MAX` | `play-sound-max.hex` | 4 | `SMSG_PLAY_SOUND`, S→C, `0x02D2` | Maximum raw sound ID. |

Public tests independently construct expected values, verify exact read/write
and lengths, all fixed-body truncations, trailing-byte rejection, and arbitrary
input behavior. Empty fixture reuse is valid because all three cinematic request bodies are
exactly zero bytes on reviewed sender paths. Opening-cinematic row uses
native-only body evidence; no AzerothCore handler or wowm declaration exists.
No real-client or hosted-CI claim is made.
