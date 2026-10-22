# SPEC-031 spell-state fixtures

SPEC-031 has 39 admitted body codecs and 10 reviewed catalog-only/nonblocking
rows. This dossier indexes 43 independent valid synthetic body literals plus a
named `0x020D` suffix-rejection input, public test coverage, and per-row
source/native contracts. Bodies omit opcode and framing headers; none are packet
captures.

| Fixture set | File | Messages |
| --- | --- | --- |
| New spell-state bodies and branches | [`messages.hex`](messages.hex) | 39 valid body literals plus one named `0x020D` trailing-byte rejection input |
| Cooldown list empty / two-entry | [`spell-cooldown-empty.hex`](spell-cooldown-empty.hex), [`spell-cooldown-two.hex`](spell-cooldown-two.hex) | `SMSG_SPELL_COOLDOWN` |
| Aura snapshot removal/active mix | [`aura-update-all-mixed.hex`](aura-update-all-mixed.hex) | `SMSG_AURA_UPDATE_ALL` |
| Full-GUID clear target | [`clear-target.hex`](clear-target.hex) | `SMSG_CLEAR_TARGET` |

The 39 valid body IDs in `messages.hex` use `S031-OPCODE-DIRECTION-BRANCH-READ`;
the named `S031-020D-SC-EMPTY-TRAIL` rejection input is separately identified.
Four SPEC-070 bodies retained in separate `.hex` files have stable IDs recorded
in the dossier. Per-opcode field tables, exact source revisions/functions, native
path review, source disagreements, catalog-only decisions, fixture IDs and test
names are in [`contracts.md`](contracts.md). The full `0x0010` candidate-send
review is in [`native-0010-send-audit.md`](native-0010-send-audit.md): all 160
send callsites across 150 functions resolve to other first-word values. The
`0x020D` row documents the active native/wowdecomp ClearFarSight handler and
AzerothCore's commented no-field send. This establishes a valid empty body;
native suffix/EOF behavior remains untraced. Native findings
reference the cached build-12340 image and report artifacts under ignored
`.upstream/native-12340/spec-031/opcode-queries/`; reproducible extraction
commands and evidence limits are recorded there. Static analysis does not prove
captures, frame boundaries, EOF policy or general compatibility.

The 16 public tests in `tests/spec_031.rs` exercise all admitted codec layouts,
exact bytes and lengths, truncation/trailing input, conditional aura fields,
count feasibility, raw unknown values, and arbitrary input for every decoder. A
dedicated `0x020D` regression tests the source-intended empty body and named
suffix rejection without claiming native EOF behavior.
No fuzz target or smoke command exists; no fuzz assurance is claimed.