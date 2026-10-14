# SPEC-060: referral failure result width

Status: **reviewed result-width regression; local codec tests not implemented**.
Build 12340, opcode 0421 S→C, `SMSG_REFER_A_FRIEND_FAILURE`, world body only.
Result is u32 LE; result 9 (NOT_IN_GROUP) selects raw NUL-terminated target name.
Result 8 (NO_TARGET) has no tail. No referral eligibility or account lookup.

| ID | File | Bytes | Expected result |
| --- | --- | --- | --- |
| REFERRAL-NO-TARGET | [no-target.hex](no-target.hex) | 4 | raw result 8, no name; identical write/length |
| REFERRAL-NOT-IN-GROUP | [not-in-group.hex](not-in-group.hex) | 8 | raw result 9, name bytes `41 64 61` (Ada); identical write/length |
| REFERRAL-HIGH-RESULT | [high-result.hex](high-result.hex) | 8 | unsupported selector retains full 00000109; must not decode as result 9 with name Ada |

Synthetic bytes independently chosen to expose a narrowing error. Positive rows
need separate public read assertions and independently constructed write values,
exact length, every strict prefix and trailing checks. High-result case asserts
unsupported-layout category and complete offending u32, not a fabricated known
variant or an error string. It is not proof that native clients emit 00000109.
Other known results, name boundaries and three catalog-only forms still require
research/fixtures; this is not a complete SPEC-060 handoff.

## Source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/social/smsg_refer_a_friend_failure.wowm:30–38`
  correctly casts ReferAFriendError to **u32 on wire**.
  `wow_world_messages/src/world/wrath/smsg_refer_a_friend_failure.rs`,
  `read_inner:39–82`, narrows `read_u32_le` using `as u8` BEFORE enum validation.
  `write_into_vec`, `size` and `as_int` use four-byte results and result-9 CString.
  No attached tests. The defect is decoder truncation, not declaration width.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Handlers/ReferAFriendHandler.cpp:23–64`,
  `WorldSession::HandleGrantLevel`, writes uint32(error), and target name only
  for ERR_REFER_A_FRIEND_NOT_IN_GROUP. `ByteBuffer::operator<<(std::string)`
  appends one NUL. The in-memory u8 error variable does not narrow wire width.
- Supplemental current WowPacketParser generic `HandleRaFFailure` is NOT used
  as Wrath layout proof: it reads a later bit-length string unconditionally.
  This is a counterexample to blindly adopting unversioned parser methods.

[Owning plan](../../../.codex/spec-060-implementation-plan.md).
