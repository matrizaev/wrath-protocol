# SPEC-034 bounded catalog-only review

Scope: four candidate rows from SPEC-034, pinned native client build 12340 and
pinned sources only. These rows are reviewed catalog-only/nonblocking for the
unmodified client; this does not claim other builds or custom servers cannot
use them. No body fixtures or empty codecs are appropriate.

Native artifact identity: cached WoW 3.3.5a PE32 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
`.upstream/native-12340/client-12340.text.disassembly.txt`. Reused cached data;
no new acquisition or disassembly. Query artifacts are under ignored
`.upstream/native-12340/spec-034/extracts/`; handler-map and exhaustive literal
indexes are retained in the same native cache. Their addresses are leads until
control flow is examined. Static review cannot prove capture frequencies or
universal nonexistence.

Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.

| Opcode / candidate | wow_messages | AzerothCore | Native build-12340 review | Final disposition |
| --- | --- | --- | --- | --- |
| `0x0013 CMSG_CREATEITEM` | No matching declaration or body codec found. | `Opcodes.cpp:150` registers metadata as `STATUS_NEVER`/`Handle_NULL`; no reader/body path found. | Native handler map has no `0x0013` registration. Focused/exhaustive query: 321 literal hits, zero native message handlers and zero send correlations. The only protocol-context candidate, `0x0078AD14` in `Rain__RenderDropPackets` (`0x0078A640..0x0078AE18`), is a graphics render-state index passed through the device vtable (`0x78ACD1..0x78AD35`, sequential states `0x11..0x14`), not a transport opcode. No native client sender path found. | Reviewed catalog-only / nonblocking. |
| `0x0057 CMSG_ITEM_QUERY_MULTIPLE` | No matching declaration or body codec found. | `Opcodes.cpp:218` registers metadata as `STATUS_NEVER`/`Handle_NULL`; no reader/body path found. | Native handler map has no `0x0057` registration. Focused/exhaustive query: 279 literal hits, zero message handlers and zero send correlations. The only protocol-context candidates are `0x006B0FB0` and `0x006B0FDA` in `ClientServices__CharacterValidateName` (`0x006B0F90..0x006B0FB4`) and `ClientServices__CharacterValidateDeclension` (`0x006B0FC0..0x006B0FDE`); both add `0x57` to a returned validation result, not an opcode passed to a sender. No native client sender path found. | Reviewed catalog-only / nonblocking. |
| `0x00B2 CMSG_DESTROY_ITEMS` | No matching declaration or body codec found. | `Opcodes.cpp:309` registers metadata as `STATUS_NEVER`/`Handle_NULL`; no reader/body path found. | Native handler map has no `0x00B2` registration. Exhaustive query reports 16 immediate hits, zero message handlers and zero send correlations. Name-overlap candidates are client cache/hash-table destructors, not transport. Other reviewed hits include UI/action-bar notifications (`0x005A8E1A`, `0x005AA4C8` call diagnostic/event helper `0x0081B530`), graphics/port-I/O constants and arithmetic/data constants; none calls `ClientServices::Send` or constructs a message. No native client sender path found. | Reviewed catalog-only / nonblocking. |
| `0x0106 CMSG_AUTOEQUIP_GROUND_ITEM` | No matching declaration or body codec found. | `Opcodes.cpp:393` registers metadata as `STATUS_NEVER`/`Handle_NULL`; no reader/body path found. | Native handler map has no `0x0106` registration. Exhaustive query reports 22 literal hits, zero message handlers and zero send correlations. The material UI candidates (`0x0051250C` in `CGGameUI__OpenResurrectRequest`; `0x00515937` in `ResurrectNameQueryCallback`) pass the value to diagnostic/event helper `0x0081B530`, not a message sender. `0x0063399B` in `StaticDBLoadAll` registers static database record/table identifiers in a consecutive `0x0103..0x010D` sequence; it is not a world-packet send. Remaining hits are DB/quest/compression data or arithmetic. No native client sender path found. | Reviewed catalog-only / nonblocking. |

## Limits and contrast rows

- AzerothCore metadata and missing handlers do not establish the dispositions by
themselves; native registration/sender-path and literal-control-flow review is
required and recorded above.
- `0x0107 CMSG_AUTOSTORE_GROUND_ITEM` is **not** excluded: native sender
`0x00708200..0x007082AA` writes a full u64 GUID. See
[`spec-034-native-review.md`](spec-034-native-review.md) and fixture
`S034-0107-CS-AUTOSTORE-GROUND-FULL-GUID`.
- `0x0059 SMSG_ITEM_QUERY_MULTIPLE_RESPONSE` is **not** excluded: native
registration `0x00635B84` points to `ReceiveMultipleItems` (`0x006351F0`). Its
count/key/template layout is implemented and reviewed in the
[`SPEC-034 native dossier`](spec-034-native-review.md); pinned sources
corroborate the reused `0x0058` template only, not the batch wrapper.
- `0x0013`, `0x0057`, `0x00B2`, and `0x0106` remain in the canonical opcode
catalog and coverage table with this reviewed disposition. Reopen only on new
concrete build-12340 native wire evidence.
