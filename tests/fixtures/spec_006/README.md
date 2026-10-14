# SPEC-006: reviewed login transfer literals

Build12340/login8; complete login packets, including opcode. [Explicit fixture
matrix](native-cases.md) supplies stable IDs, exact lengths, fields/errors and
independent read/write expectations for all five messages and boundaries. Public
codec tests are implemented in [`tests/spec_006.rs`](../../spec_006.rs); they
exercise every listed fixture, maximum boundaries, strict prefixes and errors.

[Mandatory source/native comparison](../../../docs/evidence/login-native-12340.md):
wow_messages c649e09477528a36472f8c05baff60c0fc7db4d6 cmd_xfer.wowm,
version2 codecs/read/write/size/tests; AC015976f5298ad374c4e6f8a8d22665946cb4ec32
AuthSession eAuthCmd/map/ReadHandler has no transfer reader/writer. Original
CmdXferInitiate008CCB40, CmdXferData008CCC20, FileStatus008CDE60 establish native
applicability/directions/body shapes despite that absence. No false agreement.

Initiate filename0..254 raw bytes/u64LE size/digest16, total26+N; explicit255
rejection follows inspected native clamp/misalignment, not a path policy.
Data u16LE counted bytes0..65535, total3+N. Accept32/cancel34 opcode-only1;
resume33/u64LE offset total9. No file access/MD5 implementation needed.
Synthetic fixtures; local codec tests pass. No capture or native execution
claimed.

[Owning plan](../../../.codex/spec-006-implementation-plan.md).
