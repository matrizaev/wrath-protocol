# SPEC-001: challenge request fixtures

Status: **implemented and archived; public codec tests and full repository gate pass**.
Target: WoW 3.3.5a build 12340, login protocol 8, C→S, complete login packets
including opcode. Derived by hand from field widths and integer byte order;
not captures or oracle output. Account restrictions remain caller policy.

## Cases and expectations

| ID | File | Bytes | Expected result |
| --- | --- | --- | --- |
| S001-LOGON-A | [logon-a.hex](logon-a.hex) | 38 | Logon; account `TEST`; platform `36 38 78 00`, OS `6e 69 57 00`, locale `53 55 6e 65`; UTC -300; IP 192.0.2.10 |
| S001-RECONNECT-B | [reconnect-b.hex](reconnect-b.hex) | 37 | Reconnect; account `ÉA` (three UTF-8 bytes); platform `43 50 50 00`, OS `58 53 4f 00`, locale `55 52 75 72`; UTC 180; IP 203.0.113.7 |
| S001-BAD-PROTOCOL | [bad-protocol.hex](bad-protocol.hex) | 38 | `UnsupportedProtocol { actual: 7 }`; otherwise S001-LOGON-A |
| S001-BAD-NAME-LENGTH | [bad-name-length.hex](bad-name-length.hex) | 38 | `InconsistentNameLength { body_length: 34, name_bytes: 3 }`; reject before name allocation |
| S001-BAD-UTF8 | [bad-utf8.hex](bad-utf8.hex) | 38 | `InvalidAccountUtf8`, invalid byte at absolute offset 34; declared lengths consistent |
| S001-TRAILING | [trailing.hex](trailing.hex) | 39 | shared `TrailingBytes { offset: 38, remaining: 1 }` |

Positive packets share game tag `57 6f 57 00`, version `03 03 05`, build
`34 30`; declared bodies are 34 and 33 bytes respectively. Assert every public
field, variant, opcode and cached length. Independently construct both public
values for literal write comparisons. Every strict prefix of either positive
packet must fail with truncation. Negative cases are decoder inputs only; do
not construct invalid trusted messages to reproduce them.

## Two-source provenance

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/login/cmd_auth_logon/challenge_client.wowm:1–39`,
  `cmd_auth_reconnect/challenge_client.wowm:5–23`; corresponding
  `wow_login_messages/src/logon/all/cmd_auth_*_challenge_client.rs`,
  `read_inner`, `write_into_vec`, `size`, and attached tests.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/apps/authserver/Server/AuthSession.cpp`, packed
  `AUTH_LOGON_CHALLENGE_C`, `AuthSession::ReadHandler`, `HandleLogonChallenge`,
  `HandleReconnectChallenge`.
- Both agree on offsets and `body_length = 30 + account_byte_count`.
  Reference permissive constant/length reads and unchecked narrowing are not
  adopted. AzerothCore's account cap and tag interpretation are server policy.
  Attached older-build source tests are not build-12340 capture evidence.

[Additional literal boundaries](native-cases.md): empty, embeddedNUL and maximum
255 account bytes. Public tests in `tests/spec_001.rs` exercise all three saved
packets. Original PackLogon corroboration and verified artifact identity:
[native evidence](../../../docs/evidence/login-native-12340.md).

Full contract/error priority and additional boundary/property obligations:
[owning plan](../../../.codex/spec-001-implementation-plan.md). These files are
the durable literal inputs; inline plan hex remains readable documentation and
must agree byte for byte when changed.
