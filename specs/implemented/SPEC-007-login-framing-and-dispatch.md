# SPEC-007: Login framing and directional dispatch

Status: implemented.

**Implementation/evidence status:** all16 directional pairs dispatch through
message-specific boundaries; two-source review and native boundary findings
recorded below. Local SPEC-007, architecture, and shared quality gates pass.

Prerequisites: [SPEC-006](SPEC-006-login-patch-transfer.md). Numeric implementation order still applies.

## Goal

Compose all admitted login codecs without assuming a world-style universal length header.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](../COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Expose separate client/server login dispatch over16 admitted message/direction pairs/11 opcodes. Shared numeric opcodes select different direction-specific payloads.
- Login framing is message-specific: challenge requests and realm replies have explicit lengths; fixed packets, counted proofs, and transfer records use their own contracts. An incomplete slice must not be mistaken for an unsupported opcode or a complete malformed message.
- Provide pure consumed-length/incomplete APIs for callers managing streams, alongside exact-one-message decoding. No socket buffering, async I/O, session transitions, or account lookup.
- Native CMD_SURVEY_RESULT04 C→S is owned by SPEC-003 and included in dispatch; complete8+u16 report length. Native proof boundaries: S01 result0=32/result4=4/otherfailure2; S03 success4/failure2; C03=58+30*K. No padding/EOF/buffer-length inference. Prefix incomplete reports0 consumed plus checked minimum_total>input length; exact decoding rejects trailing.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Dispatch all literal fixtures from SPEC-001 through SPEC-006 in both relevant directions; concatenate packets and check exact consumed lengths.
- Split every fixture at every byte; repeated inspection of incomplete input must neither consume a following packet nor manufacture a success result.
- Shared opcodes can form valid alternate directional layouts; do not claim universal historical-origin detection. Known other-direction30 in client/04 in server are unambiguous WrongDirection; unknownFF is UnknownOpcode. Exact-mode structurally disambiguating fixtures fail with typed context.

## Reviewed boundaries and completion gate

[Stream witnesses](../../tests/fixtures/spec_007/README.md) and
[explicit boundaries](../../tests/fixtures/spec_007/native-cases.md) accompany
all earlier accepted packet fixtures. [Original native evidence](../../docs/evidence/login-native-12340.md)
closes proof-result/nonzero-key/survey applicability questions. Exact boundary
scanner/API/error algorithms appear in [implementation plan](../../.codex/spec-007-implementation-plan.md).
Payload families retain codec ownership; no second byte engine/parser framework.

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

## Mandatory source comparison and implementation findings

Reviewed both pinned sources for every owned direction, branch, and conditional
layout before implementing dispatch. Exact payload field corrections remain in
SPEC-001–006; framing does not change payload ownership or those contracts.

- **wow_messages** `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_login_messages/src/logon/version_8/opcodes.rs::{ClientOpcodeMessage,ServerOpcodeMessage}`
  `read`, `write_into_vec`, and sync/async dispatch arms enumerate the eight
  protocol-8 client catalog entries and seven server entries; survey04 is absent
  from protocol-8 dispatch. Inspected matching `read_inner`/writer/size paths in
  `version_8/cmd_auth_logon_challenge_server.rs`,
  `cmd_auth_logon_proof_client.rs`, `cmd_auth_logon_proof_server.rs`,
  `cmd_auth_reconnect_challenge_server.rs`,
  `cmd_auth_reconnect_proof_server.rs`, and `cmd_realm_list_server.rs`, plus
  version-2 `cmd_realm_list_client.rs` and `cmd_xfer_{initiate,data,accept,resume,cancel}.rs`.
  These readers establish field/count order, not complete stream ownership.
  Notable conflicts retained from the owning specs: generic proof padding,
  reconnect-proof unconditional u16, ignored realm enclosing size/footer, and
  string-only transfer fields are not adopted. The result-specific native proof
  boundaries override those source candidates. `survey_result.wowm` and its
  protocol-3 codec are not protocol-8 applicability evidence by themselves.
- **AzerothCore** `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/apps/authserver/Server/AuthSession.cpp::InitHandlers` and
  `ReadHandler` register/route incoming C→S challenge, proof, reconnect, and
  realm-request opcodes. `HandleLogonChallenge`, `HandleLogonProof`,
  `HandleReconnectChallenge`, `HandleReconnectProof`, and `HandleRealmList`,
  with `LogonChallengeCallback`, `ReconnectChallengeCallback`, and
  `RealmListCallback`, were inspected for reads/writes. Exercised proof failures
  emit result04 plus u16, while version failure09 is unpadded; reconnect success
  emits flags and failure09 is unpadded. Realm output uses a u16 advertised
  body, u32 header, u16 count, records, and footer0010. `ReadHandler`'s
  challenge preflight is not adopted as a native prefix threshold. AC has no
  survey04 or transfer handlers; this absence is not exclusion evidence. No
  handler registration, status, account rule, or operational cap becomes a
  library wire-validity rule.
- **Native conflict closure:** inspected original build-12340 `Grunt::Receive`
  and command readers/writers in the identity-verified executable documented in
  [login-native-12340.md](../../docs/evidence/login-native-12340.md). These settle
  challenge advertised lengths, logon/reconnect proof result selectors,
  nonzero reconnect telemetry, transfer boundaries, and survey04 applicability.
  In particular S01 is result0=32/result4=4/other=2; S03 is success4/failure2;
  C03 is58+30*K. No source's parser preflight or stream buffer size overrides
  those native command boundaries. The resulting choices match the explicit
  scanner table; no material evidence gap remains.

## Implemented public API and test evidence

`src/login/framing/{mod.rs,error/mod.rs}` exports separate client/server
`LoginPrefix` decoders and exact-one-packet decoders, owned static message enums,
exact-size observations, and direct contained-payload encoders. Prefix scanning
uses shared `codec::Reader`, performs no payload allocation before a complete
boundary, and returns no progress/state on incomplete or error. No socket,
crypto, session, trial-decoder, buffering, or generic message registry was added.

`tests/spec_007.rs` explicitly selects every literal fixture path from all six
payload specs. It checks all16 message directions, proof result/mask/count
branches, survey, realm, and transfer boundaries; every strict split of accepted
fixtures and every split of malformed fixtures is re-inspected. It asserts independent semantic fields and exact sizes,
exact-mode trailing errors, incomplete-to-exact truncation mapping, typed child
errors, three-packet streams, opcode-looking survey bytes, wrong-direction and
unknown opcodes, native proof regressions, and arbitrary input. Stable SPEC-007 stream
fixture IDs: `L007-SERVER-TWO-FAILURES`, `L007-SERVER-FOUR-THEN-TWO`,
`L007-CLIENT-OPCODE-ONLY`, `L007-CLIENT-SURVEY-FOLLOWED`,
`L007-UNKNOWN-OPCODE`, `L007-WRONG-DIRECTION`. Payload fixture IDs remain linked
in their owning SPEC-001–006 dossiers and `tests/spec_007.rs`; inputs are
synthetic independent literals, not captures or oracle encoder output.

Fuzz infrastructure remains absent; arbitrary-input properties are not fuzz
assurance. `cargo test --test spec_007`,
`cargo test --test architecture --test target`, and `make check` passed locally.
Hosted CI was not run. Login framing owns no session/runtime behavior.
