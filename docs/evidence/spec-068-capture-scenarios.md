# Optional SPEC-068 capture scenarios

Status: optional corroboration guide. **SPEC-068 does not require packet captures**
for implementation, acceptance, or closure. No usable build-12340 capture corpus
was found; that absence is not a blocker. This guide adds no evidence criteria
and does not change the required native-trace, source-comparison, and
independent-fixture evidence in [SPEC-068](../../specs/implemented/SPEC-068-full-dispatch-and-compatibility-gate.md)
and [`specs/CONTRACT.md`](../../specs/CONTRACT.md).

Use these examples only if targeted capture corroboration is useful. A capture
supports only the observed path/shape; it cannot replace native traces or the
per-direction exact-byte fixtures and tests.

## Safe handling

- Use an isolated test network and an unmodified build-12340 client. Record client
  identity, server implementation/build, tool/version, UTC time, endpoints, and
  original capture hash. Do not execute the cached client image.
- Save full-length PCAPNG and reassemble TCP streams before identifying protocol
  frame boundaries. TCP segments are not protocol packets.
- Keep credentials, account identifiers, SRP proofs, session keys, and personal
  data out of messages and tracked files. Redaction may limit the value of a
  capture; it does not affect SPEC-068 acceptance because captures are optional.
- Keep optional captures clearly labeled as captures. Synthetic fixtures,
  source excerpts, server logs, and local round trips are not captures.

## Optional login flows

| Flow | Possible trigger | Directions/opcodes to note if observed |
| --- | --- | --- |
| Logon | Fresh challenge/proof exchange. | `0x00` C→S and S→C; `0x01` C→S and S→C. |
| Reconnect | Separate reconnect after controlled disconnect. | `0x02` and `0x03`, both directions; proof length is `58 + 30*K` for observed telemetry count `K`. Do not share proofs. |
| Survey | Client survey result/failure path, if available. | `0x04 CMD_SURVEY_RESULT` C→S. |
| Realm list | Request and receive realm list. | `0x10` C→S and S→C. |
| Patch transfer | Isolated local patch test only. | `0x30`, `0x31` S→C; `0x32`, `0x33`, `0x34` C→S. Never download/apply an unknown patch. |

## Optional world flows

| Flow | Possible trigger | Directions/opcodes to note if observed |
| --- | --- | --- |
| World auth | Enter isolated realm and complete addon negotiation. | `0x01EC` S→C; `0x01ED` C→S; `0x01EE`, `0x02EF` S→C. Do not expose session keys. |
| Character core | Disposable account: enumerate, create, delete, and enter world. | C→S `0x0037`, `0x0036`, `0x0038`, `0x003D`; S→C `0x003B`, `0x003A`, `0x003C`, `0x0236`. |
| Character services | Dedicated test character and enabled service paths. | C→S `0x02C7`, `0x038C`, `0x0426`, `0x0473`, `0x04D9`, `0x04F8`; S→C `0x02C8`, `0x038B`, `0x0427`, `0x0428`, `0x0474`, `0x04DA`. |
| Updates | Enter world; trigger object create/change and compressed update paths. | `0x00A9`, `0x00AA`, `0x01F6` S→C. |
| Movement | Move player; use second test client for replication if useful. | `0x00B5` both directions; `0x02FB`, `0x051E` S→C. |
| Multiple packets | Controlled server emits empty, sibling-child, or nested `0x04CD` examples. | `0x04CD` S→C. Existing independent synthetic fixtures remain the required test evidence. |
| Check for bots | Controlled server may send a disposable non-secret 16-byte value; the SPEC-064 codec and synthetic fixture already exist. | `0x0015` S→C. Do not infer native EOF/suffix behavior from this capture. |

No capture sweep across all implemented directions is required. Do not derive or
maintain a thousand-direction capture checklist for SPEC-068. If an optional
capture contradicts a reviewed trace or fixture, investigate the discrepancy;
otherwise its absence or incompleteness does not block closure.

## Optional capture notes

If retaining a capture for review, record its ID, original SHA-256, client/server
identity, UTC conditions, direction, TCP stream and frame offsets, reassembly
tool/version, opcode, observed frame/body lengths, crypto phase, redactions, and
any comparison performed. Never put secrets into tracked fixtures. Do not call
optional capture observations required fixtures or claim unobserved behavior.
