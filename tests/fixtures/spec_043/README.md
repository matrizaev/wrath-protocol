# SPEC-043 stand-state fixtures

Independent synthetic body literals for two SPEC-071 provisional messages.
Target is unmodified WoW 3.3.5a build 12340; no frame headers or captures.
Source/native review:
[`docs/evidence/spec-071-stand-state-review.md`](../../../docs/evidence/spec-071-stand-state-review.md).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S043-0101-CS-STANDSTATECHANGE-U32` | `stand-state-request-u32.hex` | 4 | `CMSG_STANDSTATECHANGE`, C→S, `0x0101` | Raw u32 `0x11223344`; no semantic-state filtering. |
| `S043-029D-SC-STANDSTATE-UPDATE-U8` | `stand-state-update-u8.hex` | 1 | `SMSG_STANDSTATE_UPDATE`, S→C, `0x029D` | Unknown raw state octet `0xFE`. |

Public tests verify exact decode, independently constructed encode, size,
strict-prefix truncation, trailing-byte rejection, raw-value preservation, and
arbitrary-input behavior. The fixture bytes are not native captures.
