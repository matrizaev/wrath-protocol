# Architecture bootstrap and implementer entry point

The architecture in [architecture.md](architecture.md) is binding. This page
records what exists, what remains to implement, and how feature work reuses it.
The bootstrap records shared foundations established while implementing
[SPEC-001](../specs/implemented/SPEC-001-login-challenge-requests.md); later specs
reuse them. SPEC-001 through SPEC-058 are implemented and archived. SPEC-059 has all 21 admitted codec directions implemented and required local checks passed; independent review remains pending. SPEC-057 resolves 29 owned rows: 21 codec-bearing slots across 22 directions and eight reviewed catalog-only/nonblocking rows, 39 independent accepted literals across 41 fixture IDs, 13 focused codec tests, and per-row native instruction/four-source review. Review follow-up synchronizes all 15 codec-bearing opcode catalog slots, resolves both `0x0329` directions, and tests all 22 directions through public resolvers; the current catalog snapshot records 971 implemented and 339 unimplemented slots. This does not close SPEC-010's native catalog census. Required local gates pass; capture, fuzz, native-EOF, and hosted-CI assurance remain unclaimed. SPEC-056 closes 19 codec directions across 19 slots with 54 independent fixtures, 15 public tests, and per-row native/four-source review; capture, fuzz, native-EOF, and hosted-CI assurance remain unclaimed. SPEC-054 adds eight native-evidenced achievement codecs across eight codec-bearing slots, one reviewed catalog-only/nonblocking slot, 13 valid and seven malformed independent bodies, eleven focused public tests, and a per-row native/four-source dossier. No capture, fuzz, native EOF, or hosted-CI assurance is claimed. Final local `make check` passed, including nightly formatting, all-target/all-feature Clippy, full all-feature tests (including architecture tests and doctests). Focused `cargo test --test spec_054` and `cargo clippy --test spec_054 --lib -- -D warnings` also pass. SPEC-044
covers 24 typed codecs across 26 slots, two reviewed catalog-only/nonblocking
dispositions, 71 independent valid body fixtures, six malformed regression
fixtures, and 39 focused tests. SPEC-045 covers 40 directional codecs, five
reviewed catalog-only/nonblocking rows, 59 independent synthetic fixtures, and
21 focused tests, including strict-prefix cases for flat voice records, explicit
opcode identity checks, an independent maximum-roster decode fixture, and
session-key `Debug` redaction regression. Independent flat-record fields are
public per source API policy. Both `SMSG_CHANNEL_LIST` display branches use native signed-i32
count-loop semantics; its client message opcode constants are `u32`, server
constants `u16`, with compile-time directional coverage. Its arbitrary-input
property checks successful decode/re-encode stability. Evidence dossier records
native/source review and limits. SPEC-046 adds 31 directional guild codecs across
28 slots and one reviewed catalog-only/nonblocking row; 24 valid synthetic independent
fixtures plus one malformed `u32::MAX` roster-count fixture and twelve focused tests
cover exact reads, separately constructed writes, selector/count branches,
decoder-verified string bounds, flat wire-record fields,
malformed inputs, and arbitrary data. The [owner spec](../specs/implemented/SPEC-046-guilds.md),
[review dossier](evidence/spec-046-review.md), and [fixture index](../tests/fixtures/spec_046/README.md)
record contracts and evidence limits. SPEC-047 adds 15 directional guild-bank codecs across 12 slots and 32 independent synthetic body fixtures: 28 ordinary canonical cases, two maximum-valid-capacity string cases, and two missing-terminator overflow inputs. Twenty focused tests plus five public fixture integration tests cover exact reads, separately constructed exact-byte writes and encoded-length agreement, zero tab/slot counts, zero log entries, and every money/move log selector, populated items with zero random-property ID and absent seed, nonzero raw swap `unknown2`, every fixture prefix/trailing byte, conditional layouts, count maxima/feasibility, invalid selectors/booleans, NUL-inclusive native `GetString` capacities `0x40`/`0x100`/`0x2000`, enforced by inbound decoders and fallible S→C constructors, with encode/length revalidation, missing-terminator rejection before parsing unreachable fields, and arbitrary-input properties that re-encode successful decodes and confirm they remain valid. Native/source findings, all 193 literal-hit dispositions, and evidence limits are recorded in the [archived owner spec](../specs/implemented/SPEC-047-guild-banks.md), [review dossier](../tests/fixtures/spec_047/native-review.md), and [fixture index](../tests/fixtures/spec_047/README.md). Nightly formatting, all-target/all-feature Clippy, all-feature tests/doctests and `make check` pass for this completion pass. Hosted CI, fuzz infrastructure, and live-client captures remain unavailable.
SPEC-048 adds 19 directional petition/tabard codecs across 16 slots, 26 independent
synthetic fixtures, and eleven public integration tests, including independent maximum-count
signature bytes and construction-bounded petition string types. `SMSG_PETITION_SHOWLIST`
accepts at most ten entries because native client writes the count into fixed
ten-record storage before a later display-path clamp. Its native/source dossier
resolves all 19 directions and 363 literal hits; no row is catalog-only. All 16
runtime catalog entries expose implemented codec status and reviewed directions;
the independent SPEC-010 snapshot and resolver test cover all 19 directions.
Required local gates pass. Native string
capacities, the rename-buffer branch, raw values, both turn-in lengths, the
showlist count-11 rejection, and active `0x038F` handler are preserved. No capture, hosted CI, or fuzz assurance is claimed; see the
[archived spec](../specs/implemented/SPEC-048-petitions-and-tabards.md),
[native review](../tests/fixtures/spec_048/native-review.md), and
[fixture index](../tests/fixtures/spec_048/README.md).
SPEC-049 implementation and native/source review are complete: 33 codecs across
38 directions, five reviewed catalog-only dispositions, 94 independent synthetic
fixtures and 37 public tests. Stable-pet names have no codec-local length cap;
the native full-buffer path consumes an 80-byte name followed by NUL and then
reads state. Stable-list native receiver safety allows at most five state-bit-2
rows with no following row, while clear-bit rows reuse native index. `StabledPet`
exposes independent wire fields with a validated name newtype. Exact per-direction
contracts, source comparisons, false-positive literal review, stable-list loyalty,
capacity and GUID-only corrections are in the
[archived owner spec](../specs/implemented/SPEC-049-pets-and-stables.md),
[native dossier](evidence/spec-049-review.md), and
[fixture index](../tests/fixtures/spec_049/README.md). Nightly formatting,
all-target/all-feature Clippy, all-feature tests/doctests, and `make check` passed. Fuzz, capture and hosted-client assurance are not
claimed.
MOTD exposes its preserved raw count, including distinct negative values. GM
foreign-whisper, battleground `0x24..=0x26`, achievement `0x30..=0x31`, and GM
count-boundary routes have independent GM-opcode fixtures proving GM-name
omission and achievement tails. Native `GetString` limits are enforced for all
bounded inbound CStrings. Required local format, Clippy, all-feature
tests/doctests and shared `make check` gates pass on
this worktree; see [SPEC-046 archived record](../specs/implemented/SPEC-046-guilds.md),
[its evidence dossier](evidence/spec-046-review.md), and
[fixture index](../tests/fixtures/spec_046/README.md). Completed specs remain
ready for independent review. Earlier independent review remains pending for
SPEC-027 through SPEC-035 and SPEC-038. SPEC-069 is complete under its explicit
order exception. Hosted CI, fuzz assurance, and live-client captures remain
unavailable. This page is implementation status, not a new protocol feature or
order.

[Current SPEC-001–009 handoff](evidence/spec-001-009-readiness.md) records
reviewed research contracts/fixtures; this page records subsequent
implementation and validation status. SPEC-008 now follows
user-approved wow_srp trust policy: document/accept dependency panics, without
patches, panic catching or deterministic RNG test gates. SPEC-070's user-approved out-of-order delivery added 75 codecs and reused 57
across canonical owners, including native-only `0x0313`. Each selected codec has
owner-specific literal fixtures and public tests. `make check` passes on the
current worktree. The current native-trace rule requires direction and body layout to be
established by disassembly, subject to the active-handler empty-body rule; the
earlier delivery needs review against that rule. Native-first priority resolves the target-string
disagreement in favor of a fixed 128-byte raw field.
SPEC-030 completed its canonical owner scope with 20 admitted body codecs and
two reviewed catalog-only/nonblocking dispositions. SPEC-031 completed 39
admitted spell-state directions and ten reviewed catalog-only/nonblocking rows,
with 43 valid independent bodies, one named `0x020D` trailing-byte fixture and
16 public tests. The valid `0x020D` empty body follows the active-handler rule: native and
wowdecomp clear-far-sight handlers read no fields; AzerothCore's commented
construction/send corroborates zero fields. Native suffix policy remains
unproven. Its per-row evidence and local gates are
recorded in [the archived spec](../specs/implemented/SPEC-031-aura-cooldown-and-spell-state.md)
and [fixture dossier](../tests/fixtures/spec_031/contracts.md). SPEC-034 has
since reviewed its ten SPEC-070-delivered inventory bodies through canonical
native/source review; other SPEC-070 selections need review against current
native-trace requirements and canonical-owner contracts. No captures,
client execution, hosted CI, or fuzz assurance establish full build-12340
compatibility. Canonical owner completion and Rustshire migration remain
separate work; SPEC-036 loot/roll scope is implemented and archived. SPEC-071
is implemented as a bounded out-of-order slice, retaining 69 of 73 rows named
in Rustshire audits (64 codec-work rows, two catalog-only dispositions, and
three SPEC-034 reuses). Canonical SPEC-040 is implemented and archived. All 41 quest opcode slots
resolve to 34 directional codecs across 33 codec-bearing slots and eight
reviewed catalog-only/nonblocking dispositions; its evidence dossier records
all eight final row decisions, source comparisons, native trace limits, and
fixtures. SPEC-040 adds no full compatibility claim. User-approved SPEC-071
source-consensus exceptions remain limited to `0x018B`, `0x018D`, `0x018F`, and
`0x0192`; no native opcode association is claimed for those rows. See
[SPEC-040 review](evidence/spec-040-review.md) and its
[fixture dossier](../tests/fixtures/spec_040/README.md).
`0x0181` and `0x0489` remain separately reviewed
catalog-only/nonblocking rows; `0x01B6` has a valid empty body under the
active-handler rule. Canonical SPEC-044 now adopts its three retained SPEC-071
codecs (`0x0299`, `0x0331`, `0x0332`), closes `0x03B2` as reviewed
catalog-only/nonblocking, and traces both direct and queued `CMSG_MESSAGECHAT`
Battle.net layouts. Canonical SPEC-049 now owns the pet-message codecs and five reviewed
catalog-only dispositions; stable-list names have no codec-local length cap.
The codec accepts an 80-byte content name plus NUL; native `GetString` skips
that NUL after filling its 80-byte destination, and handler reads state. No
later rejection was established.
Native corrections make runtime `0x02C6` match the
conditional spell-ID tail and `0x0191` match the native two-u32 quest-ID/failure-
reason route. SPEC-071 itself changed no catalog entries. See the
[per-row evidence ledger](evidence/spec-071-source-binding-map.md#spec-071-native-trace-completion-checkpoint).
Keep source findings in owner specs/dossiers, not runtime availability states.
Unnamed future messages are out of scope. SPEC-029 through SPEC-058 are implemented and archived; SPEC-059 implementation and required local checks are complete; independent review remains pending. SPEC-055 resolves 37 slots with 36 native-evidenced codec directions across 36 slots and one reviewed catalog-only/nonblocking row; 45 independent synthetic fixtures, 18 focused public tests plus one arbitrary-input proptest case, native dossier and coverage updates complete; archived local gates passed; the raw-u32 event-type correction also passed focused `cargo test --test spec_055` and `make check`, including the high-bit regression. Arbitrary-input properties exist; dedicated fuzz target/smoke infrastructure is unavailable. No capture, native EOF, or hosted-CI assurance is claimed (see [archived spec](../specs/implemented/SPEC-055-archived.md), [native dossier](../tests/fixtures/spec_055/native-review.md), and [fixture index](../tests/fixtures/spec_055/README.md)). SPEC-057 closes 29 rows with 21 codec-bearing slots / 22 directions and eight reviewed catalog-only rows. SPEC-058 is archived; SPEC-059 remains current pending independent review/closure. SPEC-051 resolves all 47 owned rows with 34 codec-bearing slots / 37 directional codecs, 13 reviewed catalog-only dispositions, 47 independent accepted literals, five malformed count fixtures, one malformed arena-name decoder fixture, three named count regressions, 22 public tests including all 37 opcode value/directional-width checks, and encoded-body-length agreement for all admitted directions. Position and battleground/arena PvP-objective counts reserve mandatory suffix bytes before allocation; maximum objective counts fail before allocation in both score variants, and arena-name decoding rejects 96 content bytes before NUL. Arbitrary-input testing now exercises every admitted decoder. `0x046F` stays catalog-only because native trace establishes only an 8-byte read prefix, not complete body length; lower-source three-u32 writers do not establish native contract. Per-row native/four-source review, disagreements, limits, and fixture derivations are in [the archived owner spec](../specs/implemented/SPEC-051-battlegrounds-and-pvp.md), [review dossier](evidence/spec-051-review.md), and [fixture index](../tests/fixtures/spec_051/README.md). Required local quality gates pass; no capture, native EOF, fuzz, or hosted-CI assurance is claimed. SPEC-052 covers all 40 owned slots with 31 codec-bearing slots / 32 directions and nine reviewed catalog-only dispositions; 57 independent synthetic bodies, 13 public tests, bounded native CString decode/encode limits, four-source/native review, and required local gates complete. Numeric `0x04C7` routes to a full-GUID receiver under the native `SMSG_ARENA_OPPONENT_UPDATE` alias; AzerothCore/catalog name is `SMSG_ARENA_UNIT_DESTROYED`. Independent flat commentator records expose public fields; arbitrary-input properties re-encode successful decodes, verify encoded lengths, and re-decode for equality. No capture, native EOF, fuzz, or hosted-CI assurance is claimed. SPEC-053 resolves 28 slots with 27 native-evidenced body codecs and one reviewed catalog-only/nonblocking disposition, 47 valid independent synthetic bodies, nine malformed count/string-boundary regressions, 16 public tests, a complete row-by-row native/source review, and an adjudication of all 155 cached exact-immediate literal hits. Count checks and variable comments reserve mandatory suffixes and sibling minimums before allocation/iteration. No capture, native EOF, fuzz, or hosted-CI assurance is claimed. SPEC-054 resolves eight native-evidenced achievement codecs and one reviewed catalog-only row, with 13 valid and seven malformed independent bodies including separate decoder and encoder coverage for the maximum server-first name; see its archived spec and evidence dossier. SPEC-058 is archived; SPEC-059 remains current pending independent review/closure. SPEC-041 admits seven gossip/NPC
codecs and closes only `0x0181` as reviewed catalog-only/nonblocking; `0x01B6`
is a valid empty body under the active-handler rule. Its twelve independent
fixtures, native/source comparisons, 32-option clamp/cursor behavior, u32
NPC-text language and quest-level corrections, raw gossip flag octets, and
evidence limits are recorded in [the evidence dossier](evidence/spec-041-gossip-review.md)
and [fixture index](../tests/fixtures/spec_041/README.md). New test guidance
calls for labeled tables/proptest at first actual decoder-test use, not
speculative dependencies in this bootstrap.

SPEC-042 is implemented and archived: 55 opcode slots have codecs covering 61
direction-specific contracts; three slots and two additional directions have
bounded catalog-only dispositions. S→C `0x03C6` and six newly admitted active-
handler messages have valid empty bodies; native EOF behavior remains untraced.
All 1,561 exact literal hits and all 58 per-row native/source reviews are closed.
The dossier records source discrepancies, native trace limits, and final
disposition of party stats/aura/pet/vehicle-seat fields, group-list branches,
raid targets, and ready checks. `tests/spec_042.rs` enters 73 tests split under
`tests/spec_042_suite/`; fixture index lists 124 independent synthetic bodies,
including six newly added empty-handler fixtures, zero-entry partial raid-target
update, zero/all-64 aura-mask boundaries, and both ready-check-finished
directions. The current all-feature test suite and shared `make check` pass,
including these tests. Hosted CI has not run; live-client captures and fuzz
infrastructure remain unavailable. No universal native EOF or full compatibility
claim is made. See [archived spec](../specs/implemented/SPEC-042-groups-and-raids.md),
[evidence dossier](evidence/spec-042-review.md), and
[fixture index](../tests/fixtures/spec_042/README.md).

SPEC-043 is implemented and archived: all 24 social/contact/WHO opcode rows
have exact-body codecs, including native-only `SMSG_RWHOIS`; 35 synthetic
independent body fixtures and twelve focused public tests cover layouts,
conditional branches, truncation, trailing bytes, count/string bounds, raw
values and arbitrary input.
Per-row native traces, frozen source revisions, disagreements, and limits are
in [the evidence dossier](evidence/spec-043-review.md) and
[fixture index](../tests/fixtures/spec_043/README.md). After this correction, nightly formatting, all-target/all-feature Clippy,
all-feature tests/doctests and shared `make check` pass.
Hosted CI has not run. Both stand-state layouts have
direct native sender/receiver traces; no SPEC-071 exception applies. WHO and
WHOIS response strings enforce native receiver buffer capacities (47/95/255
content bytes). The `0x041A` codec accepts native-consumed result-only error
bodies and canonical 12-byte server output; no native EOF or error-body length
is claimed. No captures, differential oracle tests, fuzz infrastructure, or
universal native EOF assurance are claimed.

SPEC-016 is implemented and archived. Fourteen reviewed liveness, logout,
time/speed, time-sync and movie bodies have public exact-byte/error/property
tests in `tests/spec_016.rs`. KEEP_ALIVE's native empty body is implemented.
[Native BOOTME endpoint review](../tests/fixtures/spec_016/native-bootme.md)
resolves console registration/dispatch, material sender literals and receiver
registrations, closing that row as reviewed catalog-only/nonblocking. No guessed
BOOTME body codec or global typed dispatch was added. Public opcode evidence
`ReviewedCatalogOnly` distinguishes this disposition from mere missing gtker
layout. SPEC-017 is implemented and archived:25 admitted opcode rows /26
query bodies, including full item/gameobject/creature templates and native19-slot
inspect updates. Eight remaining inventory rows are reviewed catalog-only /
nonblocking, not codec-supported:
[native endpoint review](../tests/fixtures/spec_017/native-catalog-review.md).
[Archived spec](../specs/implemented/SPEC-017-queries-and-template-responses.md)
freezes per-message source/native contracts, signed stat-count and mask decisions,
missing source paths and independent fixture IDs. ORACLE-017/TEMPLATES/ITEM-INSPECT
retain corrections; caller gameplay filtering never becomes wire validation.
SPEC-018 implements `world::movement::info`: separate u32/u16 masks, validated
transport/pitch/jump/spline presence, raw u32 fall time and F32Bits physical jump
slots A/B. Complete and consumed-length prefix codecs reuse existing checked
Reader/Writer, GUID and vector helpers, with no new dependency or lint exception.
Eight public tests exercise130 literal shapes, raw bits, every prefix/trailing
boundary, constructor failures, arbitrary bytes and structured nested values.
[Archived spec](../specs/implemented/SPEC-018-movement-info.md) records exact
source/native review and remaining unknown trig labels/native EOF policy.
SPEC-018 has no opcode ownership. SPEC-019 now implements24 distinct
`world::messages::player_movement` body types over47 admitted directions:
23 bidirectional events plus native S→C034A. Both directions independently trace
packed mover GUID + corrected MovementInfo; no counter/speed/boolean tail.
[Archived SPEC-019](../specs/implemented/SPEC-019-player-movement.md) and
[evidence/fixtures](../tests/fixtures/spec_019/README.md) retain per-row source/
native locators, shared-helper branches, literal findings and independent IDs.
28 public tests plus doctest cover130 nested literal shapes for each body,
maximum97/trailing98, all prefixes, raw bits, distinct mover/transport GUIDs,
direction/framing, typed error context and arbitrary/structured properties.
No new dependencies, byte helpers, production macros or lint exceptions.
Local `make check` passes; native EOF/trig labels, hosted CI and fuzz limitations
remain explicit. [SPEC-020](../specs/implemented/SPEC-020-movement-control-and-acknowledgements.md)
is implemented and archived:80 admitted opcode rows /
81 directions in `world::messages::movement_control`, plus18 reviewed catalog-only
nonblocking rows with no codecs. Concrete payloads and typed opcode-kind enums
share independently reviewed equal-field layouts without a generator or global
dispatch. [Final contracts](../tests/fixtures/spec_020/contracts.md),
[fixture dossier](../tests/fixtures/spec_020/README.md) and
[bounded native review](../tests/fixtures/spec_020/catalog-review.md) record
source/native comparisons, corrections,16 literals, all130 nested movement
shapes and33 public tests plus doctest. [Computed-opcode correction](../tests/fixtures/spec_020/native-computed-opcodes.md)
admits native00E0 charm-port previously missed by literal screening and records
remaining-exclusion/indirect-producer recheck. Corrected packed GUIDs, float apply tails,
raw control octets and command/update distinctions have named regressions.
SPEC-021 now implements all29 monster/spline rows /29 directions in
`world::messages::monster_movement`, plus shared validated spline/path/offset
records in `world::movement::spline`. [Archived spec](../specs/implemented/SPEC-021-monster-and-spline-movement.md),
[contracts](../tests/fixtures/spec_021/contracts.md) and
[native review](../tests/fixtures/spec_021/native-review.md) record every row,
zero-count mandatory vectors, packed-root and spline-done GUID corrections,
source gaps and independent fixture IDs.14 public tests plus doctest exercise
all facing/effect/smooth/transport layouts,130 nested movement shapes,
all notification kinds, count/packing/EOF boundaries and properties.
No later codec, new dependency, byte helper or lint exception added.
Local `make check` passes nightly formatting, all-target/all-feature Clippy,
all-feature tests/doctests and architecture checks.
SPEC-017 has63 public fixture/property tests (56 query,7 inspect/catalog), plus14
architecture guards. Shared Writer gains signed-i32 LE append with its first
item/inspect users; no new dependency, local byte engine or lint exception.
Catalog metadata and independent snapshot agree with delivered codecs and eight
reviewed exclusions. Hosted CI and fuzz assurance remain unavailable.

SPEC-022 implements16 transfer/teleport/bind opcode slots /17 directions in
`world::messages::transfer`;3 other owned slots are reviewed catalog-only /
nonblocking, not codec-supported. [Archived contract](../specs/implemented/SPEC-022-world-transfer-and-teleports.md),
[final native/source review](../tests/fixtures/spec_022/contracts.md) and
[fixture dossier](../tests/fixtures/spec_022/README.md) retain C6 computed client
sender,0157 two-word reply,02EB no-area correction, C7 direction-specific bodies,
standard-manager applicability and bounded opposite-direction/catalog exclusions.
17 public tests plus doctest exercise independent read/write/size/prefix/trailing
fixtures, all130 nested MovementInfo shapes, raw values, GUID boundaries,
constructor/error sources and arbitrary/structured properties. No new dependency,
byte helper, production macro or lint exception. SPEC-023 implements16
taxi/mount bodies across16 directions and records five bounded reviewed
catalog-only rows. [Archived spec](../specs/implemented/SPEC-023-taxi-and-mount-messages.md),
[contracts](../tests/fixtures/spec_023/contracts.md), [native review](../tests/fixtures/spec_023/native-review.md),
and [20 independent literals/10 public tests](../tests/fixtures/spec_023/README.md)
record closure. SPEC-024 implements ten vehicle bodies across ten directions;
three other rows are reviewed catalog-only/nonblocking. Its [pinned-source review](../tests/fixtures/spec_024/source-review.md),
[native endpoint review](../tests/fixtures/spec_024/native-review.md),
[17 independent bodies](../tests/fixtures/spec_024/README.md), and ten public
tests cover all rows, both movement-bearing branches, all 256 seat octets, GUID boundaries, strict prefixes,
trailing bytes, direction/framing, and arbitrary inputs. No packet capture or
fuzz assurance is claimed. SPEC-027 implements ten gameobject bodies across
ten directions and keeps `0x0014` as bounded reviewed catalog-only/nonblocking,
without a guessed codec. Animation, area-trigger, object-sound, and spell IDs
use distinct lossless `u32` newtypes (`GameObjectAnimationId`, `AreaTriggerId`,
`ObjectSoundId`, `SpellId`) to prevent namespace mixing without filtering values.
[Archived spec](../specs/implemented/SPEC-027-gameobject-interactions.md) and
[source/native dossier](../tests/fixtures/spec_027/README.md) record row
evidence, field contracts, source divergences, bounded exclusions and fixture
coverage. It contains 35 valid independent literals (including positive and
negative signed destructible changes; zero, maximum, and typed animation,
trigger, sound, and spell IDs; and full-GUID zero/u64::MAX cases for every
full-GUID message body) plus a
malformed AC multiline sender-output witness; native handling of its unread
suffix remains unknown. `tests/spec_027.rs` has 21 public tests, including all
valid-literal prefix/trailing cases, full-GUID boundary reads/writes, malformed
sized-NUL inputs, signed i32/u32 boundaries,
and arbitrary bytes. Its arbitrary-input property also runs each valid fixture
through decode, encode/length agreement, and re-decode; packed GUIDs compare
canonical decoded meaning. Message constructors use `try_new`, and every body
length observation returns `Result<usize, GameObjectError>`. Local `make check`
passes; hosted CI and fuzz assurance are unavailable, and independent review is pending.
SPEC-028 implements all 24 combat-control/duel rows, including native-only
`0x0298`, with 33 valid independent literals and one malformed duel-name input.
Native evidence corrects attacker-state conditional arrays/tail, environmental
damage GUID/order, and the empty `0x0149` body. Thirteen public tests cover exact reads, separately constructed writes, lengths,
all prefixes/trailing bytes, individual attacker-state selector bits, maximum
count, arbitrary inputs, structured raw bits, and direction-specific opcode
constant widths. See the
[archived spec](../specs/implemented/SPEC-028-combat-control-and-duels.md) and
[source/native dossier](../tests/fixtures/spec_028/README.md). Local gates pass;
independent review pending; hosted CI and fuzz assurance unavailable.
SPEC-022 through SPEC-029 pass local `make check`
(nightly format, all-target/all-feature Clippy, all-feature tests/doctests
and architecture). Hosted CI has not run. Ignored native
cache retains identity-verified PE and initialized data; SPEC-022 adds 30
boundary-aligned disassembly windows, while SPEC-028 adds focused reviewed
endpoint windows. SPEC-029 adds no native artifacts; it reuses checked native
cache data. Reproducible scripts/docs/checksums avoid temporary-path dependence.

SPEC-029 implements 12 admitted death/resurrection directions; only
`0x01E5 CMSG_GHOST` remains reviewed catalog-only/nonblocking. Its 21 canonical
body fixtures plus one noncanonical packed-GUID witness and twelve public tests
cover native raw resurrection flags, rejection of the AC-only `NO_RES_TIMER`
extension, full/packed GUIDs, raw millisecond delay, map sentinel/float words,
malformed sized names, truncations, suffixes, arbitrary input, and structured
nested offers. Native review corrects wow_messages' one-byte resurrection
suffix, seconds conversion, and closed death-location Map. `0x0252
SMSG_RESURRECT_FAILED` has a valid empty body: its native/wowdecomp active
player-refresh action reads no fields; the ArcEmu-only wow_messages u32 is not
Wrath layout. Native EOF remains untraced. The admitted `0x037A` empty-body
codec retains native unread-suffix limitations. See [archived SPEC-029](../specs/implemented/SPEC-029-death-and-resurrection.md),
[fixtures](../tests/fixtures/spec_029/README.md), and
[native/source review](../tests/fixtures/spec_029/native-review.md). Current
non-test gates passed as recorded above; tests were not run. Independent review,
hosted CI, packet captures, client execution, and fuzz assurance remain unavailable.

## Available foundations

| Foundation | Location | Implemented contract |
| --- | --- | --- |
| Fixed target | `types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION}` | Build 12340, version 3.3.5, login 8; no version negotiation |
| Public API test | `tests/target.rs` | Fixed build, client version, and login protocol constants |
| Structural guards | `tests/architecture.rs`, `tests/support/` | Fourteen tests: repository checks, adversarial fixtures, and semantic message-module naming; all pass |
| Completion command | `Makefile`: `make check` | Sole gate definition: nightly formatting, Clippy, and tests/doctests |
| Hosted CI definition | `.github/workflows/check.yml` | One quality job running `make check` on push and pull requests |
| SPEC-001 request codecs | `login::messages::challenge_request` | Complete logon/reconnect request encode/decode with bounded shared reader/writer |
| SPEC-002 logon challenge reply | `login::messages::logon_challenge_reply` | Complete server reply encode/decode; shared raw result/failure values; bounded counted fields and independent security extensions |
| SPEC-003 logon proofs/results/survey | `login::messages::{logon_proof,survey}` | Client proof with telemetry/security tails; result-specific server reply and prefix decoder; bounded binary survey report |
| SPEC-004 reconnect replies/proofs | `login::messages::reconnect` | Server challenge and proof replies; client proof with shared 30-byte telemetry records, checked u8 count and redacted proof diagnostics |
| SPEC-005 login realm lists | `login::messages::realm_list` | Both opcode-0x10 directions; raw metadata, bounded NUL strings, selected advertised builds, exact u16 body framing and lossless float bits |
| SPEC-006 login transfer messages | `login::messages::transfer` | Five directional codecs; binary filename/data, native 254-byte filename boundary, checked u16 chunk count and raw u64 metadata/offsets |
| SPEC-007 login framing and dispatch | `login::framing` | Pure client/server prefix and exact decoders for all16 directional pairs; message-specific checked boundaries, static owned enums, direct codec encoding and typed child errors |
| SPEC-008 SRP and login-integrity boundary | `crypto::login` | Public wow_srp role adapters; fixed parameter/credential/public-key validation; redacted live-state diagnostics; caller-owned integrity and 2FA evidence |
| SPEC-009 shared wire primitives | `types::{guid,calendar,vector,packed,u48,string}` | Lossless GUID/float/calendar/vector/U48/packed-word representations; distinct NUL and u32-sized-NUL strings; typed bounds/errors; public exact-byte tests |
| SPEC-010 world opcode catalog | `world::opcode` | 1,310 records with one canonical name each, raw client-u32/server-u16 wrappers, evidence metadata, and only `Implemented`/`Unimplemented` codec states; NULL/NUM sentinels and TC9 source labels are absent from runtime metadata and resolve as unknown |
| SPEC-011 world framing | `world::framing` | Pure client/server prefix and exact decoders; canonical plaintext preparation; checked u16/23-bit bounds; raw opcodes; native client accepts marked extended headers for nonminimal sizes |
| SPEC-012 Wrath header cryptography | `crypto::header`, `world::framing::encrypted` | Public wow_srp proof transitions; redacted role-specific halves; prepare-before-encrypt sealing; fixed-storage incremental decrypt progress; header-only crypto and terminal malformed-header errors |
| SPEC-013 compression/envelopes | `compression`, `world::envelope` | Implemented bounded pure-Rust zlib and typed outer boundaries for compressed update/movement bodies; object-update child body is implemented by SPEC-026, movement children remain owned by their message specs |
| SPEC-014 world authentication/addons | `world::messages::authentication` | Typed challenge, validated auth session with typed compressed addons, result-specific auth response, and contextual addon/banned records; catalog status implemented |
| SPEC-015 character enumeration and services | `world::messages::character` | 22 admitted per-message codecs, 28 independent synthetic fixtures, passing focused public tests and local quality gates; archived |
| SPEC-016 world login/logout and liveness | `world::messages::liveness` | 14 reviewed fixed/empty body codecs; BOOTME reviewed catalog-only/nonblocking, with no guessed codec; archived |
| SPEC-017 query/template bodies | `world::messages::query` |25 admitted opcode rows /26 bodies, full item/gameobject/creature templates,19-slot inspect updates,63 public tests;8 reviewed catalog-only nonblocking rows have no codec |
| SPEC-018 shared movement information | `world::movement::info` | Both-direction shared record, all conditional layouts, lossless masks/float words and integer fall time, canonical packed GUID; no packet opcode ownership |
| SPEC-019 player movement bodies | `world::messages::player_movement` |24 typed packed-GUID + MovementInfo bodies /47 admitted directions, native034A S→C,28 public tests and doctest; catalog and independent snapshot updated |
| SPEC-020 movement controls/ACKs | `world::messages::movement_control` |80 admitted opcode rows /81 directions,18 reviewed catalog-only/nonblocking rows,33 public tests plus doctest; computed00E0 correction included; archived |
| SPEC-021 monster/spline movement | `world::messages::monster_movement`, `world::movement::spline` |29 admitted rows/directions; corrected zero-count paths, packed-root and spline-done GUID;14 public tests plus doctest; archived |
| SPEC-022 transfers/teleports/bind | `world::messages::transfer` |16 admitted slots /17 directions;3 reviewed catalog-only/nonblocking slots;17 public tests plus doctest; archived |
| SPEC-024 vehicle messages | `world::messages::vehicle` |10 admitted bodies /10 directions;3 reviewed catalog-only/nonblocking rows;17 independent bodies, ten public tests; archived |
| SPEC-025 update-field catalog and masks | `world::update::fields` | Sparse raw masks and all 324 named getter/setter groups across eight families; native mask count <=42 and raw indices 0..=1343; partial multiword detection; reversible packed/record views; 17 independent synthetic literals and 12 public tests. Native trace proves mask/count scan bounds and update dispatch, not a per-field semantic table; accessors make no gameplay claims. Archived. [Evidence](../tests/fixtures/spec_025/source-review.md) |
| SPEC-026 object updates and destruction | `world::messages::object_update` | Both S→C bodies (`0x00A9`, `0x00AA`), all six A9 selectors, create/movement conditional layouts, raw sparse values and nonzero destroy-byte semantics; 16 independent valid literals, one maximum nested spline-count truncation fixture, 20 public tests. Native selector-1 and eight-word POSITION evidence overrides source candidates. [Dossier](../tests/fixtures/spec_026/README.md) |
| SPEC-027 gameobject interactions | `world::messages::gameobject` | Ten admitted bodies/directions; `0x0014` bounded reviewed catalog-only/nonblocking. 35 valid independent literals, including full-GUID zero/u64::MAX boundaries for all such bodies, plus one malformed AzerothCore multiline-writer witness; 21 public tests. [ORACLE-027](../specs/KNOWN-ORACLE-BUGS.md#oracle-027-area-trigger-cstring-suffix-counted-line-view-passed-as-c-string) records the sender mismatch; native unread-suffix behavior remains unknown. Local gates pass. Independent review pending; no hosted CI or fuzz assurance. [Dossier](../tests/fixtures/spec_027/README.md) |
| SPEC-028 combat control and duels | `world::messages::combat_control` | 24 admitted bodies/directions, 33 valid independent literals and one malformed winner-name input; 13 public tests, including separately constructed literal writes and individual attacker-state selector bits. Native-only `0x0298`; native corrections for `0x0149`, `0x014A`, and `0x01FC`. Local gates pass; independent review pending; no hosted CI or fuzz assurance. [ORACLE-028](../specs/KNOWN-ORACLE-BUGS.md#oracle-028-attacker-state-native-conditional-shape); [dossier](../tests/fixtures/spec_028/README.md) |
| SPEC-029 death and resurrection | `world::messages::death` | 12 admitted directions; only `0x01E5` remains reviewed catalog-only/nonblocking. 21 canonical body literals plus one selected-zero packed-GUID witness; twelve public tests. `0x0252` has a valid empty body under the active-handler rule. Native/source corrections for raw resurrection suffixes, millisecond delay, and raw map/f32 words. No fuzz assurance; native unread-suffix behavior remains unclaimed. [Archived spec](../specs/implemented/SPEC-029-death-and-resurrection.md); [native/source review](../tests/fixtures/spec_029/native-review.md); [fixtures](../tests/fixtures/spec_029/README.md) |
| SPEC-030 spell casting/channeling/targets | `world::messages::spell_cast` | 20 admitted body codecs /22 owned opcode slots; two reviewed catalog-only/nonblocking dispositions; 31 fixture files with 60 synthetic bodies; 21 public tests, including selector-2 cast/pet-cast regressions. Native fixed 128-byte target STRING, native-only resume/notification layouts, and source corrections documented. `make check` passed locally (nightly format, all-target/all-feature Clippy, all-feature tests/doctests including architecture). Fuzz/capture/native EOF/hosted CI assurance unavailable. [Archived spec](../specs/implemented/SPEC-030-spell-casting-and-targets.md); [fixture/evidence dossier](../tests/fixtures/spec_030/README.md) |
| SPEC-031 spell state | `world::messages::spell_state` | 39 admitted body codecs /49 owned slots; ten reviewed catalog-only/nonblocking rows; 43 valid body literals, one named `0x020D` trailing-byte fixture, and 16 public tests, including arbitrary input for every decoder and declared-count feasibility. `make check` passed locally. Native-only spell-break/health layouts, signed mirror-scale comparison, ORACLE-031-AURA-UPDATE, the full `0x0010` 160-callsite/150-function audit, and `0x020D` source-intended empty-body/native-suffix limitation are documented. Independent review remains pending; no fuzz target or hosted CI assurance. [archived spec](../specs/implemented/SPEC-031-aura-cooldown-and-spell-state.md); [contracts/fixtures](../tests/fixtures/spec_031/contracts.md) |
| SPEC-032 combat logs | `world::messages::combat_log` | 21 codecs across 24 owned rows, including provisional SPEC-070 `0x0250`; three reviewed catalog-only/nonblocking dispositions; native-only receive codecs for `0x0261`, `0x027C`, and `0x0514`, without server-writer claims. 57 public tests, independent synthetic body fixtures, exact-byte/truncation/count tests, and arbitrary-input properties for every decoder. `make check` passes locally. No fuzz assurance or hosted CI claim. [ORACLE-032 spell routes](../specs/KNOWN-ORACLE-BUGS.md#oracle-032-spell-execute-effect-dispatch-three-effect-payload-mismatches); [ORACLE-032 non-melee](../specs/KNOWN-ORACLE-BUGS.md#oracle-032-nonmelee-log-extension-omitted-debug-float-tail); [archived spec](../specs/implemented/SPEC-032-combat-spell-and-threat-logs.md); [review dossier](../docs/evidence/spec-032-review.md); [fixtures](../tests/fixtures/spec_032/README.md) |
| SPEC-033 spellbooks, talents, glyphs and skills | `world::messages::spellbook` | 15 admitted opcode slots / 16 directions; six bounded catalog-only dispositions; 50 independent synthetic bodies in 32 files, including one fixture per inspect-gear mask bit, and 23 focused public tests. Native/source review is complete, including `0x012C` superseded-then-replacement order, skill-buy/raw-value corrections (ORACLE-033), and resolved `0x03F4` inspect-talent layout. `0x012A` remains SPEC-070 provisional. Local `make check` passes; no fuzz, capture, or hosted-CI assurance. [archived spec](../specs/implemented/SPEC-033-spellbooks-talents-and-skills.md); [fixtures](../tests/fixtures/spec_033/README.md) |
| SPEC-034 inventory and equipment | `world::messages::inventory` plus shared item-query codec in `world::messages::query` | 37 body codecs; 59 independent valid body fixtures plus one `0x00AB` trailing-byte regression; 31 focused public tests. Four rows (`0x0013`, `0x0057`, `0x00B2`, `0x0106`) have reviewed catalog-only/nonblocking dispositions. All admitted layouts, including ten bodies first delivered provisionally under SPEC-070 and `0x00AF`, have canonical native/source review. `0x00AF` is GUID-only; native selector-read anomaly and EOF limits recorded. `make check` and required local fmt/Clippy/test gates pass. Independent review remains pending; fuzz, hosted-CI, captures and client-execution assurance unavailable. [archived spec](../specs/implemented/SPEC-034-inventory-and-equipment.md); [fixtures](../tests/fixtures/spec_034/README.md); [native review](evidence/spec-034-native-review.md); [catalog review](evidence/spec-034-catalog-review.md) |
| SPEC-035 vendors, banks, trainers and auction | `world::messages::vendor` | 21 admitted directions/codecs across 21 opcode slots; `0x01B3` uses matching operational AzerothCore and wow_messages contracts, with no native receiver/consumption claim. Twenty-eight independent valid synthetic body literals plus one malformed count fixture, 14 public tests, counted trainer/auction cases, raw-value and boundary checks, and four reviewed ORACLE-035 corrections. `SMSG_LIST_INVENTORY` rejects counts above native maximum 150 before records; its 4,809-byte maximum fixture and count-151 regression are explicit. Its `try_new` constructor models zero/nonzero layouts with `VendorInventoryContents::{Empty, Items}` rather than independent vector/optional fields. `make check` passes locally (nightly format, all-target/all-feature Clippy, all-feature tests/doctests including architecture); no fuzz, captures, or hosted-CI assurance. [archived spec](../specs/implemented/SPEC-035-vendors-banks-and-trainers.md); [row review](../tests/fixtures/spec_035/source-review.md); [fixtures](../tests/fixtures/spec_035/README.md) |
| SPEC-036 loot and rolls | `world::messages::loot` | 22 admitted opcode slots / 23 directional codecs; one reviewed catalog-only disposition (`0x0469`); 25 independent exact-byte fixtures and 16 public tests. Native/source review closed all rows; corrections cover error-only loot response and 37-byte start-roll `item_count`. Arbitrary-input/property tests; no fuzz or capture assurance. [fixtures](../tests/fixtures/spec_036/README.md) · [native review](../tests/fixtures/spec_036/native-review.md) · [archived spec](../specs/implemented/SPEC-036-loot-and-rolls.md) |
| SPEC-037 trade | `world::messages::trade` | 12 admitted directions/codecs, 44 independent body fixtures and ten public tests. Native status table, accept counter, variable 73-byte update records and all request layouts reviewed against wowdecomp, AzerothCore and wow_messages. Client opcode constants are `u32`, server constants `u16`, and body-length APIs return `Result<usize, TradeError>`. Arbitrary-input and structured `TradeUpdate` properties run; no fuzz, capture, server-emission or native EOF assurance. [fixtures/native review](../tests/fixtures/spec_037/README.md) · [archived spec](../specs/implemented/SPEC-037-trade.md) |
| SPEC-038 auctions | `world::messages::auction` | 14 admitted opcode rows / 15 directional codecs, 28 opcode-scoped fixture files containing 24 distinct synthetic body literals, and 11 public tests. Native/source review complete; ORACLE-038 records bidder-notification width, command-result tails and 255-byte pending-sales string bound. Count/string/record bounds, raw values and `F32Bits` preservation covered. Fuzz, capture, native EOF and hosted-CI assurance unavailable. [fixtures/native review](../tests/fixtures/spec_038/README.md) · [archived spec](../specs/implemented/SPEC-038-auctions.md) |
| SPEC-039 mail | `world::messages::mail` | 13 opcode slots / 14 directional codecs, 28 independent synthetic bodies and 22 public tests. Native/source review complete; send-mail slot/GUID order and u64/u8 suffix, result-tail selectors, mail-list sender branches, ignored record size, 118-byte attachments and f32 query/notification layouts corrected. Full u8 count maxima, u32 count feasibility and arbitrary-input tests covered. `make check` passes locally; no fuzz, capture, native EOF, native execution, hosted-CI or independent-review claim. [fixture/native dossier](../tests/fixtures/spec_039/README.md) · [archived spec](../specs/implemented/SPEC-039-mail.md) |
| SPEC-040 quests | `world::messages::quest` | 34 directional codecs across 33 codec-bearing slots; eight reviewed catalog-only/nonblocking slots; 67 independent fixture files and 53 public tests. All 41 owned slots have final dispositions. Includes native/source-reviewed `0x019B`, `0x019C`, `0x019D`, direction-specific `0x0276`, native confirm-title buffer boundary, and valid empty `SMSG_QUESTLOG_FULL`. Current all-feature tests and shared `make check` pass, including this scope. Current non-test gates are recorded at page top. Fuzz, captures, native EOF, hosted CI, and compatibility remain unestablished; ready for independent review. [fixtures](../tests/fixtures/spec_040/README.md), [evidence](evidence/spec-040-review.md) |
| SPEC-041 gossip and NPC dialog | `world::messages::gossip` | Seven admitted body codecs / seven directions; one reviewed catalog-only row (`0x0181`); twelve independent synthetic body fixtures and public exact-byte/property tests. Native/source dossier closes all eight rows; option count follows native-clamped 32-record cursor; quest count caps at fixed native storage of 32; option/NPC-text/quest-title/POI CStrings enforce content maxima 2047/2999/511/63 on decode, encode, and length. NPC-text language and quest level remain u32; gossip coded/repeatable octets remain raw. `0x01B6` has a valid empty body because active native/wowdecomp handlers display its fixed error without body reads; native EOF remains untraced. Current all-feature tests and shared `make check` pass, including this scope. Fuzz infrastructure/smoke run, hosted CI, captures, client execution, native EOF, and full compatibility remain unestablished. [archived spec](../specs/implemented/SPEC-041-gossip-and-npc-dialog.md); [evidence](evidence/spec-041-gossip-review.md); [fixtures](../tests/fixtures/spec_041/README.md) |
| [SPEC-050](../specs/implemented/SPEC-050-progression-and-reputation.md) progression, reputation and titles | `world::messages::progression` | Complete: twelve admitted directional codecs across twelve slots, two bounded reviewed catalog-only rows, 35 independent synthetic bodies, and eleven focused public tests. Raw XP/reputation/toggle octets retained; `0x04ED` native one-u8 layout overrides empty wowm; `0x0313` relies on native-only receiver evidence. Four-source findings and limits in [dossier](evidence/spec-050-review.md); [fixtures](../tests/fixtures/spec_050/README.md). `make check` and required local format/Clippy/all-feature test/doctest gates pass. No capture, native EOF, fuzz, or hosted-CI assurance. |
| [SPEC-056](../specs/implemented/SPEC-056-account-cache-and-client-settings.md) account cache and client settings | `world::messages::client_settings` | Complete: 19 directional codecs across 19 slots, 54 independent body fixtures, 15 focused public tests, and a per-row native/wowdecomp/wow_messages/AzerothCore dossier. All 13 client opcode constants are `u32`; six server constants are `u16`, checked in public tests against frame widths. Tutorial flags use native variable-length bitmap remainder semantics (standard source output is 32 bytes); raw low-eight-bit cache-mask semantics, packed action words, raw zone IDs, bounded zlib streams, and zero-size opaque tails preserved. `cargo test --test spec_056`, `cargo test --test architecture`, and `make check` pass locally. Captures, fuzz, native EOF, and hosted-CI assurance remain unclaimed. [owner](../specs/implemented/SPEC-056-account-cache-and-client-settings.md); [dossier](evidence/spec-056-review.md); [fixtures](../tests/fixtures/spec_056/README.md) |
| [SPEC-057](../specs/implemented/SPEC-057-world-state-and-client-presentation.md) world state and client presentation | `world::messages::presentation` | Complete: 21 codec-bearing slots / 22 directions and eight reviewed catalog-only rows. 39 independent accepted body literals across 41 fixture IDs, 13 focused codec tests, per-row native instruction/four-source dossier and required local quality gates. All 15 codec-bearing opcode catalog slots synchronized; `0x0329` resolves both directions; all 22 directions have resolver tests. Counted world-state body has checked maximum 65535 records; raw enum-like values and noncanonical Bool32/weather bits are preserved. Four cinematic and two audio codecs first delivered under SPEC-071 are now canonically owned here. No captures, native EOF, fuzz, or hosted-CI assurance. [dossier](evidence/spec-057-review.md); [fixtures](../tests/fixtures/spec_057/README.md) |
| SPEC-058 implemented and archived | `world::messages::warden` | Two opaque directional body codecs, six independent synthetic fixtures, four public exact-byte/property tests, and per-direction native/four-source findings. Required local gates passed. No capture, inner Warden/crypto compatibility, fuzz, native EOF, or hosted-CI assurance. [archived spec](../specs/implemented/SPEC-058-warden-wire-contract.md); [fixtures/evidence](../tests/fixtures/spec_058/README.md) |
| SPEC-059 implementation and local checks complete; independent review pending | `world::messages::gamemaster`, `social::complaints`, and `calendar::complain` | All 21 admitted directions have codecs; five implementation-stage catalog-only rows remain codec-free pending required bounded review. Forty-one independent bodies and 33 focused public tests cover bytes, prefixes, errors, arbitrary and structured input, direction resolution and ticket-create regressions. Nightly formatting, all-target/all-feature Clippy, all-feature tests/doctests, and `make check` pass locally. No fuzz or hosted-CI assurance. [fixture/evidence](../tests/fixtures/spec_059/README.md) |
| SPEC-069 login account credentials (approved out-of-order slice) | `crypto::login` | Canonical usernames; randomized verifier provisioning; borrowed verifier/salt and fixed challenge parameter observations |

SPEC-025's focused 12-test suite, `cargo test --test architecture` (14 tests),
nightly format check, all-target/all-feature Clippy, all-feature tests/doctests,
`make check` passes locally. SPEC-032 also passes the
full `make check` gate after its 57-test suite and catalog snapshot update. Seventeen synthetic
literals are independent fixtures, not captures. Native evidence establishes
mask/count scan bounds and dispatch, not per-field semantics. No hosted CI or
fuzz assurance is claimed.

SPEC-013 compression/envelope implementation is complete at envelope layer.
Its object-update child body is implemented by SPEC-026; movement child payloads
remain owned by their later message specs.
SPEC-014 implements all four owned authentication/addon payload codecs and
public exact-byte/error/property tests in `tests/spec_014.rs`. Its authentication
compression routes through `world::envelope`; local `make check` passed before
SPEC-015 changes. SPEC-015 now has per-message semantic modules for all 22
admitted bodies, 28 independent synthetic fixtures, and passing focused public
tests (`cargo test --test spec_015`). ORACLE-015 preserves creation's raw outfit
byte instead of imposing the oracle's zero constant. Added structured nested
properties, exhaustive result/outfit selectors, malformed names/equipment, and
opcode/direction/frame checks. The three catalog-only/nonblocking rows
remain codec-free; `0x01E7` has an exact empty-body codec with native
trailing-byte behavior unknown. Format, all-target/all-feature Clippy, all-feature
tests/doctests, architecture tests, and `make check` all
pass locally. Hosted CI has not run; decoder fuzz infrastructure remains
unavailable.
SPEC-011 framing and
SPEC-012 header crypto are complete and archived; build-12340 client disassembly
confirms nonminimal extended server-header acceptance. The world opcode catalog
is implemented; other payload codecs remain unimplemented. SPEC-001 through SPEC-006 payload codecs have independent
exact-byte, truncation, boundary,
malformed-input and arbitrary-input property tests; SPEC-007 dispatches every
literal fixture from SPEC-001–006 and tests every split, malformed framing, and
arbitrary input. SPEC-069 adds ten public credential-API tests without changing
packet codecs. This does not imply coverage for other messages.

## Implementer checklist

1. Read `AGENTS.md`, [architecture.md](architecture.md), the active spec,
   [shared contract](../specs/CONTRACT.md), and
   [known-oracle defects](../specs/KNOWN-ORACLE-BUGS.md).
2. Follow [source comparison](oracles.md#mandatory-source-hierarchy-and-comparison)
   and [row admission](../specs/CONTRACT.md#row-admission-and-nonblocking-catalog-only-dispositions).
   Record row-specific evidence and fixtures in the owning spec; continue work
   on independently evidenced codecs when a row is catalog-only.
3. Place code in its canonical family. Feature-private helper files are allowed;
   alternative generic cursors, endian utilities, framing, crypto, and compression
   implementations are not.
4. Reuse fixed-target constants from `types`. Document evidenced lengths, count
   widths, and conditional/nested boundaries. Check count and length feasibility
   against available bytes before allocation or iteration. Enforce decompression
   output limits during expansion where relevant.
5. Introduce private `codec::reader`/`codec::writer` helpers with their first
   approved codec use, then extend them as needed. Add no unused primitive methods,
   public parser framework, or stub functions. Introduce shared errors only for
   implemented failures; feature errors retain typed shared/dependency sources.
6. Define owned validated packet types and direction-explicit entry points.
   Encode body/packet/frame length coverage explicitly. Protect coupled
   flag/content/count invariants; leave application interpretation outside.
7. Add independent public-codec fixtures, truncation/unknown/boundary and arbitrary
   input tests. Test preparation/cipher progression where relevant. Introduce
   fuzz targets and reproducible smoke commands through approved decoder scope;
   record any absent fuzz infrastructure explicitly.
8. Run focused tests, then the full completion command. Review macro expansions,
   visibility/re-exports, wire bounds, evidence, and failure effects manually.
   Do not change guards or architectural defaults merely to make a feature pass.

## Structural enforcement scope

`cargo test --test architecture` inspects real Cargo metadata, parsed manifests,
and parsed Rust source ASTs. It checks:

- One standalone library, approved registry dependencies, crypto features, no
  build scripts, and enabled/default-visible test/documentation targets.
- The fixed six root families, declared file graph, no orphan Rust sources,
  inline modules, `#[path]`, source symlinks, or opaque local/include source macros.
- Import → module declaration → definition order and directory-module layout.
- Production test predicates on items, fields, variants, expressions, and
  expression-list macro inputs; external test-module/root lint exceptions only.
- Runtime/reference/model imports, straightforward aliases and relative paths,
  low-level dependency direction, crypto isolation, and private byte-engine
  implementation modules/re-exports. Pure IP address value types remain allowed.
- Cargo rustc/Clippy lint levels/priorities, assertion macro policy, root lint
  guards, justified narrow expectations, and nightly formatter settings.

The approved dependency set is intentionally closed. A concrete owning spec and
review must update the set when a real dependency, target, or feature is added.
That is not permission to weaken ownership or forbidden-construct checks.

Compiler visibility and Clippy remain part of enforcement. Restricted visibility
paths are not import paths and are left to rustc's effective-visibility checks.
AST guards are not a full name resolver or macro-expansion/type-system proof. They conservatively
inspect ordinary imports/aliases; review shadowing, transitive public re-exports,
non-expression macro token grammars, and proc-macro output manually. Local macros
need explicit reviewed guard approval; no packet DSL or code generator is approved.
Two-source review, native completeness, invariant protection, and wire bounds
remain manual gates. Architecture tests do not prove those properties.

## Dependencies and review

Production dependencies are `wow_srp` 0.7, with default features disabled and
`srp-default-math` plus `wrath-header`; `thiserror` 2 for typed protocol errors;
and `flate2` 1 with default features disabled and the pure-Rust `rust_backend`
for SPEC-013 bounded zlib streams. Transitive pure-Rust crates are `miniz_oxide`,
`crc32fast`, `adler2`, and `simd-adler32`; no native zlib FFI is enabled.
`crypto::login` delegates SRP and reconnect work to public wow_srp APIs; no
upstream crypto/RNG hardening is claimed.
Trust its implementation; test our protocol adaptation, not upstream algorithms/
RNG. [Known panic cases](evidence/srp-0.7-api.md) are documented and accepted,
without recovery/rollback guarantees. No patch/private API/panic catcher needed.

- Production `thiserror` 2.x derives typed protocol errors and preserves safe
  standard-library sources.
- Development-only `cargo_metadata` 0.23 reads Cargo's package/target/dependency
  model offline; `syn` 3.0.9 with `full`, `parsing`, and `visit` parses Rust ASTs;
  `toml` 1.1.8 with `parse`/`serde` parses lint and formatter configuration.
- Development-only `proptest` 1.12 uses defaults-off/std-only for arbitrary-byte
  and structured codec properties. Its default fork/timeout/bit-set features
  remain disabled; it is not protocol crypto or fuzz infrastructure.

No dependency is a wire-format parser. Further dependencies require a concrete
owning spec and review.

## Running checks

From the repository root:

```sh
make check          # Default target; full gate
make quality        # Format, Clippy, tests/doctests
make architecture   # Focused structural tests
make fmt
make clippy
make test
cargo test --test target
cargo test --test spec_001
cargo test --test spec_002
cargo test --test spec_005
cargo test --test spec_006
cargo test --test spec_007
cargo test --test spec_008
cargo test --test spec_009
cargo test --test spec_010
cargo test --test spec_011
cargo test --test spec_012
cargo test --test spec_013
cargo test --test spec_024
cargo test --test spec_069
```

From elsewhere use `make -C /path/to/wrath-protocol check`. GNU Make, a POSIX
shell, the installed Rust toolchain with Clippy, and nightly rustfmt are required.
Targets contain the single gate definition. `check`/`quality` prerequisites are
serial and fail-fast even with `make -j`.

Architecture tests run under normal `cargo test`, including CI's quality job.
There are currently no crate features; adding one requires a documented
supported feature matrix and corresponding commands in the gate.

CI uses read-only permissions and a revision-pinned checkout action. It installs
stable for building and nightly for formatting, then runs `make check`. Maintainers
must require the quality job in branch protection. A checked-in workflow does not
prove a hosted run passed or that branch protection is set.

## Verification results and gaps

Local tests include 14 architecture checks, one fixed-target test, 19 SPEC-001,
14 SPEC-002, 14 SPEC-003, 11 SPEC-004, 14 SPEC-005, 8 SPEC-006, 16 SPEC-007,
12 SPEC-008 adapter unit tests, 2 SPEC-008 public integration tests, 16
SPEC-009 public primitive tests, 11 SPEC-010 public catalog tests, 12 SPEC-011
public framing tests, 11 SPEC-012 public header-crypto/framing tests, 10 SPEC-013
public zlib/envelope tests, 17 SPEC-014 public auth/addon tests, 10 SPEC-069
public credential API tests, and 15 SPEC-015 public character-screen fixture/property
tests, plus 13 SPEC-016 liveness/native-disposition tests, 10 SPEC-023 public
fixture/property tests, ten SPEC-024 vehicle public tests, 21 SPEC-030 spell-casting tests, 57 SPEC-032 combat-log tests, and 23 SPEC-033 spellbook tests, plus 51 SPEC-040 quest tests. SPEC-001–041 and
SPEC-069 are archived. SPEC-019 adds28 public movement-body tests and one
doctest, with local `make check` passing. SPEC-020 adds33 public tests and one
doctest, with all98 owned rows resolved and local gates passing.
SPEC-021 adds14 public tests and one doctest, all29 rows admitted and local
`make check` passing. SPEC-022 adds17 public tests plus doctest and resolves
all19 owned rows (16 codec slots /17 directions;3 reviewed exclusions), with
local `make check` passing; SPEC-023 adds10 public tests,16 admitted bodies /
16 directions, and five reviewed catalog-only exclusions, with local `make check` passing. SPEC-024 adds ten public tests,10 admitted bodies /10 directions, and three reviewed catalog-only rows, with local `make check` passing. SPEC-026 adds 20 public object-update/destruction tests, 16 independent valid synthetic byte bodies and one malformed `u32::MAX` nested-spline-count truncation fixture; its local `make check` passes, with fuzz infrastructure and hosted CI unavailable. SPEC-018 adds eight public movement tests and one doctest;
local `make check` passes. No hosted CI or fuzz assurance claimed. SPEC-017 adds63 public query/inspect/catalog tests; its
full source/native and fixture record is in archived spec. SPEC-013 local gate results are
recorded below; SPEC-014 and SPEC-015 `make check` pass locally. SPEC-069 tests
cover canonicalization, credential validation, storage byte transfer, challenge
parameters, repeated role exchanges, failure mapping, redacted diagnostics, and
arbitrary/structured canonical-name properties. SPEC-015 also passed nightly
formatting, all-target/all-feature Clippy, all-feature tests/doctests (including
14 architecture checks). The previous external
SPEC-014 run failed at the architecture check; the corrected envelope-layer
integration has since passed the local full gate. Hosted CI has not run.
Arbitrary-input properties are not fuzz assurance; fuzz infrastructure is absent.
