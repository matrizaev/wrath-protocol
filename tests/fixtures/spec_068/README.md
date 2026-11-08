# SPEC-068 compound-envelope fixtures

`dispatch-manifest.tsv` contains 1,074 world directions matching current
preliminary inventory, plus all 16 login directions (1,090 total; 474 C→S,
616 S→C). World rows: three from SPEC-013, four from SPEC-014, 22 from SPEC-015,
14 from SPEC-016, 26 from SPEC-017, 47 from SPEC-019, 81 from SPEC-020, 29 from
SPEC-021, 17 from SPEC-022, 16 from SPEC-023, ten from SPEC-024, two from
SPEC-026, ten from SPEC-027, 24 from SPEC-028, 12 from SPEC-029, 20 from
SPEC-030, 39 from SPEC-031, 21 from SPEC-032, 16 from SPEC-033, 37 from
SPEC-034, 21 from SPEC-035, 23 from SPEC-036, 12 from SPEC-037, 15 from
SPEC-038, 14 from SPEC-039, 34 from SPEC-040, seven from SPEC-041, 60 from
SPEC-042, 24 from SPEC-043, 24 from SPEC-044, 40 from SPEC-045, 31 from
SPEC-046, 15 from SPEC-047, 19 from SPEC-048, 33 from SPEC-049, 12 from
SPEC-050, 38 from SPEC-051, 32 from SPEC-052, 27 from SPEC-053, eight from
SPEC-054, 36 from SPEC-055, 19 from SPEC-056, 22 from SPEC-057, two from
SPEC-058, 21 from SPEC-059, five from SPEC-060, 13 from SPEC-061, two from
SPEC-062, six from SPEC-064, two from SPEC-065, six from SPEC-066, and one
from SPEC-068. Dispatch implementation is complete for this reconciled
inventory, not universal protocol coverage. All former provisional catalog rows now have codec-free bounded
`ReviewedCatalogOnly` dispositions; this does not prove native membership or
universal absence. The 403-slot gtker map gap has row-by-row owner/COVERAGE
reconciliation. `make check` and `cargo test --no-default-features` pass; Cargo
defines no package features. Fuzz infrastructure/smoke command is unavailable,
so no fuzz assurance is claimed.
`gtker-opcode-map.tsv` is an extract from pinned gtker revision
`c649e09477528a36472f8c05baff60c0fc7db4d6` with all 907 opcode names.
`tests/spec_068_source_gap_audit.rs` derives the 403 missing slots against the
1,310-row catalog and matches each gap opcode to its owner-specific COVERAGE
row, catalogued directions, codec status, layout evidence, and source rationale.
This crosswalk does not prove native membership or universal absence.
`catalog-row-review.tsv` records all 68 codec-free SPEC-064 rows plus SPEC-062
`0x0002`; `tests/spec_068_catalog_review.rs` checks row identity, direction,
owner, codec-free status, and bounded four-source dispositions.
`tests/spec_068_reconciled_manifest.rs` checks all 1,074 world direction keys
against implemented coverage rows and validates 167 SPEC-026/SPEC-033..041 rows
against source declarations, owner fixtures, and public dispatch. Dedicated
SPEC-031/SPEC-032 manifest tests cover all 39 spell-state and 21 combat-log
rows, including referenced branch fixtures. `tests/spec_068_channel_manifest.rs` checks all 40 SPEC-045 directions through
public dispatch with canonical witnesses; `tests/spec_068_channel_routes.rs`
also exercises all admitted client fixtures, voice-body siblings, and selector
branches.
`tests/spec_068_pet_catalog_manifest.rs` checks every SPEC-048 petition/tabard
and SPEC-049 pet/stable direction against its manifest metadata and canonical
fixture; owner route tests cover the additional branch and compound-boundary
fixtures. `tests/spec_068_character_manifest.rs` checks all 22 SPEC-015 character
service directions against their owner fixtures and manifest metadata.
`tests/spec_068_liveness_manifest.rs` checks all 14 SPEC-016 directions with
owner literals; `tests/spec_016.rs` separately exercises frame and field-boundary cases.
`tests/spec_068_query_manifest.rs` checks all 26 SPEC-017 directional routes
against canonical owner fixture bytes; query-owner suites cover branch and
compound-boundary variations. `tests/spec_068_redirection_manifest.rs` checks
all six SPEC-066 directions against owner literals; SPEC-066 tests also cover
frame/header-cipher fixtures. `tests/spec_068_death_manifest.rs` checks all
12 SPEC-029 directions; the owner suite separately covers boundary variants.
`tests/spec_068_auth_manifest.rs` checks all four SPEC-014 directions, including
explicit addon-count context; `tests/spec_068_envelope_manifest.rs` checks all
three SPEC-013 envelope directions without treating compressed output as
canonical byte-for-byte. `tests/spec_068_spell_manifest.rs` checks all 20
SPEC-030 directions using owner fixtures; richer optional spell branches remain
covered by SPEC-030 and SPEC-068 route tests. `tests/spec_068_gameobject_manifest.rs`
checks all ten SPEC-027 directions against owner fixtures. `tests/spec_068_combat_control_manifest.rs`
checks all 24 SPEC-028 directions, including native-reviewed combat/duel cases. `tests/spec_068_transfer_manifest.rs`
checks all 17 SPEC-022 directions, including both distinct `0x00C7` directions. `tests/spec_068_taxi_manifest.rs`
checks all 16 SPEC-023 directions against its owner table. `tests/spec_068_vehicle_manifest.rs`
checks all ten SPEC-024 directions against owner literals. `tests/spec_068_monster_movement_manifest.rs`
checks all 29 SPEC-021 directions against owner fixtures; compound child
boundaries remain exercised by `tests/spec_068_monster_movement_routes.rs`.
`tests/spec_068_player_movement_manifest.rs` checks all 47 SPEC-019 directions
against one canonical nested MovementInfo shape, plus outer mover GUID; the
owner route suite covers all 130 shapes per direction. `tests/spec_068_movement_control_manifest.rs`
checks all 81 SPEC-020 directions against the owner fixture set.
`tests/spec_068_reviewed_slices_manifest.rs` checks SPEC-050, SPEC-058,
and SPEC-065 manifest directions against owner fixtures; owner tests cover
additional progression branches, Warden remainders, and raw low-level-raid bytes.
`tests/spec_068_guild_bank_manifest.rs` checks all 15 SPEC-047 directions
through public dispatch with one canonical owner fixture per direction; the
owner route tests cover the remaining admitted selector and boundary shapes.
`tests/spec_068_guild_manifest.rs` checks all 31 SPEC-046 directions through
public dispatch with one canonical owner fixture per direction; owner route
tests independently cover selector branches and compound siblings.
`tests/spec_068_chat_manifest.rs` checks all 24 SPEC-044 directions through
public dispatch with one canonical owner fixture per direction; conditional
branches remain covered by owner tests and `tests/spec_068_chat_routes.rs`.
`tests/spec_068_manifest.rs` tests SPEC-052/SPEC-054 rows;
`tests/spec_068_lfg_manifest.rs` tests all 47 SPEC-053 fixture branches;
`tests/spec_068_trade_manifest.rs` tests all 18 SPEC-037 fixtures;
`tests/spec_068_client_settings_manifest.rs` tests all 27 listed SPEC-056
fixtures; `tests/spec_068_mail_manifest.rs` tests all 15 listed SPEC-039
fixtures; `tests/spec_068_calendar_manifest.rs` routes one canonical witness
per SPEC-055 direction, while owner tests cover conditional branches; and
`tests/spec_068_group_manifest.rs` checks all 60 SPEC-042 manifest directions
through public dispatch; owner route tests independently cover conditional
branches. `tests/spec_068_presentation_manifest.rs` checks all 22 SPEC-057 manifest
directions through public dispatch; `tests/spec_068_social_routes.rs` checks
all 24 SPEC-043 directions; and `tests/spec_068_battleground_manifest.rs`
checks all 38 SPEC-051 directions and 48 accepted fixture witnesses, including
`0x046F`; and `tests/spec_068_support_manifest.rs` checks all 21 SPEC-059
directions and 30 public-dispatch fixture witnesses; and
`tests/spec_068_referral_manifest.rs` checks all five SPEC-060 directions and
31 fixtures, preserving the selected-zero packed-GUID canonicalization case;
and `tests/spec_068_dance_manifest.rs` checks all 13 SPEC-061 directions and
23 fixtures, including packed-GUID canonicalization; and
`tests/spec_068_console_manifest.rs` checks both SPEC-062 directions and all
five fixtures. `tests/spec_068_login_manifest.rs` tests all 69 login fixtures
through public dispatch. These tests check typed variants, opcodes, directions,
bytes, and lengths, alongside owner tests that independently construct values
for exact encoding checks. These rows reconcile the current preliminary
inventory, not universal protocol coverage; outstanding catalog dispositions
remain outside their scope.

This dossier records synthetic fixtures for partial typed
`SMSG_MULTIPLE_PACKETS` (`0x04CD`, S→C), server dispatch, and SPEC-013 movement
composition. Fixtures are independently constructed from frozen native
child-stream and owning message contracts. They are not packet captures. The 16-byte `SMSG_CHECK_FOR_BOTS`
child uses canonical owner fixture `S064-0015-SC-RAW-16` and is not a new body
oracle.

SPEC-068 composition tests reuse SPEC-013 owner fixtures `P013-CU-EMPTY`,
`P013-CM-GUID-BOUNDARIES`, and corresponding inflated literals for `0x01F6` and
`0x02FB`; no duplicate bytes are maintained here. The new `0x051E` movement
fixtures below exercise typed children, nested ordered context, and unknown raw
records. All are synthetic.

SPEC-051's typed dispatcher coverage is in
[`tests/spec_068_battleground_routes.rs`](../../../tests/spec_068_battleground_routes.rs).
It reuses independent `tests/fixtures/spec_051/` owner literals for all admitted
battleground/PvP directions and selector branches; compound-sibling cases are
assembled in the test and do not duplicate owner fixture files.

SPEC-052's typed dispatcher coverage is in
[`tests/spec_068_arena_routes.rs`](../../../tests/spec_068_arena_routes.rs).
It routes all 17 admitted client and 15 server directions using independent
`tests/fixtures/spec_052/bodies.hex` owner literals, with every server route
followed by a logout sibling to check the shared-reader boundary. Cases are
synthetic and do not duplicate the owner fixture corpus.

SPEC-053's typed dispatcher coverage is in
[`tests/spec_068_lfg_routes.rs`](../../../tests/spec_068_lfg_routes.rs). It routes
all ten admitted client and 17 server directions through independent
`tests/fixtures/spec_053/bodies.hex` fixtures, exercises conditional branches
and follows nonterminal server bodies with a logout sibling. Contextual
`SMSG_KICK_REASON` routes preserve ordered caller-supplied glue state and remain
terminal. Cases are synthetic and do not duplicate owner fixtures.

SPEC-054's achievement routes are covered in
[`tests/spec_068_achievement_routes.rs`](../../../tests/spec_068_achievement_routes.rs):
one client query and seven server directions reuse independent SPEC-054 owner
fixtures and exercise exact dispatch bytes, suffix errors, and compound sibling
boundaries.

SPEC-055 calendar dispatch is covered in
[`tests/spec_068_calendar_routes.rs`](../../../tests/spec_068_calendar_routes.rs):
all 15 admitted client and 21 server directions reuse independent owner
fixtures. Tests verify typed variants, canonical bytes, conditional and
packed-GUID branches, and that every server calendar body leaves a logout
sibling intact. Cases are synthetic and do not duplicate owner fixtures.

SPEC-056 client-settings dispatch is covered in
[`tests/spec_068_client_settings_routes.rs`](../../../tests/spec_068_client_settings_routes.rs):
thirteen client directions and five newly routed server directions reuse the
SPEC-056 owner fixtures. All six admitted server directions now route, including
`SMSG_TUTORIAL_FLAGS` previously covered. Tests exercise compressed-output
limits, fixed/count-bounded sibling boundaries, and the terminal opaque-remainder
branch of `SMSG_UPDATE_ACCOUNT_DATA`. Cases are synthetic and do not duplicate
the owner fixture corpus.

SPEC-057 presentation dispatch is covered in
[`tests/spec_068_presentation_routes.rs`](../../../tests/spec_068_presentation_routes.rs):
all five admitted client and 17 server directions reuse SPEC-057 independent
fixtures and exercise every difficulty-result branch, counted world-state
layouts, selected-zero packed-GUID canonicalization, and compound sibling
boundaries.

SPEC-058 Warden dispatch is covered in
[`tests/spec_068_warden_routes.rs`](../../../tests/spec_068_warden_routes.rs):
C→S and S→C outer-body routes preserve empty, zero, mixed, and arbitrary opaque
remainders without claiming inner Warden semantics.

SPEC-059 support-message dispatch is covered in
[`tests/spec_068_gamemaster_routes.rs`](../../../tests/spec_068_gamemaster_routes.rs):
all 11 admitted client and ten admitted server directions reuse independent
owner fixtures. Server cases append logout-complete to verify shared-reader
boundaries across fixed, empty, counted, and selector-dependent bodies. Ticket
creation uses caller-selected decompression limits; fixtures remain synthetic.

SPEC-060 referral dispatch is covered in
[`tests/spec_068_referral_routes.rs`](../../../tests/spec_068_referral_routes.rs):
both admitted client and all three admitted server directions reuse independent
owner fixtures, including every failure selector and packed-GUID canonicalization.
Compound server cases append logout-complete to verify shared-reader boundaries.

SPEC-061 dance/minigame dispatch is covered in
[`tests/spec_068_dance_minigame_routes.rs`](../../../tests/spec_068_dance_minigame_routes.rs):
all five admitted client and eight admitted server directions reuse owner
fixtures. Tests cover minigame selectors/state tails, dance notification branches,
counted dance-query records, selected-zero packed-GUID canonicalization, and
compound siblings. Ten bounded `ReviewedCatalogOnly` rows remain unrouted.

SPEC-062 console dispatch is covered in
[`tests/spec_068_console_routes.rs`](../../../tests/spec_068_console_routes.rs):
both admitted server directions reuse independent owner fixtures, verify exact
bytes, and append logout-complete to check shared-reader boundaries. Its 17
all 17 codec-free SPEC-062 rows have bounded `ReviewedCatalogOnly` dispositions; `0x0002` retains an unadmitted CString candidate.

SPEC-019 player-movement dispatch is covered in
[`tests/spec_068_player_movement_routes.rs`](../../../tests/spec_068_player_movement_routes.rs):
all 23 ordinary opcodes route in both directions, plus server-only `0x034A`.
Every route is exercised against all 130 independent SPEC-018 nested movement
shapes; compound cases verify fixed child boundaries. No capture is claimed.

SPEC-022 transfer/teleport dispatch is covered in
[`tests/spec_068_transfer_routes.rs`](../../../tests/spec_068_transfer_routes.rs):
all seven admitted client and all ten admitted server directions reuse owner
fixtures; server tests append logout-complete to check shared-reader boundaries
across fixed, conditional, packed-GUID, and nested MovementInfo bodies. Cases
are synthetic and do not duplicate the owner fixture corpus.

SPEC-020 movement dispatch is covered in
[`tests/spec_068_movement_control_routes.rs`](../../../tests/spec_068_movement_control_routes.rs):
client charm-port/raw-position bodies and bidirectional `MSG_MOVE_START_BACKWARD`,
plus all eleven admitted server movement-update directions, reuse independent
owner fixtures; server updates append logout-complete to verify the `MovementInfo`
boundary. Nine server rate
updates are covered in [`tests/spec_068_rate_update_routes.rs`](../../../tests/spec_068_rate_update_routes.rs)
using the independent movement-plus-float fixture. All 22 server counter/rate/run
commands are covered in [`tests/spec_068_movement_command_routes.rs`](../../../tests/spec_068_movement_command_routes.rs)
using independent fixed-body literals. The distinct knockback command and
broadcast layouts route in [`tests/spec_068_knockback_routes.rs`](../../../tests/spec_068_knockback_routes.rs)
and both append logout-complete to verify owner boundaries. All 81 admitted
SPEC-020 directions now route; its 18 reviewed catalog-only rows remain
codec-free.

SPEC-021 routing covers its one client spline-completion request and all 28
server spline/monster-movement notifications in
[`tests/spec_068_monster_movement_routes.rs`](../../../tests/spec_068_monster_movement_routes.rs).
Synthetic fixed-body literals cover every server opcode. One compound sequence
places every server body before a logout-complete sibling to verify owner-reader
boundaries, including STOP, transport STOP, spline rates, state changes, and
flight sync.

SPEC-023 routing covers all eight admitted client taxi/mount requests and eight
server notifications in
[`tests/spec_068_taxi_routes.rs`](../../../tests/spec_068_taxi_routes.rs).
Expected bodies come from the independent `bodies.tsv` fixtures; every server
fixture is paired with logout-complete to verify body boundaries. Five reviewed
catalog-only rows remain unrouted.

SPEC-024 routing covers eight client vehicle-control directions and both
server notifications in
[`tests/spec_068_vehicle_routes.rs`](../../../tests/spec_068_vehicle_routes.rs).
Owner fixtures cover conditional movement, empty requests, packed/full GUIDs,
vehicle records, and packed-GUID canonicalization. Server notifications are
paired with logout-complete to verify shared-reader boundaries. Three reviewed
catalog-only rows remain codec-free.

SPEC-028 routing covers all four client attack/duel requests and all 20 server
combat/duel directions in
[`tests/spec_068_combat_control_routes.rs`](../../../tests/spec_068_combat_control_routes.rs).
Every opcode uses an independent owner literal; one compound sequence verifies
fixed, empty, packed-GUID, counted attacker-state, environmental-damage, and
terminated-name child boundaries before logout-complete.

SPEC-039 routing is covered in
[`tests/spec_068_mail_routes.rs`](../../../tests/spec_068_mail_routes.rs): all nine
client directions and five server directions use owner fixtures. The compound
fixture sequence checks selector tails, variable mail-list records, counted
next-mail-time records, and fixed children before logout-complete.

SPEC-026 object-update/destruction dispatch is covered in
[`tests/spec_068_object_update_routes.rs`](../../../tests/spec_068_object_update_routes.rs):
both admitted server directions reuse independent owner fixtures and append
logout-complete to verify count-owned and fixed child boundaries. Cases are
synthetic and do not duplicate the owner fixture corpus.

SPEC-027 gameobject dispatch is covered in
[`tests/spec_068_gameobject_routes.rs`](../../../tests/spec_068_gameobject_routes.rs):
all three admitted client and seven server directions reuse independent owner
fixtures. Tests cover packed-GUID canonicalization and append logout-complete to
server bodies to verify shared-reader boundaries, including counted raw text.
Cases are synthetic and do not duplicate the owner fixture corpus.

SPEC-065 legacy-service dispatch is covered in
[`tests/spec_068_legacy_service_routes.rs`](../../../tests/spec_068_legacy_service_routes.rs):
both admitted client directions route all eight saved raw-octet fixtures,
including synthetic `0x80` and `0xFF` preservation cases; no server-acceptance
claim is made.

SPEC-066 redirection/control dispatch is covered in
[`tests/spec_068_redirection_routes.rs`](../../../tests/spec_068_redirection_routes.rs):
all three admitted C→S and all three S→C directions route the eight independent
owner body fixtures, including empty-account auth and empty-body resume cases.
Server compound tests verify fixed and empty child boundaries. The five
implementation-stage catalog-only candidates remain unrouted.

SPEC-067 contributes four reviewed catalog-only UMSG rows and no admitted body
directions. `tests/spec_068_catalog_boundaries.rs` verifies both direction
resolvers reject each row as unresolved; no codec or successful-route manifest
row is added. This is not a universal absence or traffic claim.

Native evidence for `0x04CD` is frozen in
[SPEC-068 §4](../../specs/implemented/SPEC-068-full-dispatch-and-compatibility-gate.md)
and the approved implementation plan. In brief: children begin with a
little-endian u16 server opcode and have no generic length/count; nested
`0x04CD` consumes the remaining child stream. This establishes child boundaries,
not native packet EOF policy. No capture behavior is claimed.

| Fixture ID | File | Expected observation |
| --- | --- | --- |
| `S068-04CD-SC-EMPTY` | `smsg-multiple-packets-empty.hex` | Empty root sequence. |
| `S068-04CD-SC-ONE-MOVIE` | `smsg-multiple-packets-one-movie.hex` | One `SMSG_TRIGGER_MOVIE`, movie ID `0x12345678`. |
| `S068-04CD-SC-NONSUFFIX-0131-SPELL-START-WITH-LOGOUT` | `smsg-multiple-packets-spell-start-with-logout-complete.hex` | All-fields `SMSG_SPELL_START` owner body followed by logout-complete; exercises shared-reader sibling boundary. |
| `S068-04CD-SC-NONSUFFIX-0132-SPELL-GO-WITH-LOGOUT` | `smsg-multiple-packets-spell-go-with-logout-complete.hex` | All-fields `SMSG_SPELL_GO` owner body followed by logout-complete; exercises counted and conditional field boundaries. |
| `S068-04CD-SC-NONSUFFIX-0330-CHAIN-TARGETS-WITH-LOGOUT` | `smsg-multiple-packets-spell-chain-targets-with-logout-complete.hex` | Counted `SMSG_SPELL_UPDATE_CHAIN_TARGETS` owner body followed by logout-complete; exercises explicit target-count boundary. |
| `S068-04CD-SC-NONSUFFIX-015B-RESURRECT-REQUEST-WITH-LOGOUT` | `smsg-multiple-packets-resurrect-request-with-logout-complete.hex` | Counted-NUL `SMSG_RESURRECT_REQUEST` leaves following empty logout-complete as sibling; owner fixture `S029-015B-SC-RESURRECT-REQUEST-EMPTY-NAME` supplies its independent body bytes. |
| `S068-051E-SC-MULTIPLE-MOVES-MOVIE` | `smsg-multiple-moves-one-movie.hex` | `SMSG_MULTIPLE_MOVES` with one bounded `SMSG_TRIGGER_MOVIE` mini child; typed decode/encode exact-byte test. |
| `S068-051E-SC-CONTEXT-ADDONS` | `smsg-multiple-moves-context-addons.hex` | Nested `SMSG_MULTIPLE_PACKETS` addon child followed by addon sibling; context counts `[0, 0]` prove one cursor spans both. |
| `S068-051E-SC-UNKNOWN-CHILD` | `smsg-multiple-moves-unknown-child.hex` | Unknown opcode `0xFFFF` retains exact bounded raw mini record and re-encodes unchanged. |
| `S068-04CD-SC-LOGIN-TIME` | `smsg-multiple-packets-login-time.hex` | `SMSG_LOGIN_SETTIMESPEED` routed through SPEC-016 owner codec. |
| `S068-04CD-SC-LOGOUT-RESPONSE` | `smsg-multiple-packets-logout-response.hex` | `SMSG_LOGOUT_RESPONSE` preserves raw result and instant fields. |
| `S068-04CD-SC-LOGOUT-CANCEL-ACK` | `smsg-multiple-packets-logout-cancel-ack.hex` | Empty `SMSG_LOGOUT_CANCEL_ACK` child. |
| `S068-04CD-SC-TIME-SYNC-REQUEST` | `smsg-multiple-packets-time-sync-request.hex` | `SMSG_TIME_SYNC_REQ` preserves maximum counter word. |
| `S068-04CD-SC-PONG` | `smsg-multiple-packets-pong.hex` | One `SMSG_PONG`, sequence `0x12345678`, parsed by its SPEC-016 owner codec. |
| `S068-04CD-SC-SUFFIX-0099-YOU-JOINED-NO-EXTRA` | `smsg-multiple-packets-channel-you-joined-no-extra.hex` | Selector-2 notification without optional extra; stream remainder selects terminal branch. |
| `S068-04CD-SC-SUFFIX-0099-YOU-JOINED-EXTRA` | `smsg-multiple-packets-channel-you-joined-extra.hex` | Selector-2 optional text retains `4D 00`; no sibling follows. |
| `S068-04CD-SC-SUFFIX-0099-UNKNOWN` | `smsg-multiple-packets-channel-unknown-remainder.hex` | Unknown selector preserves opaque remainder `4D 00`. |
| `S068-04CD-SC-NONSUFFIX-0099-FIXED` | `smsg-multiple-packets-channel-joined-fixed-with-sibling.hex` | Selector-0 fixed GUID payload permits following logout-complete child. |
| `S068-04CD-SC-SUFFIX-041A-NONZERO-ABSENT` | `smsg-multiple-packets-declined-names-error-absent-guid.hex` | Nonzero result without optional GUID is terminal; constructor forbids later sibling or marker. |
| `S068-04CD-SC-SUFFIX-041A-NONZERO-GUID` | `smsg-multiple-packets-declined-names-error-guid.hex` | Nonzero result with optional GUID is terminal. |
| `S068-04CD-SC-SUFFIX-041A-NONZERO-GUID-WITH-SIBLING` | `smsg-multiple-packets-declined-names-error-guid-with-sibling.hex` | Appended logout-complete-shaped bytes return trailing error. |
| `S068-04CD-SC-CONTEXT-02EF-ZERO` | `smsg-multiple-packets-addon-info-zero-count.hex` | Caller count zero selects empty addon list and zero banned records. |
| `S068-04CD-SC-CONTEXT-02EF-ONE-WITH-SIBLING` | `smsg-multiple-packets-addon-info-one-count-with-sibling.hex` | Caller count one selects one record; following logout remains separate child. |
| `S068-04CD-SC-CONTEXT-02EF-NESTED-ORDER` | `smsg-multiple-packets-addon-info-nested-count-order.hex` | Counts `[0, 1]` consumed root-to-nested in wire order. |
| `S068-04CD-SC-CONTEXT-03C5-EMPTY` | `smsg-multiple-packets-kick-reason-empty.hex` | Active glue context preserves empty-body default reason. |
| `S068-04CD-SC-CONTEXT-03C5-ACTIVE-NO-SEED` | `smsg-multiple-packets-kick-reason-active-no-seed.hex` | Inactive context accepts reason without token seed. |
| `S068-04CD-SC-SUFFIX-03C5-ACTIVE-SEED` | `smsg-multiple-packets-kick-reason-active-seed.hex` | Active context consumes exact 16-byte token seed and terminates sequence. |
| `S068-04CD-SC-NONSUFFIX-041A-ZERO` | `smsg-multiple-packets-declined-names-success-with-sibling.hex` | Zero result selects fixed GUID and permits following logout-complete. |
| `S068-04CD-SC-SUFFIX-0134` | `smsg-multiple-packets-spell-cooldown-remainder.hex` | One cooldown entry to body end; constructor rejects later siblings or nested markers. |
| `S068-04CD-SC-NONSUFFIX-0266-0152-01C8` | `smsg-multiple-packets-spell-state-fixed-siblings.hex` | Flat spell modifier, packed break-target GUID, empty fish-not-hooked, then logout; verifies fixed/empty owner-reader boundaries. |
| `S068-04CD-SC-NONSUFFIX-014F-0487` | `smsg-multiple-packets-spell-state-counted-siblings.hex` | Count-bounded spell-break log and rune-resync records each leave logout-complete sibling; verifies count-owned shared-reader progress. |
| `S068-04CD-SC-NONSUFFIX-0150-LOGOUT` | `smsg-multiple-packets-spell-heal-log-with-logout-complete.hex` | Fixed packed-GUID heal log leaves following logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0483-LOGOUT` | `smsg-multiple-packets-threat-update-with-logout-complete.hex` | Counted threat update consumes two records, leaving logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-024C-LOGOUT` | `smsg-multiple-packets-spell-log-execute-with-logout-complete.hex` | Nested spell-execute effect and target counts leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0514-LOGOUT` | `smsg-multiple-packets-combat-log-multiple-with-logout-complete.hex` | Counted inner combat-log batch decodes typed `0x0151`, retains unknown no-payload opcode, then leaves logout-complete sibling. |
| `S068-04CD-SC-SUFFIX-0121` | `smsg-multiple-packets-trade-status-extended-remainder.hex` | One 73-byte item record consumes remainder; siblings and nested markers rejected. |
| `S068-04CD-SC-SUFFIX-0321-FULL` | `smsg-multiple-packets-raid-target-update-remainder.hex` | Full-list marker and entries through body end; terminal constructor behavior. |
| `S068-04CD-SC-SUFFIX-0321-PARTIAL` | `smsg-multiple-packets-raid-target-update-partial-remainder.hex` | Setter GUID and entries through body end; terminal constructor behavior. |
| `S068-04CD-SC-SUFFIX-0495` | `smsg-multiple-packets-aura-update-all-remainder.hex` | One removal record through body end; constructor rejects later siblings or nested markers. |
| `S068-04CD-SC-SUFFIX-0130-NO-TAIL` | `smsg-multiple-packets-cast-failed-no-tail.hex` | `SMSG_CAST_FAILED` base only; remainder determines optional words. |
| `S068-04CD-SC-SUFFIX-0130-ONE-TAIL` | `smsg-multiple-packets-cast-failed-one-tail.hex` | One raw optional u32 word, including opcode-looking low bytes. |
| `S068-04CD-SC-SUFFIX-0130-TWO-TAILS` | `smsg-multiple-packets-cast-failed-two-tails.hex` | Two raw optional u32 words; final child owns remainder. |
| `S068-04CD-SC-SUFFIX-0138-NO-TAIL` | `smsg-multiple-packets-pet-cast-failed-no-tail.hex` | `SMSG_PET_CAST_FAILED` base only; remainder determines optional words. |
| `S068-04CD-SC-SUFFIX-0138-ONE-TAIL` | `smsg-multiple-packets-pet-cast-failed-one-tail.hex` | One raw optional u32 word, including opcode-looking low bytes. |
| `S068-04CD-SC-SUFFIX-0138-TWO-TAILS` | `smsg-multiple-packets-pet-cast-failed-two-tails.hex` | Two raw optional u32 words; final child owns remainder. |
| `S068-04CD-SC-SUFFIX-0130-TWO-TAILS-WITH-SUFFIX` | `smsg-multiple-packets-cast-failed-two-tails-with-suffix.hex` | Two tail words plus extra two bytes return trailing-input error. |
| `S068-04CD-SC-SUFFIX-003F-ABSENT` | `smsg-multiple-packets-transfer-pending-absent.hex` | Map-only `SMSG_TRANSFER_PENDING` branch; a later child would alter optional-tail selection. |
| `S068-04CD-SC-SUFFIX-003F-ABSENT-WITH-SIBLING` | `smsg-multiple-packets-transfer-pending-absent-with-sibling.hex` | A following opcode selects partial optional metadata and returns typed truncation, never a sibling. |
| `S068-04CD-SC-SUFFIX-003F-TRANSPORT` | `smsg-multiple-packets-transfer-pending-transport.hex` | Transport-present branch retains `4D 00` inside source-map word; no sibling is parsed. |
| `S068-04CD-SC-SUFFIX-003F-TRANSPORT-WITH-SIBLING` | `smsg-multiple-packets-transfer-pending-with-sibling.hex` | Extra logout-complete-shaped bytes fail complete-child validation as trailing bytes. |
| `S068-04CD-SC-SUFFIX-03AE-ABSENT` | `smsg-multiple-packets-ready-check-absent.hex` | Ready-check confirm without optional state; construction rejects later sibling or nested marker. |
| `S068-04CD-SC-SUFFIX-03AE-PRESENT` | `smsg-multiple-packets-ready-check-present.hex` | Optional raw state `4D` is terminal despite fixed one-byte shape. |
| `S068-04CD-SC-SUFFIX-03AE-PRESENT-WITH-SIBLING` | `smsg-multiple-packets-ready-check-present-with-sibling.hex` | Following logout-complete-shaped bytes fail as trailing input, not a sibling. |
| `S068-04CD-SC-SUFFIX-01EE-OK` | `smsg-multiple-packets-auth-response-success.hex` | `AUTH_OK` success extension owns complete suffix; billing bytes preserve `4D 00`. |
| `S068-04CD-SC-SUFFIX-01EE-OK-WITH-SIBLING` | `smsg-multiple-packets-auth-response-success-with-sibling.hex` | Appended logout-complete-shaped bytes produce typed trailing error. |
| `S068-04CD-SC-NONSUFFIX-01EE-UNKNOWN` | `smsg-multiple-packets-auth-response-unknown-with-sibling.hex` | Unknown raw result is fixed one-byte response followed by logout-complete. |
| `S068-04CD-SC-SUFFIX-0067-ABSENT-KEY` | `smsg-multiple-packets-contact-list-absent-key.hex` | Contact list without module key; constructor rejects following sibling or nested marker. |
| `S068-04CD-SC-SUFFIX-0067-MODULE-KEY` | `smsg-multiple-packets-contact-list-module-key.hex` | Fixed 16-byte module key contains opcode-looking `4D 00` data. |
| `S068-04CD-SC-SUFFIX-0067-MODULE-KEY-WITH-SIBLING` | `smsg-multiple-packets-contact-list-module-key-with-sibling.hex` | Appended logout-complete-shaped bytes fail as trailing input, not a child. |
| `S068-04CD-SC-SUFFIX-0262-DISPEL-FAILED` | `smsg-multiple-packets-dispel-failed-remainder.hex` | Counted spell-ID remainder ends at body boundary; constructor rejects following sibling or nested marker. |
| `S068-04CD-SC-SUFFIX-00FD-TUTORIAL` | `smsg-multiple-packets-tutorial-remainder.hex` | Tutorial data preserves entire `11 4D 00` remainder; constructor rejects following sibling or nested sequence. |
| `S068-04CD-SC-SUFFIX-02E6-WARDEN` | `smsg-multiple-packets-warden-remainder.hex` | Warden opaque remainder retains `4D 00`; constructor rejects later sibling or nested sequence. |
| `S068-04CD-SC-TWO-MESSAGES` | `smsg-multiple-packets-two-messages.hex` | Movie followed by empty `SMSG_LOGOUT_COMPLETE`. |
| `S068-04CD-SC-NESTED` | `smsg-multiple-packets-nested.hex` | Movie followed by nested logout-complete. |
| `S068-04CD-SC-NESTED-EMPTY` | `smsg-multiple-packets-nested-empty.hex` | Two nested markers and an empty deepest sequence. |
| `S068-04CD-SC-NESTED-TRUNCATED-BODY` | `smsg-multiple-packets-nested-truncated-body.hex` | Nested movie truncation reports absolute body offset. |
| `S068-04CD-SC-WRONG-DIRECTION` | `smsg-multiple-packets-wrong-direction.hex` | Known C→S child rejected in S→C stream. |
| `S068-04CD-SC-UNKNOWN-CHILD` | `smsg-multiple-packets-unknown-child.hex` | Unknown child opcode rejected. |
| `S068-04CD-SC-KNOWN-UNIMPLEMENTED` | `smsg-multiple-packets-known-unimplemented.hex` | Known S→C unimplemented child rejected, never skipped. |
| `S068-04CD-SC-TRUNCATED-CALENDAR-COMMAND-RESULT` | `smsg-multiple-packets-implemented-unrouted.hex` | Truncated `SMSG_CALENDAR_COMMAND_RESULT` (`0x043D`) reaches owning calendar decoder and returns typed calendar error; no opaque fallback. |
| `S068-04CD-SC-TRUNCATED-OPCODE` | `smsg-multiple-packets-truncated-opcode.hex` | One-byte child opcode truncation. |
| `S068-04CD-SC-TRUNCATED-BODY` | `smsg-multiple-packets-truncated-body.hex` | Movie body truncation. |
| `S068-04CD-SC-CHECK-FOR-BOTS-AND-MOVIE` | `smsg-multiple-packets-check-for-bots-and-movie.hex` | SPEC-064 fixed 16-byte child followed by movie. |
| `S068-04CD-SC-NONSUFFIX-023B-EMPTY-WITH-LOGOUT` | `smsg-multiple-packets-mail-list-empty-with-logout-complete.hex` | Count-bounded empty mail-list result leaves following empty logout-complete as sibling. |
| `S068-04CD-SC-NONSUFFIX-003B-EMPTY-WITH-LOGOUT` | `smsg-multiple-packets-char-enum-empty-with-logout-complete.hex` | Count-bounded empty character enumeration leaves following empty logout-complete as sibling. |
| `S068-04CD-SC-NONSUFFIX-038B-REALM-SPLIT-WITH-LOGOUT` | `smsg-multiple-packets-realm-split-with-logout-complete.hex` | NUL-bounded realm-split date leaves following empty logout-complete as sibling. |
| `S068-04CD-SC-NONSUFFIX-01CF-QUERY-TIME-WITH-LOGOUT` | `smsg-multiple-packets-query-time-with-logout-complete.hex` | Fixed two-word query-time reply leaves following logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0216-CORPSE-MISSING-WITH-LOGOUT` | `smsg-multiple-packets-corpse-missing-with-logout-complete.hex` | Missing corpse selector consumes one byte and leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0216-CORPSE-FOUND-WITH-LOGOUT` | `smsg-multiple-packets-corpse-found-with-logout-complete.hex` | Found corpse selector consumes fixed 25-byte branch and leaves sibling. |
| `S068-04CD-SC-NONSUFFIX-005B-PAGE-TEXT-WITH-LOGOUT` | `smsg-multiple-packets-page-text-with-logout-complete.hex` | NUL-terminated page text and next-key word leave following sibling. |
| `S068-04CD-SC-NONSUFFIX-0051-NAME-DECLINED-WITH-LOGOUT` | `smsg-multiple-packets-name-declined-with-logout-complete.hex` | Five declined-name strings terminate before following sibling. |
| `S068-04CD-SC-NONSUFFIX-02C5-ITEM-NAME-WITH-LOGOUT` | `smsg-multiple-packets-item-name-with-logout-complete.hex` | Item name NUL and inventory word delimit present response. |
| `S068-04CD-SC-NONSUFFIX-0244-ITEM-TEXT-WITH-LOGOUT` | `smsg-multiple-packets-item-text-with-logout-complete.hex` | Item text NUL delimits present response before following sibling. |
| `S068-04CD-SC-NONSUFFIX-02C8-FAILURE-WITH-LOGOUT` | `smsg-multiple-packets-char-rename-failure-with-logout-complete.hex` | Fixed one-byte rename failure branch permits following logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-012A-INITIAL-SPELLS` | `smsg-multiple-packets-spellbook-initial-spells-with-logout.hex` | Two u16-counted arrays leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-041E-UNLEARN-LIST` | `smsg-multiple-packets-spellbook-unlearn-list-with-logout.hex` | Counted unlearned-spell list leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-03F4-INSPECT-TALENT` | `smsg-multiple-packets-spellbook-inspect-with-logout.hex` | Nested inspect-talent spec, glyph, and gear arrays leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-04C0-TALENTS-INFO` | `smsg-multiple-packets-spellbook-talents-info-with-logout.hex` | Counted player talent-info specs leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-00AE-READ-ITEM-OK` | `smsg-multiple-packets-read-item-ok-with-logout.hex` | Full-GUID read-item success leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-00AF-READ-ITEM-FAILED` | `smsg-multiple-packets-read-item-failed-with-logout.hex` | Full-GUID read-item failure leaves logout-complete sibling; native extra-selector anomaly does not add a body field. |
| `S068-04CD-SC-NONSUFFIX-00B0-ITEM-COOLDOWN` | `smsg-multiple-packets-item-cooldown-with-logout.hex` | Full GUID and spell ID leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0112-INVENTORY-FAILURE-OK` | `smsg-multiple-packets-inventory-failure-success-with-logout.hex` | Result-zero one-byte inventory failure leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0113-OPEN-CONTAINER` | `smsg-multiple-packets-open-container-with-logout.hex` | Full-GUID open-container body leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0137-EQUIPMENT-SET-SAVED` | `smsg-multiple-packets-equipment-set-saved-with-logout.hex` | Packed-GUID equipment-set acknowledgement leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0166-ITEM-PUSH-RESULT` | `smsg-multiple-packets-item-push-result-with-logout.hex` | Fixed 45-byte item-push record leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01A5-BUY-FAILED` | `smsg-multiple-packets-buy-failed-with-logout.hex` | Fixed native 13-byte vendor failure leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01EA-ITEM-TIME` | `smsg-multiple-packets-item-time-update-with-logout.hex` | Full-GUID duration update leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01EB-ENCHANT-TIME` | `smsg-multiple-packets-item-enchant-time-update-with-logout.hex` | Enchant duration update leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-04B2-REFUND-INFO` | `smsg-multiple-packets-refund-info-response-with-logout.hex` | Fixed refund-cost response leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-04B5-REFUND-FAILURE` | `smsg-multiple-packets-refund-result-failure-with-logout.hex` | Nonzero u32 refund result leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-04B5-REFUND-SUCCESS` | `smsg-multiple-packets-refund-result-success-with-logout.hex` | Zero refund result and full fixed tail leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-04BC-SET-LIST-EMPTY` | `smsg-multiple-packets-equipment-set-list-empty-with-logout.hex` | Zero-count equipment-set list leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-04BC-SET-LIST-RECORD` | `smsg-multiple-packets-equipment-set-list-record-with-logout.hex` | Counted packed equipment-set record leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-04D6-SET-USE-RESULT` | `smsg-multiple-packets-equipment-set-use-result-with-logout.hex` | Raw result byte leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-050B-SOCKET-GEMS-RESULT` | `smsg-multiple-packets-socket-gems-result-with-logout.hex` | Full GUID and four enchantment words leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-019F-LIST-INVENTORY-EMPTY` | `smsg-multiple-packets-vendor-list-empty-with-logout.hex` | Empty vendor inventory and required raw result octet leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-019F-LIST-INVENTORY-TWO-ITEMS` | `smsg-multiple-packets-vendor-list-two-items-with-logout.hex` | Two fixed inventory records leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01A1-SELL-ITEM` | `smsg-multiple-packets-sell-item-with-logout.hex` | Fixed sell response with raw result leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01A4-BUY-ITEM` | `smsg-multiple-packets-buy-item-with-logout.hex` | Fixed successful buy response leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01B1-TRAINER-LIST-EMPTY` | `smsg-multiple-packets-trainer-list-empty-with-logout.hex` | Empty trainer spell list and NUL greeting leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01B3-TRAINER-BUY-SUCCEEDED` | `smsg-multiple-packets-trainer-buy-succeeded-with-logout.hex` | GUID and spell ID leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01B4-TRAINER-BUY-FAILED` | `smsg-multiple-packets-trainer-buy-failed-with-logout.hex` | Full GUID and raw failure reason leave logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01B8-SHOW-BANK` | `smsg-multiple-packets-show-bank-with-logout.hex` | Full banker GUID leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-01BA-BUY-BANK-SLOT-RESULT` | `smsg-multiple-packets-buy-bank-slot-result-with-logout.hex` | Raw u32 result leaves logout-complete sibling. |
| `S068-04CD-SC-NONSUFFIX-0160-LOOT-ERROR` | `smsg-multiple-packets-loot-error-with-logout.hex` | Error-selected loot response consumes only its error byte before logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0160-LOOT-EMPTY-SUCCESS` | `smsg-multiple-packets-loot-empty-success-with-logout.hex` | Nonzero method with zero item count leaves logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0160-LOOT-TWO-ITEMS` | `smsg-multiple-packets-loot-two-items-with-logout.hex` | Two counted 22-byte records leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0161-LOOT-RELEASE` | `smsg-multiple-packets-loot-release-response-with-logout.hex` | Full GUID and raw result leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0162-LOOT-REMOVED` | `smsg-multiple-packets-loot-removed-with-logout.hex` | Raw slot byte leaves logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0163-LOOT-MONEY` | `smsg-multiple-packets-loot-money-notify-with-logout.hex` | Amount and raw flag byte leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0164-LOOT-ITEM-NOTIFY` | `smsg-multiple-packets-loot-item-notify-with-logout.hex` | NUL-terminated raw text leaves logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0165-LOOT-CLEAR-MONEY` | `smsg-multiple-packets-loot-clear-money-with-logout.hex` | Empty loot-clear child leaves logout sibling. |
| `S068-04CD-SC-NONSUFFIX-01FB-RANDOM-ROLL` | `smsg-multiple-packets-random-roll-server-with-logout.hex` | S→C `MSG_RANDOM_ROLL`'s three words and GUID leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-029E-LOOT-ALL-PASSED` | `smsg-multiple-packets-loot-all-passed-with-logout.hex` | Fixed full-GUID/four-word body leaves logout sibling. |
| `S068-04CD-SC-NONSUFFIX-029F-LOOT-ROLL-WON` | `smsg-multiple-packets-loot-roll-won-with-logout.hex` | Two GUIDs and raw result bytes leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-02A1-LOOT-START-ROLL` | `smsg-multiple-packets-loot-start-roll-with-logout.hex` | Native seven-word start-roll body leaves logout sibling. |
| `S068-04CD-SC-NONSUFFIX-02A2-LOOT-ROLL` | `smsg-multiple-packets-loot-roll-with-logout.hex` | Full GUIDs, words, and raw bytes leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-02A4-LOOT-MASTER-LIST` | `smsg-multiple-packets-loot-master-list-with-logout.hex` | Counted full-GUID list leaves logout sibling. |
| `S068-04CD-SC-NONSUFFIX-03F9-LOOT-LIST` | `smsg-multiple-packets-loot-list-with-logout.hex` | Full source and packed GUIDs leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-04FD-LOOT-SLOT-CHANGED` | `smsg-multiple-packets-loot-slot-changed-with-logout.hex` | Full GUID, slot, and five raw words leave logout sibling. |
| `S068-04CD-SC-NONSUFFIX-0120-TRADE-STATUS-BRANCHES` | `smsg-multiple-packets-trade-status-branches-with-logout.hex` | Seven known status selectors exercise no-tail, GUID, word, close-window, and raw-slot boundaries before logout sibling. |

Tests load these files as byte sources and exercise public
`SmsgMultiplePackets` construction, decode, access, encode, and prepared server
frame paths. A catalog-driven test counts 465 C→S and 609 S→C implemented
catalog directions (1,074 total, or 1,090 with 16 login pairs) and checks each
reaches a dispatch arm. Earlier prose counts of 476/616 lacked an exhaustive
manifest and are withdrawn as support totals. Current catalog count is six above the plan's 1,068-world-direction baseline:
SPEC-051 added `0x046F`, and SPEC-064 added five source-evidenced diagnostic
codecs plus shared item-parser route `0x039B`. These are catalog-status counts,
not universal coverage. No provisional runtime catalog row remains: 65 former
SPEC-064 `CatalogOnly` rows and SPEC-062 `0x0002` now have bounded
`ReviewedCatalogOnly` dispositions; three SPEC-064 handler/stub rows retain
separate reviewed dispositions. All remain codec-free, with no empty-body or
traffic-absence claim. Five candidates were reclassified from feature-dossier
evidence, four SPEC-059, five SPEC-066, ten SPEC-061, and sixteen SPEC-062 rows
received bounded final dispositions, and 68 stale fixture markers were
synchronized to existing `COVERAGE.md` dispositions. The fixture now has 288
runtime `ReviewedCatalogOnly` rows; its 1,310 rows include two additional
documentation-only reviewed candidates. Reopen any row if concrete body or
endpoint evidence appears. See [the catalog review](../../../docs/evidence/spec-068-catalog-review.md). The nested-child inventory includes SPEC-064 `SMSG_CHECK_FOR_BOTS`, `CMSG_BOT_DETECTED2`, and `CMSG_BOT_DETECTED`; SPEC-014
`SMSG_AUTH_CHALLENGE`, `SMSG_AUTH_RESPONSE`, and contextual `SMSG_ADDON_INFO`;
SPEC-015's twelve implemented replies, including count-bounded character
enumeration, NUL-bounded realm split, and result-conditioned services; SPEC-016's seven listed server liveness messages; SPEC-022 `SMSG_TRANSFER_PENDING`;
all thirteen admitted SPEC-030 S→C spell messages; all 31 admitted SPEC-031
S→C spell-state messages, including `SMSG_SPELL_COOLDOWN` and `SMSG_AURA_UPDATE_ALL`; all 21 admitted SPEC-032 S→C combat-log messages; all 16 SPEC-033 spellbook codec directions, including native-reviewed `0x012A` (codec provenance remains SPEC-070 provisional); SPEC-037 `SMSG_TRADE_STATUS` and `SMSG_TRADE_STATUS_EXTENDED`, all 12 admitted
SPEC-037 directions, and all nine SPEC-038 S→C auction messages; all 36 admitted SPEC-042 S→C directions are routed, including `MSG_RAID_READY_CHECK_CONFIRM`, `MSG_RAID_TARGET_UPDATE`, and `SMSG_CORPSE_NOT_IN_INSTANCE`; all 12 admitted SPEC-043 S→C directions, including `SMSG_CONTACT_LIST` and `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT`; all 16 admitted SPEC-044 S→C chat/emote directions; all 13 admitted SPEC-045 S→C channel/voice directions, including `SMSG_CHANNEL_NOTIFY`; all ten admitted SPEC-046 S→C guild directions, including the counted roster, guild event, event-log, and shared `MSG` response bodies; all four admitted SPEC-047 S→C guild-bank directions, including nested bank-list, log, money, and text layouts; all nine admitted SPEC-048 S→C petition/tabard directions, including counted petition lists/signatures, petition records, and shared `MSG` layouts; all 17 admitted SPEC-049 S→C pet/stable directions, all nine admitted SPEC-050 S→C progression/faction directions, all 21 admitted SPEC-051 S→C battleground/PvP directions, all 15 admitted SPEC-052 S→C arena/commentator directions, and all 17 admitted SPEC-053 S→C LFG/meetingstone directions, including contextual `SMSG_KICK_REASON`; all seven admitted SPEC-054 S→C achievement directions and its one C→S query; all six admitted SPEC-056 S→C client-settings directions; all 17 admitted SPEC-057 S→C presentation directions and its five C→S directions; and SPEC-058
`SMSG_WARDEN_DATA`; all ten admitted SPEC-059 support server directions; all three admitted SPEC-060 referral server directions; all eight admitted SPEC-061 dance/minigame server directions; both admitted SPEC-062 console server directions, all three admitted SPEC-066 redirection/control server directions, and all ten admitted SPEC-022 transfer server directions, all 23 ordinary SPEC-019 movement server directions and server-only `0x034A`; all thirteen SPEC-017 server-to-client query replies and all five SPEC-039 server-to-client mail directions; and
SPEC-034 `SMSG_ITEM_QUERY_MULTIPLE_RESPONSE`, `SMSG_READ_ITEM_OK`, `SMSG_READ_ITEM_FAILED`, `SMSG_ITEM_COOLDOWN`, `SMSG_INVENTORY_CHANGE_FAILURE`, `SMSG_OPEN_CONTAINER`, `SMSG_EQUIPMENT_SET_SAVED`, `SMSG_ITEM_PUSH_RESULT`, `SMSG_BUY_FAILED`, `SMSG_ITEM_TIME_UPDATE`, and `SMSG_ITEM_ENCHANT_TIME_UPDATE`, `SMSG_ITEM_REFUND_INFO_RESPONSE`, `SMSG_ITEM_REFUND_RESULT`, `SMSG_EQUIPMENT_SET_LIST`, `SMSG_EQUIPMENT_SET_USE_RESULT`, and `SMSG_SOCKET_GEMS_RESULT`; all 16 admitted SPEC-034 server directions, all eight admitted SPEC-035 server directions, all 14 admitted SPEC-036 server directions, both admitted SPEC-037 server directions, and all nine admitted SPEC-038 server directions and all 20 admitted SPEC-040 and all four newly routed SPEC-041 S→C directions are routed. SPEC-029's seven server death/resurrection messages; SPEC-041 `SMSG_PLAYERBINDERROR`; SPEC-013 adds typed
`SMSG_COMPRESSED_UPDATE_OBJECT`, `SMSG_COMPRESSED_MOVES`, and
`SMSG_MULTIPLE_MOVES` composition routes with exact prepared-body output and
one-layer mini-child dispatch. Public top-level dispatch additionally routes
SPEC-014 `CMSG_AUTH_SESSION`,
ten SPEC-015 C→S character messages, seven SPEC-016 C→S liveness messages,
five SPEC-029 C→S death/resurrection messages, seven SPEC-030 C→S spell messages, all eight admitted SPEC-031 C→S spell-state messages, seven admitted SPEC-033 C→S spellbook messages, SPEC-034 `CMSG_USE_ITEM`, `CMSG_OPEN_ITEM`, `CMSG_READ_ITEM`, ground/bag item movement, all 21 admitted SPEC-034 C→S item directions, all 13 admitted SPEC-035 C→S vendor/bank/trainer directions, all nine admitted SPEC-036 C→S loot directions, all ten admitted SPEC-037 C→S trade directions, and all six admitted SPEC-038 C→S auction directions, all 14 admitted SPEC-040 C→S quest directions, both admitted SPEC-041 C→S gossip requests, all 25 admitted SPEC-042 C→S group/raid requests, all 12 admitted SPEC-043 C→S social requests, all 27 admitted SPEC-045 C→S channel/voice requests, all 21 admitted SPEC-046 C→S guild requests, all 11 admitted SPEC-047 C→S guild-bank requests, all ten admitted SPEC-048 C→S petition/tabard requests and all 16 admitted SPEC-049 C→S pet/stable requests, all three admitted SPEC-050 C→S faction requests, all 17 admitted SPEC-051 C→S battleground/PvP requests, all 17 admitted SPEC-052 C→S arena/commentator requests, all ten admitted SPEC-053 C→S LFG/meetingstone requests, the one admitted SPEC-054 C→S achievement query, all 13 admitted SPEC-056 C→S client-settings requests, all five admitted SPEC-057 C→S presentation requests, SPEC-058 `CMSG_WARDEN_DATA`, all 11 admitted SPEC-059 support client directions, both admitted SPEC-060 referral client directions, all five admitted SPEC-061 dance/minigame client directions, both admitted SPEC-065 legacy-service client directions, all three admitted SPEC-066 redirection/control client directions, and all seven admitted SPEC-022 transfer client directions and all 23 ordinary SPEC-019 movement client directions, thirteen SPEC-017 C→S query messages, nine SPEC-039 C→S mail messages, plus
`0x04CD`; it rejects catalogued implemented but unrouted opcodes explicitly.
A catalog-driven regression now asserts every `CodecStatus::Implemented` direction reaches a dispatch arm rather than `CodecNotRouted`. The manifest now reconciles 1,074 current preliminary world directions plus 16 login directions; this is not universal coverage. No provisional runtime catalog row remains; all former candidates have bounded `ReviewedCatalogOnly` dispositions. The 403-slot gtker gap crosswalk is row-checked but does not prove native membership. Route-arm presence alone does not prove independent fixture coverage. A synthetic 131,072-wrapper regression exercises iterative construction, encoding, decoding, sequence access, equality, cloning, and drop without a giant checked-in fixture.
