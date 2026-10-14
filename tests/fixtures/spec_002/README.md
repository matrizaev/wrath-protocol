# SPEC-002 — Logon challenge replies

Build **12340**, login protocol **8**, opcode **00**, **S→C**.
Every file is a complete unframed login packet, including opcode. Synthetic
independent literals, not captures or valid SRP exchanges. Public codec tests
consume these fixtures; no native execution or capture is claimed.
[Additional native boundary matrix](native-cases.md) supplies19 cases;
[original instruction evidence](../../../docs/evidence/login-native-12340.md)
closes mask/parameter/result questions absent from exercised AC paths.

## Reviewed field order and lengths

| Offset / boundary | Field |
| --- | --- |
| 0 | opcode u8 = 00 |
| 1 | reserved/protocol octet = 00 in both writers |
| 2 | result u8; 00 alone selects success fields below |
| 3..35 | server public key B[32], octets in wire order |
| 35 | G, u8 generator byte count |
| 36..36+G | generator bytes |
| 36+G | P, u8 prime byte count |
| 37+G..37+G+P | prime bytes |
| 37+G+P..69+G+P | salt[32] |
| 69+G+P..85+G+P | CRC salt[16] |
| 85+G+P | security u8 |
| following, if security & 01 != 0 | PIN grid seed u32 LE + salt[16] = 20 |
| following, if security & 02 != 0 | matrix width/height/digit-count/challenge-count, each u8; seed u64 LE = 12 |
| following, if security & 04 != 0 | authenticator-required raw u8 = 1 |

Complete failure length is 3 for the reviewed failure results. Complete success
length is `86 + G + P + 20*pin + 12*matrix + authenticator`.
PIN, matrix and authenticator predicates are **independent**, in that order;
combinations are not mutually exclusive selector variants. G=1/P=32 gives
119/139/131/151/120/140/132/152 bytes for masks 0..7.

Every success fixture below independently specifies:

- B = octets 00 through 1F; generator = 07.
- Prime = `b7 9b 3e 2a 87 82 3c ab 8f 5e bf bf 8e b1 01 08
  53 50 06 29 8b 5b ad bd 5b 53 e1 89 5e 64 4b 89`, little-endian
  fixed-target SRP prime, not host-native integer byte order.
- Salt = 20 through 3F; CRC salt = 40 through 4F.
- Selected PIN: grid seed 11223344, salt 50 through 5F.
- Selected matrix: width 3, height 5, digits 2, challenges 7,
  seed 0807060504030201. These unequal words catch field transposition.
- Selected authenticator: required octet 01.

These values test representation, not cryptographic proof or matrix usability.
No key/proof/session validation occurs in the login payload codec.

## Saved cases

| ID | File | Bytes | Evidence / expected read-write-length or error |
| --- | --- | --- | --- |
| CHALLENGE-MASK-0 | [mask-0.hex](mask-0.hex) | 119 | reviewed layout; security 00, no extensions |
| CHALLENGE-MASK-1 | [mask-1.hex](mask-1.hex) | 139 | reviewed layout; PIN only |
| CHALLENGE-MASK-2 | [mask-2.hex](mask-2.hex) | 131 | reviewed layout; matrix only |
| CHALLENGE-MASK-3 | [mask-3.hex](mask-3.hex) | 151 | reviewed layout; PIN then matrix |
| CHALLENGE-MASK-4 | [mask-4.hex](mask-4.hex) | 120 | reviewed layout; authenticator only |
| CHALLENGE-MASK-5 | [mask-5.hex](mask-5.hex) | 140 | reviewed layout; PIN then authenticator |
| CHALLENGE-MASK-6 | [mask-6.hex](mask-6.hex) | 132 | reviewed layout; matrix then authenticator; retain these when removing PIN from a newly constructed value |
| CHALLENGE-MASK-7 | [mask-7.hex](mask-7.hex) | 152 | reviewed layout; all three independent blocks |
| CHALLENGE-FAIL-BANNED | [fail-banned.hex](fail-banned.hex) | 3 | reviewed; result 03, no tail |
| CHALLENGE-FAIL-ACCOUNT | [fail-account.hex](fail-account.hex) | 3 | reviewed; result 04, no tail |
| CHALLENGE-FAIL-BUSY | [fail-busy.hex](fail-busy.hex) | 3 | reviewed; result 08, no tail |
| CHALLENGE-FAIL-VERSION | [fail-version.hex](fail-version.hex) | 3 | reviewed; result 09, no tail |
| CHALLENGE-FAIL-LOCKED | [fail-locked.hex](fail-locked.hex) | 3 | reviewed; result 10, no tail |
| CHALLENGE-FAIL-UNLOCKABLE | [fail-unlockable.hex](fail-unlockable.hex) | 3 | reviewed operational regression; result 19, actually emitted by AC, missing from gtker result enum |
| CHALLENGE-FAIL-TRAIL | [fail-trailing.hex](fail-trailing.hex) | 4 | reviewed malformed; result 08 completes at offset 3, one trailing octet |
| CHALLENGE-AUTH-SHORT | [auth-short.hex](auth-short.hex) | 119 | reviewed malformed; security 04 @118 without selected authenticator octet; truncation @119 |

For each success mask, assert every public field and presence/absence of all
three blocks, independently construct encoder value, compare exact bytes and
length. Every strict prefix truncates this selected layout. Change neither
result nor flags when truncating: a shorter **different** mask can be valid.
For each reviewed failure assert exact three bytes and reject appended bytes.
Derived mutations add one trailing octet to each success; change G/P to impossible
remaining-byte lengths before allocation; truncate every fixed/variable array.
A constructor with G/P length 256 must report byte-count overflow, not cast to u8.
Native structural G/P lengths0..255 and raw high-mask semantics are now frozen
by original instructions; additional matrix includes0/33/255 and E0/FF. Crypto
eligibility remains separate. No invented parameter normalization or high-bit tail.

## Mandatory two-source comparison

wow_messages pin `c649e09477528a36472f8c05baff60c0fc7db4d6`:

- `wow_message_parser/wowm/login/cmd_auth_logon/challenge_server.wowm:300–343`,
  protocol-8 declaration; `login/common.wowm`, LoginResult/SecurityFlag catalogs.
- `wow_login_messages/src/logon/version_8/cmd_auth_logon_challenge_server.rs`,
  `write_into_vec`, `read_inner` (sync), async counterparts, `size`,
  `as_int`, security wrapper and seven attached source tests. Attached tests
  cover masks 0/1/4/2/6, two duplicate result-05 cases, **not** all eight masks.
- `version_8/security_flag.rs` predicates use nonzero bitwise AND, not equality.
  `clear_pin`/`clear_matrix_card`/`clear_authenticator` incorrectly use
  `reverse_bits()` rather than complement. Packet wrapper repeats that bug;
  `new(inner, pin, matrix, authenticator)` also allows inconsistent mask/tails.
  Do not copy these APIs/invariants. Local immutable construction derives known
  bits from selected blocks; independent mask-6 bytes remain required after
  removing PIN conceptually from mask 7.
- Reader ignores reserved octet; writer fixes 0. Vector writes narrow `len()`
  with `as u8`; local constructors/encoders need checked conversion. Declaration
  says prime <=32; generated reader does not enforce it. That discrepancy does
  not establish whether it is a structural wire or crypto-acceptance boundary.

AzerothCore pin `015976f5298ad374c4e6f8a8d22665946cb4ec32`:

- `src/server/apps/authserver/Server/AuthSession.cpp`,
  `AuthSession::CheckIpCallback:205–211` and
  `AuthSession::LogonChallengeCallback:318–454` are actual packet writers.
- Unknown account/banned/suspended/busy/version/locked failures write only
  opcode, reserved 0, result. Country-lock mismatch @362 actually writes
  `WOW_FAIL_UNLOCKABLE_LOCK` = 19, per `Authentication/AuthCodes.h:48`.
  Gtker protocol-8 catalog stops at 10 and rejects that operational reply.
- Success @416–443 writes B, count 1/generator, count 32/prime, salt,
  `VersionChallenge`, security. Security flags are assigned **only 0 or 4**
  @389–395 in this implementation; PIN/matrix serializer branches exist but
  are not exercised by that assignment. Do not claim operational all-mask
  agreement or copy its all-zero PIN/matrix parameter placeholders.
- All three serialization predicates independently test bits 01/02/04. Widths,
  order, size contributions agree with gtker, including combined branches.
- ByteBuffer numeric `append`/operators and array append preserve LE scalars
  and supplied array octets; no extra alignment or array length is inserted.

## Supplemental client evidence and remaining gaps

Whoa `6923b07f6c6d3d923a20c9d866c7fcb3da443b17`, a build-12340 client
reimplementation, `src/net/grunt/ClientLink.cpp::CmdAuthLogonChallenge:65–254`
reads exactly the three independent blocks, validates reserved zero, and sends
all nonzero results down a failure path. Its `grunt/Grunt.hpp::Result` includes
19 and extends through 20; this is not a verified original binary disassembly.
`src/net/srp/SRP6_Client.cpp::CalculateProof` checks prime/generator lengths
1..32 **after** packet parsing and before SRP proof calculation. Do not copy
that check into wire validation without resolving the boundary explicitly.
Its random generation and other TODOs prevent treating the whole implementation
as an exercised client oracle.

Original CmdAuthLogonChallenge instructions now establish all independent
tails/high bits, result!=0 three-byte failure, reserved00, G/P0..255 and selected
matrix count!=0. See native dossier for exact addresses and stronger-evidence
decisions; no two-reference agreement is claimed for AC's missing branches.
Fixture storage alone is research evidence; public codec tests are maintained
in `tests/spec_002.rs`.

A temporary external Rust probe against pinned public reference APIs read and
re-encoded all eight literals unchanged, reproduced result-19 rejection, and
reproduced `clear_pin` producing mask 00 while retaining matrix/authenticator
bytes. This is source-defect reproduction, **not native client assurance**.
Local public codec tests are maintained in `tests/spec_002.rs`. The probe/reference checkout is not required
by normal builds and was not added as a production/dev dependency.

Original client symbol locators from binana
`722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`, profile
`3.3.5a-windows-386/symbol/gruntclientlink/func.sym`:
`Grunt__ClientLink__CmdAuthLogonChallenge` at VA **008CC3E0..008CC794**.
Symbols alone remain locators. Original executable was subsequently obtained,
hash-verified and instructions inspected, never run; native dossier supplies
that stronger proof. See [SPEC-002](../../../specs/implemented/SPEC-002-login-logon-challenge-replies.md).
