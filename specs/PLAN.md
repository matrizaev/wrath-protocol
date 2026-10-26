# Complete protocol feature plan

Target: unmodified WoW 3.3.5a, build 12340; login protocol 8; both roles and every
admitted message direction. SPEC-001 through SPEC-058 are implemented and archived. SPEC-059 has all 21
admitted directional codecs implemented and required local checks passed; final
independent review remains.
SPEC-050 resolves all 14 owned slots: twelve admitted directional codecs and two
bounded reviewed catalog-only/nonblocking dispositions; see its per-row four-source
dossier and fixture index. Native EOF, capture, fuzz, and hosted-CI assurance are not claimed.
SPEC-051 resolves all 47 slots: 34 codec-bearing slots / 37 directional codecs,
13 reviewed catalog-only/nonblocking dispositions, 47 independent accepted
literals, five malformed count fixtures, one malformed arena-name decoder
fixture, three named count regressions, and 22 public tests including all 37
opcode value/directional-width checks. `0x046F`
remains catalog-only because native
instructions establish only an 8-byte read prefix, not complete body length;
see its native/four-source dossier and fixture index. Required local gates pass;
capture, native EOF, fuzz and hosted-CI assurance are not claimed.
SPEC-052 implements 31 codec-bearing slots / 32 directions and closes nine rows as reviewed catalog-only/nonblocking; 57 synthetic literals, 13 public tests, per-row four-source/native review, receiver-compatible bounded CString handling, and required local gates complete. No capture/fuzz/native EOF/hosted-CI assurance is claimed. SPEC-053 resolves 28 slots: 27 native-evidenced codec directions and one reviewed catalog-only/nonblocking row; 47 valid independent literals, nine malformed count/string-feasibility regressions, 16 public tests including successful arbitrary-decode re-encoding/length/re-decode properties, row-by-row native/source dossier, and required local gates pass. No capture/fuzz/native EOF/hosted-CI assurance is claimed. SPEC-054 resolves nine slots: eight native-evidenced codecs and one reviewed catalog-only/nonblocking row; 13 valid and seven malformed independent fixtures, eleven focused public tests, per-row native/four-source review, required local gates complete. No capture/fuzz/native EOF/hosted-CI assurance is claimed. SPEC-056 closes 19 slots with 19 directional codecs, 54 independent fixtures, 15 public tests, and a complete native/wowdecomp/wow_messages/AzerothCore dossier. SPEC-057 resolves all 29 owned rows: 21 codec-bearing slots across 22 directions and eight reviewed catalog-only/nonblocking rows, 39 independent accepted body literals across 41 fixture IDs, 13 focused codec tests, per-row native/source review and required local quality gates. Review follow-up synchronizes its 15 codec-bearing catalog slots, resolves both `0x0329` directions, and adds public resolver coverage for all 22 directions; the legacy native catalog census remains separate. No captures, fuzz, native EOF, or hosted-CI assurance are claimed; SPEC-058 is archived and SPEC-059 remains current pending closure.
SPEC-045 admits 40 directional codecs across 40 codec-bearing rows and five
reviewed catalog-only/nonblocking dispositions; native/source review and required
local gates pass. It has 59 independent synthetic fixtures and 21 focused tests;
no fuzz, capture, or hosted-client assurance is claimed. SPEC-046 adds 31
directional guild codecs across 28 slots, one reviewed catalog-only `0x0081`,
24 valid synthetic fixtures plus one malformed `u32::MAX` roster-count fixture, and twelve public tests including separately constructed writes for all 31 directions, decoder-tested string boundaries, and flat wire-record fields; required local gates pass.
SPEC-069 is implemented under its explicit approved out-of-order exception.
SPEC-070's out-of-order Rustshire slice added 75 codecs and reused 57, with canonical payload ownership retained. These rows require audit under the native-trace rule. SPEC-071 is an implemented approved out-of-order slice retaining 69 of 73 messages named in queued-Rustshire audits (64 codec-work rows, two reviewed catalog-only dispositions, and three SPEC-034 reuses). Canonical SPEC-040 is now implemented and archived: all 41 slots resolve to 34 directional codecs across 33 codec-bearing slots and eight reviewed catalog-only/nonblocking slots. See [SPEC-040 evidence](../docs/evidence/spec-040-review.md). Native/source exceptions and compatibility limits remain explicit. The SPEC-071 bounded source-consensus exception applies only to `0x018B`, `0x018D`, `0x018F`, and `0x0192`. SPEC-042's S→C `0x03C6` body is valid empty under the active-handler rule; native EOF behavior remains untraced. See [SPEC-040 evidence](../docs/evidence/spec-040-review.md) and [SPEC-042 evidence](../docs/evidence/spec-042-review.md). SPEC-071 ran before SPEC-037.
SPEC-016 covers 14 admitted bodies and a reviewed BOOTME catalog-only /
nonblocking disposition. SPEC-017 covers25 admitted opcode rows /26 bodies and
eight reviewed catalog-only / nonblocking rows. SPEC-018 adds shared movement
information without opcode ownership. SPEC-019 adds24 player-movement bodies
across47 reviewed directions, including native S→C034A. SPEC-020 implements80
admitted opcode rows /81 directions and closes18 reviewed catalog-only rows.
SPEC-021 implements all29 monster/spline opcode rows, including corrected native
packed-GUID prefixes and count-zero paths. SPEC-022 implements16 transfer/teleport/bind slots /17 directional bodies and
closes3 reviewed catalog-only rows. SPEC-023 implements16 taxi/mount bodies
across16 directions and closes five reviewed catalog-only rows; no evidence
blocker remains. SPEC-024 implements ten vehicle bodies across ten directions
and closes three reviewed catalog-only rows; no evidence blocker remains.
SPEC-025 completes sparse raw values and all 324 named field groups; native
per-field semantics are explicitly not claimed. SPEC-026 implements both
object-update/destruction bodies with native/source corrections. SPEC-027
implements ten admitted gameobject bodies and closes one row as reviewed
catalog-only/nonblocking; its dossier records 35 valid independent literals,
including zero-valued animation, trigger, and sound IDs plus full-GUID zero/u64::MAX
boundaries, the AzerothCore `0x02B8`
multiline C-string sender defect, and native unread-suffix
uncertainty ([dossier](../tests/fixtures/spec_027/README.md)). SPEC-028 implements
all 24 owned combat/duel rows, including native-only `0x0298`; its independent
fixtures and source/native corrections are in
[the dossier](../tests/fixtures/spec_028/README.md). SPEC-029 implements 12
admitted death/resurrection directions and closes only `0x01E5` as reviewed
catalog-only/nonblocking; `0x0252` is valid empty under the active-handler rule.
See its [fixture/native dossier](../tests/fixtures/spec_029/README.md).
SPEC-030 is implemented and archived with 20 admitted body codecs and two
reviewed catalog-only/nonblocking dispositions. SPEC-031 implements 39 body
codecs across 39 admitted directions and closes ten rows as reviewed
catalog-only/nonblocking; per-row contracts, source/native evidence and 43
independent literals are in [its dossier](../tests/fixtures/spec_031/contracts.md).
SPEC-033 implements 15 admitted spellbook/talent opcode slots across 16
directions and closes six bounded catalog-only rows; 50 independent synthetic
bodies in 32 files and 23 public tests are indexed in
[its dossier](../tests/fixtures/spec_033/README.md). `0x012A` remains an existing SPEC-070 codec requiring review under the
current native-trace rule. SPEC-070's bounded delivery is historical and did
not itself close canonical owners.
SPEC-034 has since completed canonical native/source review and is archived.
SPEC-035 is implemented and archived after review of all 21 owned opcode slots:
all 21 directions have codecs, including source-admitted `0x01B3`; native client
receiver behavior for B3 remains unestablished. SPEC-036 is implemented and
archived with 22 admitted opcode slots / 23 directional codecs and one reviewed
catalog-only disposition. SPEC-071 is implemented and archived; SPEC-037 is implemented and archived with all 12 trade directions/codecs and 44 independent fixtures. SPEC-038 is implemented and archived with 14 opcode rows / 15 directional codecs, 28 opcode-scoped fixture files containing 24 distinct exact-byte bodies, and 11 public tests. SPEC-039 implements 13 mail opcode slots / 14 directional codecs, 28 independent body fixtures and 22 public tests; native/source review records send-order, result-tail, mail-list-width and ignored-size corrections. SPEC-040 is implemented and archived. SPEC-041 is implemented and archived with seven admitted gossip/NPC-dialog
codecs and one reviewed catalog-only/nonblocking row. `0x01B6` has a valid empty
body under the active-handler rule; native EOF remains untraced. Native/source
evidence is in [its dossier](../docs/evidence/spec-041-gossip-review.md).
SPEC-042 is implemented and archived with 55 codec-bearing slots / 61
direction-specific contracts, three catalog-only slots plus two direction
dispositions, 124 independent fixtures and 73 public tests; per-row native/source
review complete. Its S→C `0x03C6` and six other active-handler messages have valid
empty bodies under the general rule; native EOF behavior remains untraced.
See
[its dossier](../docs/evidence/spec-042-review.md). SPEC-043 is implemented
and archived with all 24 directions, including native-only `SMSG_RWHOIS`; both
stand-state layouts have direct native traces. SPEC-044 is implemented and archived: 24 typed codecs across 26 slots, two reviewed catalog-only/nonblocking dispositions, 71 valid body fixtures plus six malformed regressions (GM-count overlap and five defense-message cases), 39 public tests (including GM specialized routes, sender-name count boundary, and distinct inspectable negative MOTD counts), native bounded-CString limits enforced, and both direct/queued `CMSG_MESSAGECHAT` type-47 layouts audited; mandatory local gates pass. SPEC-047 implements 15 directional guild-bank codecs across 12 slots; 32 independent fixtures, 20 focused tests plus five public fixture integration tests, explicit log selector coverage for event types 4–9, four-oracle review, exhaustive dispositions for 193 native literal hits, and required local gates complete. `GetString` capacities include NUL; over-capacity strings missing an in-buffer terminator are rejected before later fields. SPEC-048 implements 19 directional petition/tabard codecs across 16 slots; 26 independent fixtures, eleven public tests, exhaustive four-source row review and 363 native literal-hit dispositions are complete. No row is catalog-only. Native petition buffer capacities, raw values, query-key semantics, both turn-in lengths, and active `0x038F` handler are documented; local gates and architecture tests pass. No fuzz, capture, or hosted-CI assurance is claimed. SPEC-049 implements 33 codecs across 32 slots and 38 directions, with five reviewed catalog-only dispositions, 94 independent fixtures and 37 public tests; native/source review includes the stable-name 80-byte NUL-inclusive bound and state-dependent five-row stable-array capacity. Required local gates passed; no fuzz/capture/EOF assurance is claimed. Numeric work resumes at SPEC-053. The complete build-12340
catalog remains the final target.

SPEC-001 includes architecture foundations: fixed-target metadata, AST/Cargo
guards and completion/CI configuration.
The catalog plan does not establish native packet coverage. Feature work must
reuse the binding [architecture](../docs/architecture.md) and
[available foundations](../docs/bootstrap.md); no feature-local architecture fork.

Read [CONTRACT.md](CONTRACT.md), the exhaustive [COVERAGE.md](COVERAGE.md), and
[WIRE-TYPES.md](WIRE-TYPES.md) and [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md).
The reference now includes monster-move fixes; reputation corrections remain
explicit local contract overrides. Every applicable named regression is required.
Unreviewed source-backed candidates are research baselines, not wire contracts.
[CONTRACT.md](CONTRACT.md) governs row admission and catalog-only handling;
[COVERAGE.md](COVERAGE.md) records dispositions. This plan remains the complete
observed-catalog target, without asserting every slot is a native packet.

## Feature sequence

The blocker column counts unresolved missing gtker layouts and explicitly
disputed world opcode directions only. Catalog-only row handling is defined in
CONTRACT.md. Movement, Warden, compression and other source-backed features
retain their separately stated layout/evidence/crypto gates.
Exact codec and receiver paths are indexed in
[ORACLE-LOCATORS.md](ORACLE-LOCATORS.md).

| Spec | Feature | Owned world slots | Login pairs | Catalog/direction blockers | Status |
| --- | --- | --- | --- | --- | --- |
| [SPEC-001](implemented/SPEC-001-login-challenge-requests.md) | Login challenge requests | 0 | 2 | 0 | implemented |
| [SPEC-002](implemented/SPEC-002-login-logon-challenge-replies.md) | Login logon challenge replies | 0 | 1 | 0 | implemented |
| [SPEC-003](implemented/SPEC-003-login-logon-proofs.md) | Login logon proofs, results and login survey | 0 | 3 | 0 | implemented |
| [SPEC-004](implemented/SPEC-004-login-reconnect-replies-and-proofs.md) | Login reconnect replies and proofs | 0 | 3 | 0 | implemented |
| [SPEC-005](implemented/SPEC-005-login-realm-lists.md) | Login realm lists | 0 | 2 | 0 | implemented |
| [SPEC-006](implemented/SPEC-006-login-patch-transfer.md) | Login patch-transfer messages | 0 | 5 | 0 | implemented |
| [SPEC-007](implemented/SPEC-007-login-framing-and-dispatch.md) | Login framing and directional dispatch | 0 | 0 | 0 | implemented |
| [SPEC-008](implemented/SPEC-008-srp-and-integrity-boundary.md) | SRP and login-integrity boundary | 0 | 0 | 0 | implemented |
| [SPEC-009](implemented/SPEC-009-wire-primitives-and-bounds.md) | Wire primitives and bounded codec errors | 0 | 0 | 0 | implemented |
| [SPEC-010](implemented/SPEC-010-world-opcode-catalogs.md) | World opcode catalogs and direction metadata | 0 | 0 | 0 | legacy candidate snapshot delivered; native membership/count audit remains open |
| [SPEC-011](implemented/SPEC-011-world-framing.md) | World framing and extended server headers | 0 | 0 | 0 | implemented |
| [SPEC-012](implemented/SPEC-012-wrath-header-cryptography.md) | Wrath header cryptography | 0 | 0 | 0 | implemented |
| [SPEC-013](implemented/SPEC-013-compression-and-compound-envelopes.md) | Compression and compound packet envelopes | 3 | 0 | 0 | implemented |
| [SPEC-014](implemented/SPEC-014-world-authentication-and-addons.md) | World authentication and addon negotiation | 4 | 0 | 0 | implemented |
| [SPEC-015](implemented/SPEC-015-character-screen.md) | Character enumeration and character services | 25 | 0 | 0 | implemented |
| [SPEC-016](implemented/SPEC-016-world-login-logout-and-liveness.md) | World login/logout and liveness | 15 | 0 | 0 | implemented: 14 codecs; BOOTME reviewed catalog-only/nonblocking |
| [SPEC-017](implemented/SPEC-017-queries-and-template-responses.md) | Queries and template responses | 33 | 0 | 9 | implemented:25 admitted rows /26 bodies;8 reviewed catalog-only nonblocking |
| [SPEC-018](implemented/SPEC-018-movement-info.md) | Shared Wrath movement information | 0 | 0 | 0 | implemented |
| [SPEC-019](implemented/SPEC-019-player-movement.md) | Player movement messages | 24 | 0 | 0 | implemented;47 directions, native034A S→C |
| [SPEC-020](implemented/SPEC-020-movement-control-and-acknowledgements.md) | Movement controls and acknowledgements | 98 | 0 | 0 | implemented;80 admitted rows /81 directions;18 reviewed catalog-only nonblocking |
| [SPEC-021](implemented/SPEC-021-monster-and-spline-movement.md) | Monster and spline movement | 29 | 0 | 0 | implemented;29 admitted rows/directions |
| [SPEC-022](implemented/SPEC-022-world-transfer-and-teleports.md) | World transfers, teleports and bind metadata | 19 | 0 | 0 | implemented |
| [SPEC-023](implemented/SPEC-023-taxi-and-mount-messages.md) | Taxi and mount messages | 21 | 0 | 0 | implemented:16 bodies /16 directions; five reviewed catalog-only rows |
| [SPEC-024](implemented/SPEC-024-vehicle-messages.md) | Vehicle messages | 13 | 0 | 0 | implemented:10 bodies /10 directions; three reviewed catalog-only rows |
| [SPEC-025](implemented/SPEC-025-update-field-catalog-and-masks.md) | Update-field catalog and masks | 0 | 0 | 0 | implemented: raw masks and all 324 named field groups |
| [SPEC-026](implemented/SPEC-026-object-update-and-destruction.md) | Object updates and destruction | 2 | 0 | 0 | implemented; source/native review and independent fixtures in [dossier](../tests/fixtures/spec_026/README.md) |
| [SPEC-027](implemented/SPEC-027-gameobject-interactions.md) | Gameobject interactions and notifications | 11 | 0 | 0 | implemented: ten admitted bodies/directions; one reviewed catalog-only/nonblocking; local gates pass; independent review pending |
| [SPEC-028](implemented/SPEC-028-combat-control-and-duels.md) | Combat control and duels | 24 | 0 | 0 | implemented: 24 admitted bodies/directions; 33 valid independent literals plus one malformed winner input; 13 public tests; directional opcode widths tested; local gates pass; independent review pending |
| [SPEC-029](implemented/SPEC-029-death-and-resurrection.md) | Death and resurrection messages | 13 | 0 | 0 | implemented: 12 admitted directions; only `0x01E5` reviewed catalog-only/nonblocking; 21 canonical body literals plus one selected-zero packed-GUID witness; twelve public tests; `0x0252` valid empty body |
| [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md) | Spell casting, channeling and targets | 22 | 20 | 2 | implemented; two catalog-only/nonblocking; 20 body codecs |
| [SPEC-031](implemented/SPEC-031-aura-cooldown-and-spell-state.md) | Auras, cooldowns and spell state | 49 | 0 | 0 | implemented: 39 body codecs/directions; ten reviewed catalog-only/nonblocking rows; 43 valid literals plus one named `0x020D` trailing-byte input; 16 public tests; local gates pass; independent review pending |
| [SPEC-032](implemented/SPEC-032-combat-spell-and-threat-logs.md) | Combat, spell and threat logs | 24 | 0 | 0 | implemented; 21 codecs, three reviewed catalog-only dispositions, 57 public tests; `0x0250` remains SPEC-070 provisional |
| [SPEC-033](implemented/SPEC-033-spellbooks-talents-and-skills.md) | Spellbooks, talents, glyphs and skills | 21 | 0 | 0 | implemented; 15 admitted slots / 16 directions, six bounded catalog-only dispositions; local `make check` passes |
| [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md) | Inventory, equipment and item services | 41 | 0 | 0 | implemented; 37 codecs; four reviewed catalog-only/nonblocking dispositions; all row contracts reviewed |
| [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md) | Vendors, banks, trainers and auctions | 21 | 0 | 0 | implemented; 21 directions/codecs; inventory list uses `try_new` plus explicit empty/items enum; B3 source-admitted, native receiver absent; `make check` passes; independent review pending |
| [SPEC-036](implemented/SPEC-036-loot-and-rolls.md) | Loot and rolls | 23 | 0 | 0 | implemented; 23 directional codecs and one reviewed catalog-only disposition; SPEC-071 ran before SPEC-037 |
| [SPEC-037](implemented/SPEC-037-trade.md) | Trade messages | 12 | 0 | 0 | implemented; 12 directional codecs, 44 independent fixtures, ten public tests including structured update properties; native/source review complete; client opcode constants `u32`, server `u16`, body lengths fallible; no fuzz or capture assurance |
| [SPEC-038](implemented/SPEC-038-auctions.md) | Auction messages | 14 | 0 | 0 | implemented; 15 directional codecs, 28 opcode-scoped fixture files / 24 distinct exact-byte bodies, 11 public tests; native/source review complete; ORACLE-038 records native bidder-notification width, command-result tails and pending-sales string bound; no fuzz/capture/EOF assurance |
| [SPEC-039](implemented/SPEC-039-mail.md) | Mail messages | 13 | 0 | 0 | implemented; 14 directional codecs, 28 independent fixtures, 22 public tests; native/source review complete; no fuzz/capture/EOF assurance |
| [SPEC-040](implemented/SPEC-040-quests.md) | Quest messages | 41 | 0 | 0 | implemented; 34 directional codecs across 33 codec-bearing slots, eight reviewed catalog-only/nonblocking slots; 67 independent fixtures; evidence dossier complete |
| [SPEC-041](implemented/SPEC-041-gossip-and-npc-dialog.md) | Gossip and NPC dialog | 8 | 0 | 0 | implemented; seven admitted codecs, one reviewed catalog-only row; native-clamped gossip count and all fixture records corrected; `0x01B6` valid empty body |
| [SPEC-042](implemented/SPEC-042-groups-and-raids.md) | Groups and raids | 58 | 0 | 0 | implemented; 55 codec-bearing slots / 61 directions; three catalog-only slots plus two direction dispositions; 124 independent fixtures, 73 tests; six newly corrected empty-handler messages plus `0x03C6`; native/source review complete |
| [SPEC-043](implemented/SPEC-043-social-contacts-and-who.md) | Social contacts and who queries | 24 | 0 | 0 | implemented; 24 directional codecs; 34 synthetic fixtures; twelve focused tests; native/source review in dossier; no fuzz/capture assurance; native stand-state traces reviewed |
| [SPEC-044](implemented/SPEC-044-chat-and-emotes.md) | Chat, emotes and user-list messages | 26 | 0 | 0 | implemented; 24 typed codecs, two reviewed catalog-only/nonblocking rows; 71 valid fixtures plus six malformed regressions (one GM-count overlap and five defense-message cases), 39 focused tests; native/source audit (including GM specialized routes, both type-47 chat layouts, and raw MOTD count accessor) and mandatory local gates pass; no fuzz/capture/hosted-CI assurance |
| [SPEC-045](implemented/SPEC-045-channels-and-voice-control.md) | Channels and voice control | 45 | 0 | 0 | implemented; 40 directional codecs, five reviewed catalog-only/nonblocking rows; native/source review complete; 59 synthetic independent fixtures; 21 focused tests; explicit opcode identity and flat-record API regressions; required local gates pass; no fuzz/capture/hosted-client assurance |
| [SPEC-046](implemented/SPEC-046-guilds.md) | Guild messages | 29 | 0 | 0 | implemented; 28 codec-bearing slots / 31 directions and one reviewed catalog-only `0x0081`; 24 valid fixtures plus one malformed `u32::MAX` roster-count fixture, twelve focused tests with separately constructed exact-byte writes for all 31 directions, decoder-tested string bounds, and flat wire-record fields; native/source review and discrepancy adjudication in dossier; required local gates pass (`make check`, including architecture tests) |
| [SPEC-047](implemented/SPEC-047-guild-banks.md) | Guild bank messages | 12 | 0 | 0 | implemented; 15 directional codecs; 32 independent fixtures (28 ordinary canonical, two maximum-valid-capacity strings, two missing-terminator overflow inputs); 20 focused tests plus five public fixture integration tests; zero tab/slot counts and zero log entries tested; all explicit guild-bank log selectors covered; zero-random-property and raw nonzero-`unknown2` regressions; native NUL-inclusive `GetString` capacity tests plus maximum-plus-one S→C constructor rejection; fixed and variable body-length APIs return `Result<usize, GuildError>`; exhaustive four-oracle review and 193 native literal-hit dispositions complete; required local gates pass (`make check`); no capture/fuzz/hosted-CI assurance |
| [SPEC-048](implemented/SPEC-048-petitions-and-tabards.md) | Petitions, charters and tabards | 16 | 0 | 0 | implemented; 19 directional codecs, 26 independent fixtures, eleven public tests; all native/source rows reviewed, including active `0x038F`; no catalog-only rows; bounded petition-string public types, independent 255-signature maximum bytes, native ten-record showlist limit, native string capacities, rename-buffer branch, and turn-in variants retained; exhaustive 363 literal-hit review; required local gates pass; no fuzz/capture/hosted-CI assurance |
| [SPEC-049](implemented/SPEC-049-pets-and-stables.md) | Pets, stables and pet talents | 37 | 0 | 0 | implemented and archived; 33 codecs across 32 slots / 38 directions, five reviewed catalog-only dispositions; 94 fixtures, 37 public tests; native/source review includes no codec-local stable-name cap (codec accepts 80 content bytes plus NUL; native handler proceeds to state read without established later rejection) and state-dependent five-row stable-array capacity; required local gates passed; no fuzz/capture/EOF assurance |
| [SPEC-050](implemented/SPEC-050-progression-and-reputation.md) | Progression, reputation and titles | 14 | 0 | 0 | implemented; twelve admitted directional codecs, two bounded reviewed catalog-only rows, 35 independent literals, eleven public tests; four-source dossier complete; `make check` passes locally; no capture/EOF/fuzz/hosted-CI assurance |
| [SPEC-051](implemented/SPEC-051-battlegrounds-and-pvp.md) | Battlegrounds and PvP | 47 | 0 | 0 | implemented; 34 codec-bearing slots / 37 directions, 13 reviewed catalog-only/nonblocking dispositions; 47 independent literals, five malformed count fixtures, one malformed arena-name decoder fixture, three named count regressions, 22 public tests including all 37 opcode value/directional-width checks; `0x046F` exact body shape unresolved and no codec claimed; per-row four-source review and required local gates complete; capture/native EOF/fuzz/hosted-CI assurance not claimed |
| [SPEC-052](implemented/SPEC-052-arena-teams-and-commentator.md) | Arena teams and commentator messages | 40 | 0 | 0 | implemented; 31 codec-bearing slots / 32 directions, nine reviewed catalog-only/nonblocking dispositions, 57 synthetic body fixtures, 13 public tests; native bounded-string decode/encode limits and native/source dossier; required local gates complete; no capture/fuzz/EOF/hosted-CI assurance |
| [SPEC-053](implemented/SPEC-053-lfg-and-meetingstone.md) | Looking-for-group and meetingstone messages | 28 | 0 | 0 | implemented; 27 codec directions, one reviewed catalog-only/nonblocking row, 47 valid literals, nine malformed count/string-boundary regressions, 16 public tests; native/source dossier; required local gates pass; no capture/fuzz/EOF/hosted-CI assurance |
| [SPEC-054](implemented/SPEC-054-achievements.md) | Achievement messages | 9 | 8 | 1 | implemented; eight native-evidenced codecs, one reviewed catalog-only/nonblocking row; 13 valid / seven malformed fixtures, eleven focused tests; [native/four-source dossier](../docs/evidence/spec-054-review.md), [fixtures](../tests/fixtures/spec_054/README.md); no capture/fuzz/native EOF/hosted-CI assurance |
| [SPEC-055](implemented/SPEC-055-archived.md) | Calendar messages | 37 | 36 | 1 | implemented; 45 independent fixtures, 18 focused public tests plus one arbitrary-input proptest case, native/source review complete; archived local gates passed and raw-u32 event-type correction passed focused `cargo test --test spec_055` and `make check`; no capture/native-EOF/fuzz/hosted-CI assurance |
| [SPEC-056](implemented/SPEC-056-account-cache-and-client-settings.md) | Account cache and client settings | 19 | 19 | 0 | implemented and archived; all directional bodies and four-source evidence complete; 54 independent fixtures, 15 public tests; no capture/fuzz/native EOF/hosted-CI assurance |
| [SPEC-057](implemented/SPEC-057-world-state-and-client-presentation.md) | World state, instances and client presentation | 29 | 21 | 8 | implemented and archived; 22 directional bodies, 39 independent fixtures across 41 IDs, 13 focused tests, per-row native instruction/source review and local quality gates complete |
| [SPEC-058](implemented/SPEC-058-warden-wire-contract.md) | Opaque Warden message bodies | 2 | 2 | 0 | implemented and archived; six independent literals, four public tests, and required local gates pass |
| [SPEC-059](SPEC-059-support-tickets-and-surveys.md) | Support tickets, surveys and reports | 26 | 0 | 0 | all 21 admitted directions implemented; five implementation-stage catalog-only rows remain codec-free; local checks passed, independent review pending |
| [SPEC-060](SPEC-060-refer-a-friend.md) | Refer-a-friend and level grants | 7 | 0 | 3 | unimplemented |
| [SPEC-061](SPEC-061-dance-and-minigame-catalog.md) | Dance, minigame and lottery catalog families | 23 | 0 | 23 | unimplemented |
| [SPEC-062](SPEC-062-console-and-developer-catalog.md) | Console and developer catalog families | 19 | 0 | 18 | unimplemented |
| [SPEC-063](SPEC-063-gm-administration-catalog.md) | GM administration catalog families | 33 | 0 | 33 | unimplemented |
| [SPEC-064](SPEC-064-cheat-debug-and-profiling-catalog.md) | Cheat, debug and profiling catalog families | 74 | 0 | 74 | unimplemented |
| [SPEC-065](SPEC-065-legacy-services-and-reserved-slots.md) | Legacy services and reserved-looking slots | 17 | 0 | 17 | unimplemented |
| [SPEC-066](SPEC-066-legacy-world-auth-and-redirection.md) | Legacy world authentication and redirection | 11 | 0 | 10 | unimplemented |
| [SPEC-067](SPEC-067-umsg-and-catalog-boundaries.md) | UMSG and catalog boundary audit | 4 | 0 | 4 | unimplemented |
| [SPEC-068](SPEC-068-full-dispatch-and-compatibility-gate.md) | Full directional dispatch and compatibility gate | 1 | 0 | 0 | unimplemented |
| [SPEC-069](implemented/SPEC-069-login-account-credentials.md) | Login account credentials and dependency-free facade | 0 | 0 | 0 | implemented (approved out-of-order slice) |
| [SPEC-070](implemented/SPEC-070-rustshire-provisional-message-slice.md) | Rustshire world-message slice | 0 (ownership stays with canonical specs) | 0 | 0 | historical delivery of 75 codecs and 57 reuses; native-trace audit required |
| [SPEC-071](implemented/SPEC-071-rustshire-queued-feature-protocol-slice.md) | Rustshire queued-feature protocol slice | 0 (ownership stays with canonical specs) | 0 | 0 | implemented bounded slice; four approved source-consensus exceptions; exhaustive native audit remains outside scope |

## Coverage acceptance

- Exactly one payload owner for each native-disassembly-established world
  message/direction and each of 16 protocol-8 login message/direction pairs,
  including native survey 04. The legacy 1,310-slot reference inventory is not
  the runtime count; source-only rows stay in documentation, not code. Shared
  framing, crypto, compression, catalog, type and final-dispatch specs do not
  duplicate ownership. SPEC-068 uniquely owns `0x04CD` because its child
  boundaries require full typed dispatch; no other final-dispatch spec owns
  packet slots.
- 907 world slots have gtker candidate layouts; 403 do not. One source-backed
  slot has explicitly disputed direction. These counts describe evidence,
  not local support. Candidate MSG direction counts are never treated as proof.
- Infrastructure specs also cover complete framing, crypto boundaries, nested
  messages, all update fields and specialized shared types; not just top-level
  opcodes used by a server implementation.
- No optional family, opaque-only fallback, guessed empty packet or blanket
  exclusion of obsolete/debug/GM/voice/dance/Warden traffic may satisfy full
  native coverage. Reviewed non-native/internal slots remain in the inventory.
- Before each implementation, freeze reviewed field tables and independent
  expected-byte cases, resolving its evidence blockers. SPEC-068 requires every
  admitted direction/branch to have public codecs and independent fixture IDs.
- Native messages discovered outside the current reference union require an
  inventory update and a new spec before declaring compatibility complete.
- SPEC-027 implements ten admitted gameobject bodies; `0x0014` is reviewed
  catalog-only/nonblocking, not codec support. See its
  [source review and fixture IDs](../tests/fixtures/spec_027/README.md).

Maintain these Markdown documents directly. No source/code generator or new
production dependency is introduced by the roadmap.
