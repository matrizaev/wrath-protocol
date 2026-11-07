# SPEC-059: Support tickets, surveys and reports

Status: implemented.

**Delivery record:** all 21 admitted directions have typed codecs and independent
synthetic fixtures. Five catalog-only rows remain codec-free; SPEC-068 assigned
bounded `ReviewedCatalogOnly` dispositions after reviewing retained native/source
evidence. This does not claim universal absence or a body layout. No
packet-capture, fuzz, or full-compatibility claim is made.

Prerequisites: [SPEC-058](SPEC-058-warden-wire-contract.md). Numeric implementation order still applies.

## Goal

Cover ticket create/read/update/delete/status/responses, customer surveys, bug/complaint/lag and related support messages.

## Scope

Own the following 26 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01CA` | `CMSG_BUG` | C→S | gt-layout |
| `0x0205` | `CMSG_GMTICKET_CREATE` | C→S | gt-layout |
| `0x0206` | `SMSG_GMTICKET_CREATE` | S→C | gt-layout |
| `0x0207` | `CMSG_GMTICKET_UPDATETEXT` | C→S | gt-layout |
| `0x0208` | `SMSG_GMTICKET_UPDATETEXT` | S→C | gt-layout |
| `0x0211` | `CMSG_GMTICKET_GETTICKET` | C→S | gt-layout |
| `0x0212` | `SMSG_GMTICKET_GETTICKET` | S→C | gt-layout |
| `0x0217` | `CMSG_GMTICKET_DELETETICKET` | C→S | gt-layout |
| `0x0218` | `SMSG_GMTICKET_DELETETICKET` | S→C | gt-layout |
| `0x021A` | `CMSG_GMTICKET_SYSTEMSTATUS` | C→S | gt-layout |
| `0x021B` | `SMSG_GMTICKET_SYSTEMSTATUS` | S→C | gt-layout |
| `0x029A` | `CMSG_GMTICKETSYSTEM_TOGGLE` | C→S | gt-layout |
| `0x0327` | `CMSG_GM_UPDATE_TICKET_STATUS` | C→S | catalog-only |
| `0x0328` | `SMSG_GM_TICKET_STATUS_UPDATE` | S→C | gt-layout |
| `0x032A` | `CMSG_GMSURVEY_SUBMIT` | C→S | gt-layout |
| `0x03C7` | `CMSG_COMPLAIN` | C→S | gt-layout |
| `0x03C8` | `SMSG_COMPLAIN_RESULT` | S→C | gt-layout |
| `0x03CA` | `CMSG_GM_SHOW_COMPLAINTS` | C→S | catalog-only |
| `0x0446` | `CMSG_CALENDAR_COMPLAIN` | C→S | gt-layout |
| `0x04EE` | `SMSG_GMRESPONSE_DB_ERROR` | S→C | gt-layout |
| `0x04EF` | `SMSG_GMRESPONSE_RECEIVED` | S→C | gt-layout |
| `0x04F0` | `CMSG_GMRESPONSE_RESOLVE` | C→S | gt-layout |
| `0x04F1` | `SMSG_GMRESPONSE_STATUS_UPDATE` | S→C | gt-layout |
| `0x04F2` | `SMSG_GMRESPONSE_CREATE_TICKET` | S→C | catalog-only |
| `0x04F3` | `CMSG_GMRESPONSE_CREATE_TICKET` | C→S | catalog-only |
| `0x0502` | `CMSG_GM_REPORT_LAG` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Ticket requests include exact category/map/coordinate/string and optional compressed-chat-log fields; responses select ticket/status/escalation/wait/response strings by result.
- Survey answers use their own sentinel/count and comment structures. Complaint type selects spam/mail/chat identity/time/text tails; reports retain raw category and location values.
- Separate ordinary support traffic from privileged GM administration in SPEC-063. Do not submit tickets, moderate accounts, choose survey questions, process bug reports or calculate queue estimates.
- Protocol-8 login survey opcode applicability is a distinct coverage question; world GMSURVEY messages must not silently implement the older login packet.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze all ticket-result/escalation/response branches, multiple response strings and survey-answer streams with nonzero IDs.
- Test compressed log bounds, comment/string byte lengths, missing survey sentinel and each complaint selector's exact tail.
- Opcode-only ticket operations need independent exact fixtures; catalog-only support responses remain blocked until evidenced.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/TicketHandler.cpp`
- `src/server/game/Handlers/MiscHandler.cpp`

Implementation-stage catalog-only rows (5):

- `0x029A` `CMSG_GMTICKETSYSTEM_TOGGLE` — no native packet path established.
- `0x0327` `CMSG_GM_UPDATE_TICKET_STATUS` — native literal is a local record helper, not a packet path.
- `0x03CA` `CMSG_GM_SHOW_COMPLAINTS` — native literal is a script-variable selector, not packet use.
- `0x04F2` `SMSG_GMRESPONSE_CREATE_TICKET` — no matching native receiver/sender or typed body path established.
- `0x04F3` `CMSG_GMRESPONSE_CREATE_TICKET` — no matching native sender or typed body path established.

These rows have no codecs and are not declared absent or empty. Reassess them
under the shared bounded catalog-only policy before full coverage closure. The
admitted codecs' frozen contracts, independent fixtures, and source comparisons
are recorded below and in the [fixture dossier](../../tests/fixtures/spec_059/README.md).

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_BUG` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_bug.wowm:3–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
suggestion: u32
content: SizedCString<review prefix/terminator>
bug_type: SizedCString<review prefix/terminator>
```

### `CMSG_GMTICKET_CREATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_create.wowm:19–32`.

Rust codec/re-export: `src/world/messages/gamemaster::CmsgGmTicketCreate`.

Independent synthetic byte fixtures and source review:
[`tests/fixtures/spec_059/README.md`](../../tests/fixtures/spec_059/README.md).
These are not packet captures; delivery scope and evidence limits are recorded in this spec and the fixture dossier.

```text
map: u32
position: three f32 bit patterns
message: raw CString<NUL>
needs_response_value: u32; native sender emits 1 or 17
needs_more_help: Bool<u8>
num_of_times: u32; count for times
times: u32[num_of_times]
if num_of_times == 0:
    declared_expanded_chat_size: 0
    no compressed chat bytes
else:
    declared_expanded_chat_size: nonzero u32
    compressed_chat: one zlib stream through body boundary
    expanded_chat: exactly one nonempty CString, including its final NUL
```

Native correction: build-12340 `CGGMTicketInfo__CreateTicket`
(`0x005AC8F0–0x005ACB49`) writes the response field at callsite `0x005AC9DE`
through `Put(u32)` helper `0x0047B0A0`, with values 1 or 17; it writes
more-help at callsite `0x005AC9ED` through `Put(u8)` helper `0x0047AFE0`.
The position's three floats use `Put(f32)` helper `0x0047B160`. These helper
widths are named by pinned Binana profile revision
`722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`,
`binana-profile/symbol/datastore/func.sym`. The first row loop
(`0x005ACA10–0x005ACA4A`) appends each nonempty chat row and increments count;
the following loop (`0x005ACA63–0x005ACA8D`) writes timestamps for the same
nonempty rows. The sender initializes its chat buffer empty, appends those rows,
and uses `strlen + 1` as expanded size for nonempty output. At `0x005ACA50` it
writes timestamp count; empty chat writes expanded size zero through `Put(u32)`
at `0x005ACAA5` and jumps past compression/data at `0x005ACAAA`. Thus count
zero pairs with zero size/no stream; positive count pairs with timestamps and a
nonempty NUL-terminated chat log. This establishes sender shape, not arbitrary
tail acceptance. AzerothCore `TicketHandler.cpp::HandleGMTicketCreateOpcode`
(`015976f5298ad374c4e6f8a8d22665946cb4ec32`, lines 51–75) reads matching
`uint32 needResponse` and `bool needMoreHelp`, inflates only when count and size
are nonzero, then reads chat log as CString. The codec validates those nested
boundaries. This overrides wow_messages `Bool<u8>` for the first field. Minimum
body length is 30 bytes. The sender function contains no overall 10,240-byte
body check; that does not establish client-side limits or server acceptance.
AzerothCore has no overall body guard; its conditional `< 0xFFFF` check applies
only to declared decompressed chat size. This is fallback server-source
evidence, not native-client proof. Decompression output limits remain caller
resource policy. Disassembly establishes sender writes only, not arbitrary tail
acceptance, captures, or all valid lengths.

### `SMSG_GMTICKET_CREATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmticket_create.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
response: GmTicketResponse<u32; numeric catalog>
```

### `CMSG_GMTICKET_UPDATETEXT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_updatetext.wowm:10–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
message: CString<NUL>
```

### `SMSG_GMTICKET_UPDATETEXT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmticket_updatetext.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
response: GmTicketResponse<u32; numeric catalog>
```

### `CMSG_GMTICKET_GETTICKET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_getticket.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GMTICKET_GETTICKET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmticket_getticket.wowm:28–43`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gmticket_getticket.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
status: GmTicketStatus<u32; numeric catalog>
if selector(status; HAS_TEXT):
    id: u32
    text: CString<NUL>
    need_more_help: Bool<u8>
    days_since_ticket_creation: f32 bits
    days_since_oldest_ticket_creation: f32 bits
    days_since_last_updated: f32 bits
    escalation_status: GmTicketEscalationStatus<u8; numeric catalog>
    read_by_gm: Bool<u8>
```

### `CMSG_GMTICKET_DELETETICKET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_deleteticket.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GMTICKET_DELETETICKET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmticket_deleteticket.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
response: GmTicketResponse<u32; numeric catalog>
```

### `CMSG_GMTICKET_SYSTEMSTATUS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_systemstatus.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GMTICKET_SYSTEMSTATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmticket_systemstatus.wowm:8–13`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
will_accept_tickets: GmTicketQueueStatus<u32; numeric catalog>
```

### `CMSG_GMTICKETSYSTEM_TOGGLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmticketsystem_toggle.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GM_TICKET_STATUS_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gm_ticket_status_update.wowm:9–13`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
response: GmTicketStatusResponse<u32; numeric catalog>
```

### `CMSG_GMSURVEY_SUBMIT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmsurvey_submit.wowm:14–24`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
survey_id: u32
questions: GmSurveyQuestion[10]
answer_comment: CString<NUL>
```

### `CMSG_COMPLAIN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_complain.wowm:8–24`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_complain.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
complaint_type: SpamType<u8; numeric catalog>
offender: Guid<u64>
if selector(complaint_type; MAIL):
    unknown1: u32
    mail_id: u32
    unknown2: u32
else if selector(complaint_type; CHAT):
    language: u32
    message_type: u32
    channel_id: u32
    time: u32
    description: CString<NUL>
```

### `SMSG_COMPLAIN_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_complain_result.wowm:16–22`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_complain_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u8
window_result: ComplainResultWindow<u8; numeric catalog>
```

### `CMSG_CALENDAR_COMPLAIN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_complain.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_complain.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
responsible_player: Guid<u64>
event: Guid<u64>
invite_id: Guid<u64>
```

### `SMSG_GMRESPONSE_DB_ERROR` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmresponse_db_error.wowm:2–4`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gmresponse_db_error.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GMRESPONSE_RECEIVED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmresponse_received.wowm:1–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gmresponse_received.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
response_id: u32
ticket_id: u32
message: CString<NUL>
response: CString<NUL>[4]
```

### `CMSG_GMRESPONSE_RESOLVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmresponse_resolve.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_gmresponse_resolve.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GMRESPONSE_STATUS_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/smsg_gmresponse_status_update.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gmresponse_status_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
show_survey: Bool<u8>
```

### `CMSG_GM_REPORT_LAG` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gm_report_lag.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_gm_report_lag.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
lag_type: u32
map: Map<u32; numeric catalog>
position: Vector3d
```
