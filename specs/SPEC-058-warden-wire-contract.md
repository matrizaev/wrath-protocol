# SPEC-058: Opaque Warden message bodies

Status: unimplemented.

**Planning/evidence status:** the accepted SPEC-058 contract covers both outer
message bodies as opaque, lossless byte remainders. It does not parse or decrypt
Warden payloads. Native and pinned-source evidence establish this outer-body
contract; no inner-command or crypto evidence is required for this scope.

Prerequisites: [SPEC-057](implemented/SPEC-057-world-state-and-client-presentation.md). Numeric implementation order still applies.

## Goal

Provide lossless typed body codecs for both Warden message directions. Treat each
`encrypted_data` field as opaque bytes; perform no Warden decryption, encryption,
checksum, or subcommand parsing.

## Scope

Own the following 2 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x02E6` | `SMSG_WARDEN_DATA` | S→C | gt-layout; native outer remainder |
| `0x02E7` | `CMSG_WARDEN_DATA` | C→S | gt-layout; native supplied-byte body |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Both message bodies are opaque `encrypted_data` byte remainders. Preserve every byte without interpreting plaintext commands or cryptographic state.
- Warden module commands, decryption/encryption, checksums, hash operations, and Windows/Mac module behavior are outside SPEC-058. No claim is made about those inner semantics or anti-cheat operation; they do not block these outer-body codecs.
- Native S→C receive: `0x007DA850–0x007DA8BF` checks `0x02E6`, computes `m_size - m_read` (`0x007DA86E–0x007DA877`), obtains the complete remainder through `GetDataInSitu` (`0x0047B6B0`), and passes pointer plus length to runtime Warden state. Registration is at `0x007DA8C0–0x007DA92C` (`0x007DA901–0x007DA91C`).
- Native C→S send: `0x007DAAB0–0x007DAB70` writes `0x02E7` with the four-byte `CDataStore` writer (`0x0047B0A0`), copies each supplied byte with the one-byte writer (`0x0047AFE0`, loop `0x007DAAF6–0x007DAB12`), then calls `ClientServices__Send` (`0x006B0B50`). This establishes supplied-byte body preservation, not inner meaning.
- Pinned wowdecomp Win32 `WoW/Source/Game/GameClient/Win32/WardenClient.cpp:686–701,757–767` corroborates remainder receive and supplied-byte send. AzerothCore `src/server/game/Warden/Warden.cpp:320–355` is server-side operational corroboration only; its decrypted command semantics are not adopted. Pinned wow_messages `.wowm` declarations at `wow_message_parser/wowm/world/warden/{cmsg,smsg}_warden_data.wowm:1–6` define `u8[-] encrypted_data`; generated 65,535-byte caps are not adopted as native limits.
- These traces do not establish frame EOF policy, plaintext command semantics, authentication, cryptographic compatibility, or OS-specific Warden behavior. Do not execute downloaded modules, inspect processes, choose check targets, or run an anticheat service.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet establishes
only that the supplied body is a byte remainder; it does not establish plaintext
structure, authenticity, identity, authorization, game-content validity, or
eligibility. This codec does not transform or inspect Warden bytes. Caller-owned
code may interpret them separately.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md) to the
outer body codecs: independent literal read/write fixtures, exact lengths,
byte preservation, arbitrary input, and direction checks. The body is a remainder,
so every byte sequence is valid at this layer; there are no selector, count,
conditional, truncation, or trailing-byte errors in this field.

- Independent fixtures cover empty, zero, and mixed/high-bit bytes in both directions. They establish the opaque representation, not encryption or inner-command compatibility.
- No encrypted vectors, sequential cipher tests, module/check/hash records, crypto dependency, or crypto API are required because SPEC-058 performs no cryptographic operation.
- Source gaps for plaintext subcommands and OS-specific Warden behavior remain explicit non-claims, not blockers for this outer-body contract.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Pinned wowdecomp revision: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional source references (review status noted per entry; not exhaustive):

- `src/server/game/Warden/Warden.h`
- `src/server/game/Warden/Warden.cpp`
- `src/server/game/Warden/WardenWin.cpp`
- `src/server/game/Warden/WardenMac.cpp`
- Original build-12340 client: `WardenClient_Initialize` at `0x007DA8C0–0x007DA92C` registers `0x02E6` to handler `0x007DA850–0x007DA8BF`; native reader calculates remaining body bytes and passes pointer plus length to runtime Warden state without plaintext field reads. Binary SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

Before implementation, compare both message directions against native
build-12340 evidence, pinned wowdecomp, AzerothCore, and wow_messages. Freeze the
outer remainder contract and independent expected bytes. Do not infer or claim
inner Warden semantics from these codecs. Run all project quality gates, update
coverage/fixture statuses, then move only this completed active spec to
`implemented/`.

## Pinned message declarations

Both pinned wow_messages declarations define one `u8[*payload remainder]`
field named `encrypted_data`. The codec treats this complete remainder as raw
bytes; no inner selector, command layout, cipher state, checksum, or plaintext
meaning is part of this contract.

### `SMSG_WARDEN_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/warden/smsg_warden_data.wowm:1–6`.

Rust codec/re-export: source candidate is the matching Wrath re-export/manual codec; implementation uses this spec's body-only API.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
encrypted_data: u8[*payload remainder]
```

### `CMSG_WARDEN_DATA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/warden/cmsg_warden_data.wowm:1–6`.

Rust codec/re-export: source candidate is the matching Wrath re-export/manual codec; implementation uses this spec's body-only API.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
encrypted_data: u8[*payload remainder]
```
