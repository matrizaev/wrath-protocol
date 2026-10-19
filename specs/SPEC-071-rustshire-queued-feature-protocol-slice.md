# SPEC-071 — Rustshire queued-feature protocol slice

**Status:** Unimplemented; user-approved out-of-order provisional slice.
**Canonical ownership:** Existing feature specs retain ownership of every
opcode. SPEC-071 covers the complete audited protocol-message union required by
queued Rustshire SPEC-096–117; it does not complete or transfer any canonical
owner.

**Requested order exception:** SPEC-036 is implemented and archived. Implement
SPEC-071 next, before SPEC-037 begins; numeric work resumes at SPEC-037 after
this bounded out-of-order slice. This schedule does not authorize reverting,
rewriting, or modifying the completed SPEC-036 implementation.

**Coverage target:** Every message identified as required by the local Rustshire
queued specs and both starter-protocol audit documents, including conditional
rows that require source-binding/applicability resolution. Reuse typed codecs
already present; implement remaining required rows provisionally under their
canonical owners. This covers protocol dependencies, not Rustshire gameplay,
persistence, session wiring, or client acceptance.

## Goal

Make the protocol layer usable by the full queued Rustshire starter progression,
RS-096 through RS-117, without Rustshire-owned packet layouts, opcodes, provider
fallbacks, or codec copies. The scope includes all concrete gaps in
`.upstream/rustshire/.codex/starter-protocol-message-coverage.md` and
`.upstream/rustshire/.codex/starter-protocol-spec-dependencies.md`, plus reuse of
the already-present message families those reports identify.

A provisional codec gives a pinned consumer a typed body API. It does not claim
native-confirmed behavior, complete build-12340 compatibility, canonical owner
completion, or coverage closure. SPEC-071 does not change Rustshire's own
promotion order.

## Scope and complete queued-spec crosswalk

The table below maps each queued Rustshire feature to the full message coverage
owned by its dependencies. “Reuse” means use the existing public codec unchanged;
“SPEC-071 rows” are listed in full in the following tables. All cited owner
specs remain canonical owners.

| Rustshire spec | Required protocol coverage under this slice |
| --- | --- |
| **096 — Trainers/spell progression** | Reuse SPEC-035 trainer list/buy/result codecs; SPEC-033 spellbook and learning updates; SPEC-034 inventory/object representations; SPEC-050 reputation price inputs. Include shared action-bar messages from SPEC-056. |
| **097 — Class spell resources** | Reuse SPEC-025/026 object fields, SPEC-030 cast/start/go, SPEC-031 power/cooldown/state, and rune bodies. No unique missing resource codec. |
| **098 — Static gossip** | Reuse gossip hello/complete, NPC-text query, SPEC-035 trainer, SPEC-040 quest and SPEC-034 vendor codecs. Implement gossip selection/menu/NPC-text-response/POI rows below; resolve `SMSG_NPC_WONT_TALK` applicability. |
| **099 — Death/resurrection** | Reuse SPEC-029 death/corpse/resurrection, SPEC-022 transfer/bind, movement/object and SPEC-031 sickness state. Implement release-spirit request; reuse gossip rows for healer interaction; resolve bind-error applicability. |
| **100 — Inns/rest/hearthstone** | Reuse SPEC-022 bind/transfer, SPEC-034 item-use/cooldown and SPEC-025/026 rest/XP fields. Implement stand-state request/update; resolve bind-error applicability. |
| **101 — Skills/proficiencies** | Reuse SPEC-033 proficiency/learning and SPEC-025/026 skill fields. No unique missing skill codec. |
| **102 — Reputation/faction gameplay** | Reuse SPEC-070 SPEC-050 reputation/XP codecs and SPEC-035 vendor/trainer codecs. No unique new reputation codec. |
| **103 — Effective combat stats** | Reuse SPEC-025/026 object fields and SPEC-031 state fields. No unique stat codec. |
| **104 — Attack/spell/heal resolution** | Reuse SPEC-028/030/031/032 combat, cast, state and movement codecs. Include shared action-bar and sheathed-state rows below. |
| **105 — Aura/control/class state** | Reuse SPEC-025/026/028/030/031/033 and pet-cast bodies. Implement player action-bar rows and required controlled-unit pet command/spell-bar rows below. |
| **106 — Procs/threat/lifecycle** | Reuse SPEC-028/030/031/032/025/026 combat, threat, aura, cast and object codecs. No unique missing proc/threat codec. |
| **107 — Stealth/invisibility/detection** | Reuse scoped object create/destroy/field, aura, target and movement codecs. No unique missing codec. |
| **108 — Environmental combat** | Reuse fall/swim/movement, environmental damage, mirror timer, object and durability codecs. No unique missing codec. |
| **109 — Starter pets/totems** | Reuse pet casting, pet-cast failure, totem creation/destruction, object, movement, combat and state codecs. Implement pet identity/name, command, bar, mode, autocast, refresh, feedback and incremental learning rows below; resolve conditional pet rows. |
| **110 — Item use/consumables/binding** | Reuse SPEC-034 item use/open/read/wrap/timer/cooldown/container codecs and SPEC-031/030 cast/state codecs. Implement stand-state rows; resolve read-failure applicability. |
| **111 — Enhancements/secondary stats** | Reuse SPEC-034 socket request/result and enchant timers, plus object/stat/effect/log codecs. No new socket codec if current SPEC-034 implementation is available. |
| **112 — Containers/ammunition** | Reuse SPEC-034 container, ground-item and ammunition codecs plus SPEC-030 projectile/ammo records. No unique missing container codec. |
| **113 — Heirlooms/equipment sets** | Reuse SPEC-034 equipment-set list/save/saved/use/result codecs and scaling/XP projections. Implement equipment-set deletion. |
| **114 — Quest items/loot/gameobjects** | Reuse SPEC-036 item-loot and ordinary money-loot codecs, SPEC-034 item/container, SPEC-027 gameobject and existing SPEC-040 quest/gossip codecs. Implement the additional quest feedback, item-progress and status rows below. |
| **115 — Quest conditions/chains/events** | Reuse SPEC-040 quest and SPEC-050 reputation/XP codecs. Implement the remaining quest timer/log/POI/history/status rows and exploration-XP notification below; resolve conditional quest-launch/failure rows. |
| **116 — Required starter scripts** | Reuse all earlier families. Implement required creature speech and one-shot emote rows below. Resolve player input, sound/music and cinematic rows against the actual starter source-binding inventory; add any newly found admitted message by amendment before claiming completion. |
| **117 — Full starter acceptance** | Union of RS-096–116, all required SPEC-071 rows, and source-inventory resolutions. No additional “starter complete” opcode. |
| **AI-07 — Autonomous bot leveling** | Reuse existing movement/object/combat/XP/item representations. Audit found no unique wire codec requirement; this independent track adds no selected message. |

SPEC-090 reputation rows and the direct-use manifest delivered under SPEC-070
are reused unchanged. The required reusable family inventory is the audit's
BASE, OBJ, MOVE, CAST, STATE, RUNE, COMBAT, DEATH, TRANSFER, ENV, REP/XP, BOOK,
INV, VENDOR, LOOT, QUEST and QUERY/GO set. In particular, reuse SPEC-070's
quest, gossip-open/close, reputation, progression and account-settings codecs;
SPEC-035's trainer bodies; the completed SPEC-034 item bodies; and SPEC-036 loot
bodies present in the current working tree. Do not count a catalog entry,
provisional status, or message name alone as a usable codec: verify public typed
API availability and applicable evidence before consumer adoption.

## SPEC-071 message rows

Every row below is part of the scope. Rows marked **conditional** cannot be
silently dropped: resolve the actual Rustshire source binding and native
applicability; implement an admitted required message, or record the evidence-
closed nonblocking disposition required by `CONTRACT.md`. An unresolved
conditional row blocks SPEC-071 completion. The implementation may not invent
an application limit or copy gameplay policy into native wire validity.

### Gossip and NPC dialogue — canonical owner SPEC-041

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x017C` | `CMSG_GOSSIP_SELECT_OPTION` | C→S | Required |
| `0x017D` | `SMSG_GOSSIP_MESSAGE` | S→C | Required |
| `0x0180` | `SMSG_NPC_TEXT_UPDATE` | S→C | Required |
| `0x0224` | `SMSG_GOSSIP_POI` | S→C | Required |
| `0x0181` | `SMSG_NPC_WONT_TALK` | S→C | Conditional; resolve native applicability/layout |

Reuse `CMSG_GOSSIP_HELLO` (`0x017B`), `SMSG_GOSSIP_COMPLETE` (`0x017E`) and
SPEC-017 `CMSG_NPC_TEXT_QUERY` (`0x017F`).

### Release, stand state, and binding — canonical owners SPEC-056 / SPEC-043 / SPEC-041

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x015A` | `CMSG_REPOP_REQUEST` | C→S | Required |
| `0x0101` | `CMSG_STANDSTATECHANGE` | C→S | Required |
| `0x029D` | `SMSG_STANDSTATE_UPDATE` | S→C | Required |
| `0x01B6` | `SMSG_PLAYERBINDERROR` | S→C | Conditional; resolve native applicability/layout |

Reuse existing SPEC-029 death/resurrection, SPEC-022 transfer/bind, and gossip
codecs. `SMSG_PLAYERBOUND`, `SMSG_BINDPOINTUPDATE`, healer activation and related
bodies remain reused from their existing owners.

### Item and equipment services — canonical owner SPEC-034, deletion SPEC-056

These messages are required dependencies. Reuse already-present SPEC-034 bodies;
implement any absent row through this provisional slice without changing its
canonical owner.

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x00AB` | `CMSG_USE_ITEM` | C→S | Required; reuse SPEC-034 |
| `0x00AC` | `CMSG_OPEN_ITEM` | C→S | Required; reuse SPEC-034 |
| `0x00AD` | `CMSG_READ_ITEM` | C→S | Conditional readable-item flow; reuse SPEC-034 |
| `0x00AE` | `SMSG_READ_ITEM_OK` | S→C | Conditional readable-item flow; reuse SPEC-034 |
| `0x00AF` | `SMSG_READ_ITEM_FAILED` | S→C | Conditional; resolve known native/source discrepancy |
| `0x00B0` | `SMSG_ITEM_COOLDOWN` | S→C | Required; reuse SPEC-034 |
| `0x0113` | `SMSG_OPEN_CONTAINER` | S→C | Required; reuse SPEC-034 |
| `0x0137` | `SMSG_EQUIPMENT_SET_SAVED` | S→C | Required; reuse SPEC-034 |
| `0x013E` | `CMSG_DELETEEQUIPMENT_SET` | C→S | Required; implement if not otherwise delivered |
| `0x01D3` | `CMSG_WRAP_ITEM` | C→S | Required; reuse SPEC-034 |
| `0x01EA` | `SMSG_ITEM_TIME_UPDATE` | S→C | Required; reuse SPEC-034 |
| `0x01EB` | `SMSG_ITEM_ENCHANT_TIME_UPDATE` | S→C | Required; reuse SPEC-034 |
| `0x0268` | `CMSG_SET_AMMO` | C→S | Required; reuse SPEC-034 |
| `0x0347` | `CMSG_SOCKET_GEMS` | C→S | Required; reuse SPEC-034 |
| `0x04BC` | `SMSG_EQUIPMENT_SET_LIST` | S→C | Required; reuse SPEC-034 |
| `0x04BD` | `CMSG_EQUIPMENT_SET_SAVE` | C→S | Required; reuse SPEC-034 |
| `0x04D5` | `CMSG_EQUIPMENT_SET_USE` | C→S | Required; reuse SPEC-034 |
| `0x04D6` | `SMSG_EQUIPMENT_SET_USE_RESULT` | S→C | Required; reuse SPEC-034 |
| `0x050B` | `SMSG_SOCKET_GEMS_RESULT` | S→C | Required; reuse SPEC-034 |

### Pet and controlled-unit operations — canonical owner SPEC-049

Existing pet-cast and totem bodies are reused: `CMSG_PET_CAST_SPELL`
(`0x01F0`), `SMSG_PET_CAST_FAILED` (`0x0138`), `SMSG_TOTEM_CREATED`
(`0x0413`), and `CMSG_TOTEM_DESTROYED` (`0x0414`). The following additional
rows are required or conditional as noted.

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x0052` | `CMSG_PET_NAME_QUERY` | C→S | Required |
| `0x0053` | `SMSG_PET_NAME_QUERY_RESPONSE` | S→C | Required |
| `0x0174` | `CMSG_PET_SET_ACTION` | C→S | Required |
| `0x0175` | `CMSG_PET_ACTION` | C→S | Required |
| `0x0176` | `CMSG_PET_ABANDON` | C→S | Required |
| `0x0177` | `CMSG_PET_RENAME` | C→S | Conditional; only source-permitted naming flow |
| `0x0178` | `SMSG_PET_NAME_INVALID` | S→C | Conditional; only source-permitted naming flow |
| `0x0179` | `SMSG_PET_SPELLS` | S→C | Required |
| `0x017A` | `SMSG_PET_MODE` | S→C | Required |
| `0x026B` | `CMSG_PET_CANCEL_AURA` | C→S | Required where source permits pet aura cancellation |
| `0x0279` | `CMSG_REQUEST_PET_INFO` | C→S | Required |
| `0x02AF` | `SMSG_PET_BROKEN` | S→C | Conditional; resolve actual starter flow |
| `0x02C6` | `SMSG_PET_ACTION_FEEDBACK` | S→C | Required |
| `0x02EA` | `CMSG_PET_STOP_ATTACK` | C→S | Required |
| `0x02F3` | `CMSG_PET_SPELL_AUTOCAST` | C→S | Required |
| `0x0324` | `SMSG_PET_ACTION_SOUND` | S→C | Conditional; resolve actual starter flow |
| `0x0325` | `SMSG_PET_DISMISS_SOUND` | S→C | Conditional; resolve actual starter flow |
| `0x0475` | `SMSG_PET_RENAMEABLE` | S→C | Conditional; only source-permitted naming flow |
| `0x0499` | `SMSG_PET_LEARNED_SPELL` | S→C | Required |
| `0x049A` | `SMSG_PET_UNLEARNED_SPELL` | S→C | Required |
| `0x04AA` | `SMSG_PET_GUIDS` | S→C | Conditional; resolve source ownership/refresh use |

Do not apply Hunter-only naming, stables, taming, or pet-talent behavior to
starter demons/totems. Conditional pet rows require the SPEC-116 source inventory
and native-applicability review; valid rows cannot be silently excluded because
a particular application handler is unfinished.

### Quest extensions and ordinary money loot — canonical owners SPEC-040 / SPEC-036

Reuse existing SPEC-040 query/template/dialog/progress codecs, quest-log removal,
SPEC-027 object-use/area-trigger codecs, and SPEC-036 loot codecs. The ordinary
money-loot exchange is part of the required set and is reused from SPEC-036:
`CMSG_LOOT_MONEY` (`0x015E`), `SMSG_LOOT_MONEY_NOTIFY` (`0x0163`), and
`SMSG_LOOT_CLEAR_MONEY` (`0x0165`). Implement the following additional quest
rows unless already delivered by the canonical owner.

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x018B` | `SMSG_QUESTGIVER_REQUEST_ITEMS` | S→C | Required |
| `0x018F` | `SMSG_QUESTGIVER_QUEST_INVALID` | S→C | Required |
| `0x0190` | `CMSG_QUESTGIVER_CANCEL` | C→S | Required |
| `0x0192` | `SMSG_QUESTGIVER_QUEST_FAILED` | S→C | Required |
| `0x0193` | `CMSG_QUESTLOG_SWAP_QUEST` | C→S | Required |
| `0x0195` | `SMSG_QUESTLOG_FULL` | S→C | Required |
| `0x0196` | `SMSG_QUESTUPDATE_FAILED` | S→C | Conditional; resolve admitted native flow |
| `0x0197` | `SMSG_QUESTUPDATE_FAILEDTIMER` | S→C | Required |
| `0x019A` | `SMSG_QUESTUPDATE_ADD_ITEM` | S→C | Required; verify native empty/body contract |
| `0x01E3` | `CMSG_QUEST_POI_QUERY` | C→S | Required |
| `0x01E4` | `SMSG_QUEST_POI_QUERY_RESPONSE` | S→C | Required |
| `0x021E` | `SMSG_QUEST_FORCE_REMOVE` | S→C | Conditional; resolve admitted native flow |
| `0x0417` | `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` | C→S | Required |
| `0x0418` | `SMSG_QUESTGIVER_STATUS_MULTIPLE` | S→C | Required |
| `0x0489` | `CMSG_START_QUEST` | C→S | Conditional; only if native source flow uses it |
| `0x0187` | `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` | C→S | Conditional; only if native source flow uses it |
| `0x0500` | `CMSG_QUERY_QUESTS_COMPLETED` | C→S | Required |
| `0x0501` | `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` | S→C | Required |

`SMSG_QUESTUPDATE_ADD_ITEM` must follow reviewed native evidence; AzerothCore's
empty notification is not grounds to invent an item/count payload. Objective
counts remain application state, not inferred from an unreviewed packet name.
Conditional failures/launches must be resolved against actual starter flows,
not adopted from handler availability alone.

### Shared action-bar, exploration, and settings rows — canonical owners SPEC-050 / SPEC-056

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x0128` | `CMSG_SET_ACTION_BUTTON` | C→S | Required for player action-bar behavior |
| `0x0129` | `SMSG_ACTION_BUTTONS` | S→C | Required for player action-bar projection |
| `0x02BF` | `CMSG_SET_ACTIONBAR_TOGGLES` | C→S | Required for action-bar settings when native flow applies |
| `0x01E0` | `CMSG_SET_SHEATHED` / `CMSG_SETSHEATHED` | C→S | Required ordinary weapon-state request |
| `0x01F4` | `CMSG_ZONEUPDATE` | C→S | Conditional; admit only if native flow is established |
| `0x01F8` | `SMSG_EXPLORATION_EXPERIENCE` | S→C | Required for RS-115/117 discovery XP |
| `0x00FE` | `CMSG_TUTORIAL_FLAG` | C→S | Conditional starter-settings acceptance |
| `0x00FF` | `CMSG_TUTORIAL_CLEAR` | C→S | Conditional starter-settings acceptance |
| `0x0100` | `CMSG_TUTORIAL_RESET` | C→S | Conditional starter-settings acceptance |

Reuse existing `SMSG_TUTORIAL_FLAGS` and account-data bodies; account-data blobs
do not substitute for player or pet action-button messages. Resolve every
conditional settings row against the unmodified client acceptance flows.

### Scripted speech, emotes, sound, and cinematics — canonical owners SPEC-044 / SPEC-057

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x0096` | `SMSG_MESSAGECHAT` | S→C | Required for admitted creature speech |
| `0x0103` | `SMSG_EMOTE` | S→C | Required for one-shot creature emotes |
| `0x0095` | `CMSG_MESSAGECHAT` | C→S | Conditional; only actual scripted textual input |
| `0x0102` | `CMSG_EMOTE` | C→S | Conditional; only actual starter script input |
| `0x0104` | `CMSG_TEXT_EMOTE` | C→S | Conditional; only actual starter script input |
| `0x0105` | `SMSG_TEXT_EMOTE` | S→C | Conditional; only actual starter script result |
| `0x0277` | `SMSG_PLAY_MUSIC` | S→C | Conditional; only if required source bindings use it |
| `0x02D2` | `SMSG_PLAY_SOUND` | S→C | Conditional; only if required source bindings use it |
| `0x00F9` | `CMSG_OPENING_CINEMATIC` | C→S | Conditional; resolve actual client-creation flow |
| `0x00FA` | `SMSG_TRIGGER_CINEMATIC` | S→C | Conditional; only if required source bindings use it |
| `0x00FB` | `CMSG_NEXT_CINEMATIC_CAMERA` | C→S | Conditional; only if required native cinematic flow uses it |
| `0x00FC` | `CMSG_COMPLETE_CINEMATIC` | C→S | Conditional; only if required native cinematic flow uses it |

Reuse existing object-sound and movie codecs. Do not treat those as substitutes
for a distinct native sound/music/cinematic exchange. Do not infer that a
conditional message is required solely from its catalog name.

## Conditional-row closure and source inventory

The SPEC-116 inventory of actual starter quest/class/script bindings is a hard
input to this slice. Before SPEC-071 completion, every conditional row above
must end in one of these explicit states:

1. A reviewed native build-12340 wire message/direction required by a binding;
   implement its typed codec under its canonical owner as part of SPEC-071.
2. A reviewed native build-12340 message not used by any required queued
   binding; retain an evidence-backed nonblocking disposition where contract
   permits. Do not call it a codec or infer universal nonexistence.
3. A materially unresolved applicability/layout/direction; this blocks the
   affected row and SPEC-071 completion. Do not silently label it optional.

Any additional message discovered by the actual source-binding inventory is
added to SPEC-071 before implementation of that row and to the canonical owner
coverage record. No “complete starter” claim is allowed while an admitted
required exchange remains absent.

## Architecture integration

Follow `docs/architecture.md`, `docs/bootstrap.md`, and the shared
[`CONTRACT.md`](CONTRACT.md). Add no `rustshire` module. Place every codec under
its existing canonical `world::messages` owner, reuse shared `codec` and wire
types, and keep payloads separate from framing, crypto, sessions, runtime and
application conversion. Do not create feature-local readers/writers, a second
message dispatcher, generated source, a production oracle dependency, or new
third-party dependencies.

Each codec documents evidenced lengths, counts, and nested boundaries. Check
count/length feasibility and checked arithmetic before allocating or iterating;
use fallible reservation. Complete body decoders reject trailing bytes and return
typed errors. Preserve unknown wire values/bits where required. No application
menu, quest, pet, action-bar, or output limit becomes a native validity rule.
Prepare fallible validation and size/capacity checks before committing output or
coupled state. Document failure effects. Stateful header crypto is outside these
payload codecs.

## Provisional wire contract and evidence policy

Use message candidates in the canonical owner specs and `WIRE-TYPES.md` only as
research inputs. Before coding each row, freeze a reviewed field table with
opcode, direction, body boundary, field widths/order, signedness, raw values,
selectors, conditional branches, count/length formulas, nested boundaries,
EOF/trailing behavior and error mapping. Candidate layouts in references are
not contracts; do not guess absent fields or booleans from names.

For each selected row and admitted direction:

1. Review reusable `.upstream/native-12340/` evidence first. Native evidence is
   highest priority. Record exact client functions/instructions and what they
   directly prove; a symbol, opcode literal, registration, or unreviewed cache
   locator is not wire proof. Preserve cache artifacts and reproducible
   extraction details if new disassembly is required.
2. Where native evidence is silent, use matching exercised AzerothCore packet
   readers/writers and helpers. Use wow_messages only where AzerothCore lacks a
   complete applicable layout. Record exact source revisions/functions, source
   gaps, comparison findings and selected contract. Native observations control
   over either source.
3. Inspect `KNOWN-ORACLE-BUGS.md` and include all applicable named regressions.
   A complete selected-source shape is required. Material unresolved layout,
   selector, direction or native-applicability questions block the affected row.
4. Hand-author independent exact-byte fixtures from the frozen contract.
   Synthetic fixtures do not prove native behavior and are not captures.
5. Mark newly delivered rows `provisional / single-source` until canonical
   owner review promotes them. Do not claim two-source agreement, native
   confirmation where only a locator exists, or full build-12340 compatibility.

The provisional exception applies only to the rows enumerated in this SPEC-071
revision. It changes scheduling and evidence maturity only; it does not relax
wire safety, bounds, architecture, independent fixture, lint, or test
requirements. Rustshire must pin the exact preview revision before adoption.

## Acceptance tests and completion

- Provide public, direction-specific body codecs for every admitted required row
  absent from the reusable baseline. Rows already supplied by canonical owners
  remain unchanged and are tested through their production public APIs.
- Add independently hand-authored exact-byte read/write fixtures and size
  agreement for every new body and every evidenced conditional/nested layout.
- Exercise zero, maximum feasible and infeasible counts; every truncation point
  of representative fixed/conditional/nested bodies; malformed selectors;
  string terminators/lengths; trailing bytes; unknown values/bits; and checked
  overflow. Add structured and arbitrary-input tests for decoder surfaces.
- Exercise stateful codec operations where applicable; verify failure leaves
  documented reader/writer/output/state progress. Do not imply retry safety after
  irreversible crypto advancement.
- Update every affected canonical owner dossier and the opcode/coverage
  inventory with exact fixture IDs, evidence maturity and row disposition.
  SPEC-071 does not mark canonical owner specs complete or globally promote
  provisional codecs.
- Record all Rustshire RS-096–117 rows in a completion matrix, including reused
  baseline, newly delivered codecs, conditional resolutions and any additional
  SPEC-116 discoveries. RS-117 cannot pass while a required exchange is
  unresolved or unsupported.
- Add arbitrary-input tests now; no fuzz assurance is claimed without approved
  targets and a reproducible smoke run.
- Run focused message tests, `cargo test --test architecture` for structural
  changes, and `make check`. Report unavailable gates separately. Consumer
  migration and real-client journey results remain Rustshire-owned.

## Planning sources and revision record

The Rustshire checkout was observed at HEAD
`3a6280a26e46910f5331be5c1cc009f49dd4a868` with a dirty working tree. Its queued
specs are consumer requirements, not protocol evidence. The message-coverage
audit and cumulative dependency audit in `.upstream/rustshire/.codex/` define the
initial packet union; both explicitly leave source-binding-dependent rows open.

Pinned wire-source candidates referenced by the current canonical specs:

- wow_messages / matrizaev fork: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native target: unmodified WoW 3.3.5a build 12340; review cached image identity
  and artifacts before use. Cache locators alone are not reviewed evidence.

No message-level source review is claimed by this planning spec. Record exact
revisions, functions, findings, independent fixture IDs and evidence gaps during
implementation. Existing audit status reflects its stated baseline; current
working-tree codec availability must be checked against public exports and
canonical owner evidence before deciding a row is reuse versus new delivery.
