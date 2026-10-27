# SPEC-065 low-level raid body fixtures

Eight independently constructed one-byte body literals for the two admitted client-to-server messages. Target: unmodified WoW 3.3.5a build 12340. Files contain payload bytes only, without opcode or frame header; they are expectations derived from reviewed native instructions, not packet captures or oracle output.

## Evidence and limits

- Native client: PE32/i386 build 12340, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; cached searchable disassembly at `.upstream/native-12340/client-12340.text.disassembly.txt`.
- Native `Script_SetAllowLowLevelRaid` (`0x0051D600–0x0051D706`) constructs opcode `0x0508` at `0x0051D641` and sends at `0x0051D67B`; it constructs `0x0509` at `0x0051D683` and sends at `0x0051D6B6`. At `0x0051D668`, `setne %bl` normalizes input to `0` or `1`; both datastore writes call `0x0047AFE0`. That helper copies the low argument byte at `0x0047B021–0x0047B024` and advances its byte offset by one at `0x0047B027`. This establishes one-byte C→S bodies and canonical sender outputs `00`/`01`, not server acceptance of other octets or native frame/EOF behavior.
- wowdecomp revision `b1c71b8bd108823bca952f16c6f83a7ad33b9648`: `WoW/Source/Ui/GameUI_Scripts.cpp:1515–1526` corroborates both opcode-then-u8 writes. `WoW/Source/Net/Types.h:1296–1297` spells the slots `CMSG_LOW_LEVEL_RAID1` and `CMSG_LOW_LEVEL_RAID2`; these are source aliases only. Runtime canonical names remain `CMSG_SET_ALLOW_LOW_LEVEL_RAID1` and `CMSG_SET_ALLOW_LOW_LEVEL_RAID2`.
- AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`: `Opcodes.h:1318–1319` and `Opcodes.cpp:1419–1420` register `STATUS_NEVER`/`Handle_NULL`; no operational body reader or writer was found. This does not contradict the native sender or establish accepted values.
- wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6`: no matching declaration/codec was found. This absence is not contrary wire evidence.

## Literal inventory

| Fixture ID | File | Opcode / direction | Hex | Length | Expected value and provenance |
| --- | --- | --- | --- | ---: | --- |
| `S065-0508-CS-SETTING-0` | `set-allow-low-level-raid1-0.hex` | `0x0508` C→S | `00` | 1 | `setting = 0`; native sender output, independently written literal. |
| `S065-0508-CS-SETTING-1` | `set-allow-low-level-raid1-1.hex` | `0x0508` C→S | `01` | 1 | `setting = 1`; native sender output, independently written literal. |
| `S065-0509-CS-SETTING-0` | `set-allow-low-level-raid2-0.hex` | `0x0509` C→S | `00` | 1 | `setting = 0`; native sender output, independently written literal. |
| `S065-0509-CS-SETTING-1` | `set-allow-low-level-raid2-1.hex` | `0x0509` C→S | `01` | 1 | `setting = 1`; native sender output, independently written literal. |
| `S065-0508-CS-SETTING-RAW-80` | `set-allow-low-level-raid1-raw-80.hex` | `0x0508` C→S | `80` | 1 | `setting = 128`; synthetic raw-octet preservation case, not claimed sender output or server acceptance. |
| `S065-0508-CS-SETTING-RAW-FF` | `set-allow-low-level-raid1-raw-ff.hex` | `0x0508` C→S | `ff` | 1 | `setting = 255`; synthetic raw-octet preservation case, not claimed sender output or server acceptance. |
| `S065-0509-CS-SETTING-RAW-80` | `set-allow-low-level-raid2-raw-80.hex` | `0x0509` C→S | `80` | 1 | `setting = 128`; synthetic raw-octet preservation case, not claimed sender output or server acceptance. |
| `S065-0509-CS-SETTING-RAW-FF` | `set-allow-low-level-raid2-raw-ff.hex` | `0x0509` C→S | `ff` | 1 | `setting = 255`; synthetic raw-octet preservation case, not claimed sender output or server acceptance. |

Each `.hex` file contains exactly one octet. Empty input is the only strict prefix and should report truncation; a suffix is rejected by the complete-body API. Raw values `0x00..=0xFF` remain representable without normalization. The four `80`/`ff` literals exercise that preservation contract; they do not establish normal native sender output. Independent read/write/length and malformed-body tests are specified in [SPEC-065](../../../specs/SPEC-065-legacy-services-and-reserved-slots.md) and its approved [implementation plan](../../../.codex/spec-065-implementation-plan.md). The other 15 rows have no body fixtures because their frozen disposition is catalog-only/nonblocking.
