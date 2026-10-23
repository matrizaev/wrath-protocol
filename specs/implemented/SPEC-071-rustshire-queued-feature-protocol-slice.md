# SPEC-071 — Rustshire queued-feature protocol slice

**Status:** Implemented as bounded out-of-order slice. All 64 retained codec-work rows are delivered, with three SPEC-034 reuses and two reviewed catalog-only dispositions. Four quest rows (`0x0187`, `0x0190`, `0x0193`, `0x019A`) were explicitly deferred—not declared absent—and assigned to canonical SPEC-040. SPEC-040 has since resolved them as reviewed catalog-only/nonblocking dispositions; see its [final evidence dossier](../../docs/evidence/spec-040-review.md). User approved a bounded source-consensus exception for `0x018B`, `0x018D`, `0x018F`, and `0x0192`: pinned wowdecomp body layouts agree with matching AzerothCore 3.3.5 writers, so existing codecs are accepted despite native table routing those registered opcodes to no-read returns and assigning readers to adjacent slots. This accepts body layouts, not native opcode/body association or absence. Native-driven corrections for `0x02C6` and reused `0x0191` remain implemented. Exhaustive per-row trace, exact opcode census, full Rustshire binding inventory, `0x0205` coverage reconciliation, and capture/client/fuzz assurance are outside this slice; no complete native-compatibility claim. Canonical-owner completion remains separate. See [SPEC-071 evidence ledger](../../docs/evidence/spec-071-source-binding-map.md#spec-071-native-trace-completion-checkpoint). Runtime `CodecStatus` reports codec availability only. Eight SPEC-044/SPEC-049 owner-backlog rows remain outside retained scope. User-approved out-of-order slice.
**Canonical ownership:** Existing feature specs retain ownership of every
opcode. SPEC-071 covers protocol messages established as required by queued
Rustshire SPEC-096–117 and the current audits; it does not complete or transfer
any canonical owner.

**Historical requested order:** SPEC-036 was implemented and archived, then
SPEC-071 ran before SPEC-037. Numeric work resumed at SPEC-037 after this bounded
out-of-order slice; SPEC-037 through SPEC-040 are now complete and current
numeric work resumes at SPEC-042. This archive records the earlier SPEC-071
slice; final SPEC-041 dispositions supersede its gossip/NPC-dialog rows. This
schedule does not authorize reverting, rewriting, or modifying the completed
SPEC-036 implementation.

**Coverage target:** Deliver codecs for audit-named rows except the four
user-deferred quest rows and two reviewed catalog-only dispositions. General
evidence priority remains native > wowdecomp > AzerothCore > wow_messages.
User approved one bounded exception: for `0x018B`, `0x018D`, `0x018F`, and
`0x0192`, accept body layouts where pinned wowdecomp and matching AzerothCore
3.3.5 writers agree, while recording native opcode/body-routing discrepancies
without claiming native association or absence. This exception does not alter
evidence priority for other work. Exhaustive native-row tracing, catalog census,
and full compatibility audit are outside this slice. The four deferrals were not absence findings in this slice; canonical SPEC-040
later resolved them as reviewed catalog-only/nonblocking for build 12340 without
claiming universal absence. This covers protocol dependencies, not Rustshire gameplay, persistence, session
wiring, or client acceptance.

## Goal

Provide protocol codecs for retained message rows named by the queued Rustshire
progression audits, RS-096 through RS-117, without Rustshire-owned packet
layouts, opcodes, provider fallbacks, or codec copies. Audit-named rows remain
required regardless of source binding unless review confirms absence after
native disassembly, pinned wowdecomp, AzerothCore (including opcode catalogs),
and wow_messages review in priority order, or an explicit bounded scope
amendment is approved. This amendment defers `0x0187`, `0x0190`, `0x0193`, and
`0x019A` from SPEC-071 only; it does not claim those opcodes absent from build
12340 or remove canonical SPEC-040 ownership. Unknown additional messages not
named by the current audits are outside this slice and require later scope
amendment.

Public APIs and tests are delivered for every retained codec-work row.
Native disassembly establishes direction where traced; the four quest rows above
use the explicit bounded source-consensus exception for body layouts. The
remaining native trace/census gaps are recorded but outside this slice's closure
criteria. `CodecStatus` reports API availability only; source findings stay in
documentation, not runtime metadata. No capture, EOF, full build-12340
compatibility, canonical-owner completion, or Rustshire acceptance claim follows.
SPEC-071 does not change Rustshire's own promotion order.

## Scope and complete queued-spec crosswalk

The table below maps each queued Rustshire feature to the full message coverage
owned by its dependencies. “Reuse” means use the existing public codec unchanged;
“SPEC-071 rows” are listed in full in the following tables. All cited owner
specs remain canonical owners.

| Rustshire spec | Required protocol coverage under this slice |
| --- | --- |
| **096 — Trainers/spell progression** | Reuse SPEC-035 trainer list/buy/result codecs; SPEC-033 spellbook and learning updates; SPEC-034 inventory/object representations; SPEC-050 reputation price inputs. Include shared action-bar messages from SPEC-056. |
| **097 — Class spell resources** | Reuse SPEC-025/026 object fields, SPEC-030 cast/start/go, SPEC-031 power/cooldown/state, and rune bodies. No unique missing resource codec. |
| **098 — Static gossip** | Reuse gossip hello/complete, NPC-text query, SPEC-035 trainer, SPEC-040 quest and SPEC-034 vendor codecs. Implement gossip selection/menu/NPC-text-response/POI and audit-named `SMSG_NPC_WONT_TALK` rows below. |
| **099 — Death/resurrection** | Reuse SPEC-029 death/corpse/resurrection, SPEC-022 transfer/bind, movement/object and SPEC-031 sickness state. Implement release-spirit request; reuse gossip and audit-named bind-error rows. |
| **100 — Inns/rest/hearthstone** | Reuse SPEC-022 bind/transfer, SPEC-034 item-use/cooldown and SPEC-025/026 rest/XP fields. Implement stand-state request/update and audit-named bind-error notification. |
| **101 — Skills/proficiencies** | Reuse SPEC-033 proficiency/learning and SPEC-025/026 skill fields. No unique missing skill codec. |
| **102 — Reputation/faction gameplay** | Reuse SPEC-070 SPEC-050 reputation/XP codecs and SPEC-035 vendor/trainer codecs. No unique new reputation codec. |
| **103 — Effective combat stats** | Reuse SPEC-025/026 object fields and SPEC-031 state fields. No unique stat codec. |
| **104 — Attack/spell/heal resolution** | Reuse SPEC-028/030/031/032 combat, cast, state and movement codecs. Include shared action-bar and sheathed-state rows below. |
| **105 — Aura/control/class state** | Reuse SPEC-025/026/028/030/031/033 and pet-cast bodies. Implement player action-bar rows and required controlled-unit pet command/spell-bar rows below. |
| **106 — Procs/threat/lifecycle** | Reuse SPEC-028/030/031/032/025/026 combat, threat, aura, cast and object codecs. No unique missing proc/threat codec. |
| **107 — Stealth/invisibility/detection** | Reuse scoped object create/destroy/field, aura, target and movement codecs. No unique missing codec. |
| **108 — Environmental combat** | Reuse fall/swim/movement, environmental damage, mirror timer, object and durability codecs. No unique missing codec. |
| **109 — Starter pets/totems** | Reuse pet casting, pet-cast failure, totem creation/destruction, object, movement, combat and state codecs. Implement all audit-named pet identity/name, command, bar, mode, autocast, refresh, feedback, naming, aura, sound and incremental-learning rows below. |
| **110 — Item use/consumables/binding** | Reuse all audit-named SPEC-034 item use/open/read/read-success/read-failure/wrap/timer/cooldown/container codecs and SPEC-031/030 cast/state codecs. Implement stand-state rows. |
| **111 — Enhancements/secondary stats** | Reuse SPEC-034 socket request/result and enchant timers, plus object/stat/effect/log codecs. No new socket codec if current SPEC-034 implementation is available. |
| **112 — Containers/ammunition** | Reuse SPEC-034 container, ground-item and ammunition codecs plus SPEC-030 projectile/ammo records. No unique missing container codec. |
| **113 — Heirlooms/equipment sets** | Reuse SPEC-034 equipment-set list/save/saved/use/result codecs and scaling/XP projections. Implement equipment-set deletion. |
| **114 — Quest items/loot/gameobjects** | Reuse SPEC-036 item-loot and ordinary money-loot codecs, SPEC-034 item/container, SPEC-027 gameobject and existing SPEC-040 quest/gossip codecs. Implement retained quest feedback and status rows below; `0x019A` is explicitly deferred. |
| **115 — Quest conditions/chains/events** | Reuse SPEC-040 quest and SPEC-050 reputation/XP codecs. Implement retained audit-named quest timer/log/POI/history/status/failure/forced-removal rows and exploration-XP notification below; `0x0187`, `0x0190`, and `0x0193` are explicitly deferred. |
| **116 — Required starter scripts** | Reuse all earlier families. Implement all audit-named creature speech, emote input/result, standalone sound/music and cinematic rows below. Newly discovered, unnamed messages require later scope amendment. |
| **117 — Full starter acceptance** | Reuse all audit-named RS-096–116 protocol requirements. Unnamed future discoveries are outside this slice; no additional “starter complete” opcode. |
| **AI-07 — Autonomous bot leveling** | Reuse existing movement/object/combat/XP/item representations. Audit found no unique wire codec requirement; this independent track adds no selected message. |

SPEC-090 reputation rows and the direct-use manifest delivered under SPEC-070
are reused unchanged. The required reusable family inventory is the audit's
BASE, OBJ, MOVE, CAST, STATE, RUNE, COMBAT, DEATH, TRANSFER, ENV, REP/XP, BOOK,
INV, VENDOR, LOOT, QUEST and QUERY/GO set. In particular, reuse SPEC-070's
quest, gossip-open/close, reputation, progression and account-settings codecs;
SPEC-035's trainer bodies; the completed SPEC-034 item bodies; and SPEC-036 loot
bodies present in the current working tree. Do not count a catalog entry or
message name alone as a codec: verify the public typed API and native trace for
direction and body layout. Source findings remain documented separately and do
not become runtime availability states.

## Existing SPEC-040 dependency correction included in this slice

While validating quest codecs reused by this slice, correct
`SMSG_QUEST_QUERY_RESPONSE` required-item records to two u32 words (`item_id`,
`item_count`) before the four objective-text strings. AzerothCore's
`PlayerMenu::SendQuestQueryResponse` and native `QuestCache__Unpack` establish
this order; pinned wow_messages incorrectly reuses a three-word dialog item
record. Implement correction under canonical SPEC-040 ownership, with regression
`S040-005D-SC-QUEST-QUERY-FULL-TEMPLATE` for quest 747 and aligned following
texts. Preserve three-word questgiver records, including `QuestItemRequirement`
and `QuestGiverReward`. This fixes an existing required dependency; it does not
add a new message row or change the 64 retained codec-work-row count. Evidence details:
[ORACLE-040-QUEST-QUERY-ITEM-WIDTH](../KNOWN-ORACLE-BUGS.md#oracle-040-quest-query-item-width-quest-objective-items-are-pairs).

## SPEC-071 message rows

Every retained message row named in either Rustshire audit is required unless
review confirms absence after all four sources are checked in priority order:
native build-12340 disassembly, pinned wowdecomp, pinned AzerothCore (including
opcode catalogs), and pinned wow_messages. A user-approved bounded amendment
defers `0x0187`, `0x0190`, `0x0193`, and `0x019A` from SPEC-071; this is not an
all-source-absence or native-absence disposition, and canonical SPEC-040
ownership remains. Record all four as deferred and keep their evidence. Two
other rows (`0x0181`, `0x0489`) retain reviewed catalog-only/nonblocking
dispositions without body codecs. Do not invent application limits or copy
gameplay policy into native wire validity.

### Delivered public API inventory; native-trace limits recorded

Retained counts cover 44 base codec-work rows plus 20 audit-named new-codec
rows, for 64 codec-work rows. Four additional audit-named quest rows are
explicitly deferred by user-approved amendment; their existing public APIs are
not counted in this SPEC-071 inventory. Two other audit-named messages have
reviewed catalog-only/nonblocking dispositions; three audit-named SPEC-034
reuses are separate and do not add new codec work. The table records delivered public APIs and tests. SPEC-071 closure follows its
user-approved bounded evidence scope: native evidence where traced, plus the
four-row source-consensus exception stated above. The remaining exhaustive
trace is outside this slice and is not a full-compatibility finding. Source
gaps stay documented, never encoded as runtime availability states.

| Canonical owner | Work rows | Delivered | Pending rows |
| --- | ---: | ---: | --- |
| SPEC-041 gossip | 5 | 5 | — (plus catalog-only `0x0181`) |
| SPEC-043 social/stand state | 2 | 2 | — |
| SPEC-040 quests | 13 | 13 | — (plus catalog-only `0x0489`; four rows deferred) |
| SPEC-044 chat/emotes | 6 | 6 | — |
| SPEC-049 pets | 21 | 21 | — |
| SPEC-050 progression | 1 | 1 | — |
| SPEC-056 client settings/UI | 10 | 10 | — |
| SPEC-057 presentation | 6 | 6 | — |
| **Total retained codec work** | **64** | **64** | **0** |

### Native evidence audit checkpoint

The 64-row table records delivered public codecs, not completed native traces.
The four deferred rows (`0x0187`, `0x0190`, `0x0193`, `0x019A`) remain
untraced; their explicit scope disposition is not evidence of native absence.
This checkpoint is not an exhaustive row-by-row audit; that broader audit is
outside SPEC-071 closure scope. Native sender/body traces for
`0x0102` and `0x01F4` are complete; no server-side parser/EOF behavior is
established for either.
The `0x0096` parser branches, including conditional achievement u32 suffix for
raw types `0x30`/`0x31`, were followed through return. EOF/trailing-byte policy
remains untraced. Full native paths for `0x01B6`, `0x02AF`, `0x0475`, and
`0x0195` reach handled returns without datastore reads. Active message-specific
actions establish valid empty bodies under the active-handler rule; transport
EOF and trailing-byte policy remain untraced.

Registered `OnQuestGiverEvent` routes for `0x018B`, `0x018D`, `0x018F`, and
`0x0192` select unhandled returns without datastore reads; this establishes
neither empty bodies nor native layouts. Native table selects request-items
leaf `0x006D08F0` from unregistered slot `0x018A`, offer-reward leaf
`0x006D0AB0` from `0x018C`, one-u32 invalid leaf `0x006CD7C0` from `0x018E`,
and two-u32 failed leaf `0x006CDA70` for `0x0191`. wowdecomp reconstructed
switches and matching AzerothCore 3.3.5 writers associate the corresponding
bodies with `0x018B`, `0x018D`, `0x018F`, and `0x0192`. Under the user-approved
bounded exception, those source-consensus layouts are accepted; native binding
remains an explicit discrepancy, not an absence finding. The `0x02C6` runtime codec
now models the native/wowdecomp conditional u32 tail for feedback values 2/3.
Reused SPEC-040 `0x0191` now follows its native two-u32 route as quest ID plus
raw failure reason; ACore/wowm six-reward-u32 shape remains discrepant. The
deferred `0x019A` remains canonical-owner follow-up. Details and trace limits
are in quest/pet reviews. No catalog entries changed.

For `0x0325`, reviewed disassembly records registration and u32 plus three-f32
reads through handled return. For `0x0418`, it records an explicit dispatcher
branch and counted u64/u8 loop through handled return. EOF/trailing-byte details
remain untraced. Source, fixture, and test findings are indexed in the native
audit link above. Static disassembly is not packet-capture evidence.

The separate eight-row canonical-owner backlog consists of SPEC-044 chat rows
`0x0299`, `0x0331`, `0x0332`, `0x03B2` and SPEC-049 pet rows `0x001C`,
`0x001D`, `0x0274`, `0x047B`; these are not part of the 64-row retained codec-work count.
Four currently have public codecs (`0x0299`, `0x0331`, `0x0332`, `0x001D`);
the other four (`0x03B2`, `0x001C`, `0x0274`, `0x047B`) have reviewed
catalog-only/nonblocking dispositions with no empty-body claim. The four public
codecs are resolver-available; canonical-owner evidence review remains separate.
Evidence/layout status is in
[catalog/reference triage](../../docs/evidence/spec-071-catalog-reference-triage.md).

### Gossip and NPC dialogue — canonical owner SPEC-041

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x017C` | `CMSG_GOSSIP_SELECT_OPTION` | C→S | Required |
| `0x017D` | `SMSG_GOSSIP_MESSAGE` | S→C | Required |
| `0x0180` | `SMSG_NPC_TEXT_UPDATE` | S→C | Required |
| `0x0224` | `SMSG_GOSSIP_POI` | S→C | Required |
| `0x0181` | `SMSG_NPC_WONT_TALK` | S→C | Audit row retained; reviewed catalog-only/nonblocking for build 12340; no body codec or empty-body claim |

Reuse `CMSG_GOSSIP_HELLO` (`0x017B`), `SMSG_GOSSIP_COMPLETE` (`0x017E`) and
SPEC-017 `CMSG_NPC_TEXT_QUERY` (`0x017F`).

### Release, stand state, and binding — canonical owners SPEC-056 / SPEC-043 / SPEC-041

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x015A` | `CMSG_REPOP_REQUEST` | C→S | Required; native sender writes one normalized u8, sends, cleans up, and returns; server receive/EOF remain untraced |
| `0x0101` | `CMSG_STANDSTATECHANGE` | C→S | Required |
| `0x029D` | `SMSG_STANDSTATE_UPDATE` | S→C | Required |
| `0x01B6` | `SMSG_PLAYERBINDERROR` | S→C | Subsequent SPEC-041 correction: valid empty-body codec under the active-handler rule; native/wowdecomp fixed-error action reads no body fields; native EOF untraced; [final dossier](../../docs/evidence/spec-041-gossip-review.md) |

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
| `0x00AD` | `CMSG_READ_ITEM` | C→S | Required by audit; reuse SPEC-034 |
| `0x00AE` | `SMSG_READ_ITEM_OK` | S→C | Required by audit; reuse SPEC-034 |
| `0x00AF` | `SMSG_READ_ITEM_FAILED` | S→C | Required by audit; reuse SPEC-034's reviewed full-GUID codec |
| `0x00B0` | `SMSG_ITEM_COOLDOWN` | S→C | Required; reuse SPEC-034 |
| `0x0113` | `SMSG_OPEN_CONTAINER` | S→C | Required; reuse SPEC-034 |
| `0x0137` | `SMSG_EQUIPMENT_SET_SAVED` | S→C | Required; reuse SPEC-034 |
| `0x013E` | `CMSG_DELETEEQUIPMENT_SET` | C→S | Required; native sender writes one packed GUID, sends, performs local cleanup, and returns; server receive/EOF remain untraced |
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
(`0x0413`), and `CMSG_TOTEM_DESTROYED` (`0x0414`). The following audit-named additional rows are in scope.

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x0052` | `CMSG_PET_NAME_QUERY` | C→S | Required; exact 12-byte pet-number/full-GUID codec delivered provisionally under SPEC-049; native sender body traced through return; server receive/EOF remain untraced |
| `0x0053` | `SMSG_PET_NAME_QUERY_RESPONSE` | S→C | Required; raw query-response/conditional-name codec delivered provisionally under SPEC-049; native registration/body branches traced through handled return, EOF remains untraced |
| `0x0174` | `CMSG_PET_SET_ACTION` | C→S | Required; both native senders (`SetAction` and `SetAutocast`) traced through return; one-pair 16-byte and conditional two-pair 24-byte codec delivered provisionally under SPEC-049; server receive/EOF remain untraced |
| `0x0175` | `CMSG_PET_ACTION` | C→S | Required; four native sender paths traced through send/return with fixed 20-byte GUID/u32/GUID body; codec delivered provisionally under SPEC-049; server receive/EOF remain untraced |
| `0x0176` | `CMSG_PET_ABANDON` | C→S | Required; native full-u64 sender and separate optional `0x026F` path traced through return; codec delivered provisionally under SPEC-049; server receive/EOF remain untraced |
| `0x0177` | `CMSG_PET_RENAME` | C→S | Required; native sender's conditional five-name body traced through send and return; codec delivered provisionally under SPEC-049; wowm omission tracked by ORACLE-049; server receive/EOF remain separate |
| `0x0178` | `SMSG_PET_NAME_INVALID` | S→C | Required; raw u32/CString/conditional five-name codec delivered provisionally under SPEC-049; native zero/nonzero selector paths traced through handled return, EOF remains untraced |
| `0x0179` | `SMSG_PET_SPELLS` | S→C | Required; provisional codec delivered under SPEC-049; native zero-GUID and active paths traced through handled return; EOF remains untraced; see [pet review](../../docs/evidence/spec-071-pet-review.md) |
| `0x017A` | `SMSG_PET_MODE` | S→C | Required; 12-byte raw GUID/state codec delivered provisionally under SPEC-049; native GUID/state path traced through handled return, EOF remains untraced |
| `0x026B` | `CMSG_PET_CANCEL_AURA` | C→S | Required by audit; native GUID/u32 sender branch traced through return; codec delivered provisionally under SPEC-049; no application permission checks; server receive/EOF remain untraced |
| `0x0279` | `CMSG_REQUEST_PET_INFO` | C→S | Required; native empty sender branch traced through function return; AzerothCore reader/wowm agree; delivered provisionally under SPEC-049; server receive/EOF remain untraced |
| `0x02AF` | `SMSG_PET_BROKEN` | S→C | Empty-body codec; native/wowdecomp handler displays pet-broken error without body reads; wowm declares empty body; no ACore sender; EOF untraced |
| `0x02C6` | `SMSG_PET_ACTION_FEEDBACK` | S→C | Required; corrected under user-approved SPEC-049 review: raw feedback u8, plus raw spell-ID u32 iff feedback is 2 or 3; native/wowdecomp agree; one-byte ACore/wowm sources do not cover these branches; exact-byte branch fixtures added; see ORACLE-049-PET-ACTION-FEEDBACK-TAIL |
| `0x02EA` | `CMSG_PET_STOP_ATTACK` | C→S | Required; native conditional full-u64 sender traced through function return; codec delivered provisionally under SPEC-049; server receive/EOF remain untraced |
| `0x02F3` | `CMSG_PET_SPELL_AUTOCAST` | C→S | Required; native GUID/u32/normalized-bool sender traced through return; 13-byte codec delivered provisionally under SPEC-049; server receive/EOF remain untraced |
| `0x0324` | `SMSG_PET_ACTION_SOUND` | S→C | Required by audit; full GUID + raw-u32 codec delivered provisionally under SPEC-049; native body path traced through handled return, EOF remains untraced |
| `0x0325` | `SMSG_PET_DISMISS_SOUND` | S→C | Required by audit; provisional 16-byte raw-u32/vector codec; native registration/read path through handled return confirmed; EOF untraced |
| `0x0475` | `SMSG_PET_RENAMEABLE` | S→C | Empty-body codec; native/wowdecomp handler signals pet-renameable event without body reads; no ACore sender or wowm declaration; EOF untraced |
| `0x0499` | `SMSG_PET_LEARNED_SPELL` | S→C | Required; native registered branch reads one u32 and returns handled; raw-u32 codec delivered provisionally under SPEC-049; EOF remains untraced |
| `0x049A` | `SMSG_PET_UNLEARNED_SPELL` | S→C | Required; native registered branch reads one u32 and returns handled; raw-u32 codec delivered provisionally under SPEC-049; EOF remains untraced |
| `0x04AA` | `SMSG_PET_GUIDS` | S→C | Required; checked u32-count GUID-array codec delivered provisionally under SPEC-049; native count/loop paths traced through handled return, EOF remains untraced |

Do not apply Hunter-only naming, stables, taming, or pet-talent behavior to
starter demons/totems. All retained audit-named pet rows are in scope without requiring
the SPEC-116 content inventory to establish need. Review each wire layout and
direction from protocol evidence; do not copy application permissions into
codec validation.

### Quest extensions and ordinary money loot — canonical owners SPEC-040 / SPEC-036

Reuse existing SPEC-040 query/template/dialog/progress codecs, quest-log removal,
SPEC-027 object-use/area-trigger codecs, and SPEC-036 loot codecs. The ordinary
money-loot exchange is part of the required set and is reused from SPEC-036:
`CMSG_LOOT_MONEY` (`0x015E`), `SMSG_LOOT_MONEY_NOTIFY` (`0x0163`), and
`SMSG_LOOT_CLEAR_MONEY` (`0x0165`). Implement the following additional quest
rows unless already delivered by the canonical owner.

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x018B` | `SMSG_QUESTGIVER_REQUEST_ITEMS` | S→C | Required; delivered under the user-approved source-consensus exception: wowdecomp body and ACore 3.3.5 writer agree. Native registered callback returns unhandled; reader `0x006D08F0` is selected by unregistered slot `0x018A`; native opcode/body association remains discrepant; see [quest review](../../docs/evidence/spec-071-quest-review.md) |
| `0x018F` | `SMSG_QUESTGIVER_QUEST_INVALID` | S→C | Required; delivered one-u32 layout under the user-approved source-consensus exception: wowdecomp body and ACore 3.3.5 writer agree. Native table routes registered `0x018F` to no-read return and selects the reader from `0x018E`; native opcode/body association remains discrepant |
| `0x0192` | `SMSG_QUESTGIVER_QUEST_FAILED` | S→C | Required; delivered two-u32 layout under the user-approved source-consensus exception: wowdecomp body and ACore 3.3.5 writer agree. Native table routes registered `0x0192` to no-read return and selects this reader for `0x0191`; native opcode/body association remains discrepant |
| `0x0195` | `SMSG_QUESTLOG_FULL` | S→C | Delivered by canonical SPEC-040 as valid empty body under active-handler rule; native event action reaches handled return without datastore reads; EOF untraced |
| `0x0196` | `SMSG_QUESTUPDATE_FAILED` | S→C | Required by audit; complete native `OnQuestUpdate` reader/return trace consumes one u32 only; provisional raw-u32 codec under SPEC-040/wowm; no ACore writer found; EOF untraced |
| `0x0197` | `SMSG_QUESTUPDATE_FAILEDTIMER` | S→C | Required; complete native `OnQuestUpdate` reader/return trace consumes one u32 only; provisional raw-u32 codec under SPEC-040; EOF untraced |
| `0x01E3` | `CMSG_QUEST_POI_QUERY` | C→S | Required; count+raw-u32-ID codec; native `CGQuestLog__Update` sender confirms count+IDs; ACore/wowm agree; 25-quest ACore cap excluded as application policy |
| `0x01E4` | `SMSG_QUEST_POI_QUERY_RESPONSE` | S→C | Required; provisional nested counted POI codec; native reader, ACore, wowm agree; EOF trace untraced |
| `0x021E` | `SMSG_QUEST_FORCE_REMOVE` | S→C | Required; raw-u32 codec delivered provisionally from native/wowm; ACore writer and EOF gaps retained |
| `0x0417` | `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` | C→S | Required; empty-body codec; two native opcode-only senders confirm body; ACore/wowm agree |
| `0x0418` | `SMSG_QUESTGIVER_STATUS_MULTIPLE` | S→C | Required; provisional count+full-GUID/raw-u8 codec; explicit dispatcher branch and count/u64/u8 loop followed through handled return; EOF untraced |
| `0x0489` | `CMSG_START_QUEST` | C→S | Audit row retained as catalog-only/nonblocking; native sender/body trace untraced; no empty-body claim |
| `0x0500` | `CMSG_QUERY_QUESTS_COMPLETED` | C→S | Required; empty-body codec; native `Script_QueryQuestsCompleted` sender confirms body; ACore/wowm agree |
| `0x0501` | `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` | S→C | Required; count+raw-u32-ID codec delivered provisionally; native reader, ACore writer, wowm agree |

### User-approved scope deferrals — not retained SPEC-071 rows

These four rows were excluded from SPEC-071 by explicit user direction, not by
an absence finding. Canonical SPEC-040 has since completed native/source review
and closed them as reviewed catalog-only/nonblocking for build 12340, without
claiming universal absence. The per-row notes below preserve the SPEC-071-time
checkpoint and are superseded by the [final SPEC-040 dossier](../../docs/evidence/spec-040-review.md).

| Opcode | Message | Direction | Deferred disposition |
| --- | --- | --- | --- |
| `0x0187` | `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` | C→S | Native sender/body untraced; ACore/wowm declare empty body; no absence claim. |
| `0x0190` | `CMSG_QUESTGIVER_CANCEL` | C→S | Native sender/body untraced; ACore/wowm declare empty body; no absence claim. |
| `0x0193` | `CMSG_QUESTLOG_SWAP_QUEST` | C→S | Native sender/body untraced; ACore/wowm declare two u8 fields; no absence claim. |
| `0x019A` | `SMSG_QUESTUPDATE_ADD_ITEM` | S→C | Native receiver/body untraced; ACore empty writer and wowm two-u32 declaration conflict; no absence claim. |

At the SPEC-071 checkpoint, `SMSG_QUESTUPDATE_ADD_ITEM` remained a canonical
follow-up and its public codec was provisional. Canonical SPEC-040 later removed
the guessed codec and fixture: native body evidence remains unestablished, while
AzerothCore's empty writer conflicts with wowm's two-u32 body. See the final
[SPEC-040 dossier](../../docs/evidence/spec-040-review.md).
All retained quest rows named by the audit are in scope; resolve their wire
layouts from protocol evidence without requiring source-binding proof of each
use. The four deferrals above are now closed by SPEC-040 as catalog-only/nonblocking,
without universal-absence claims.

### Shared action-bar, exploration, and settings rows — canonical owners SPEC-050 / SPEC-056

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x0128` | `CMSG_SET_ACTION_BUTTON` | C→S | Required for player action-bar behavior; native sender writes u8 slot/u32 raw word and returns after send; implemented provisionally under SPEC-056 |
| `0x0129` | `SMSG_ACTION_BUTTONS` | S→C | Required for player action-bar projection; native receiver branches through return: 0/1 read 144 u32s, 2/other selectors read no array; implemented provisionally under SPEC-056 with raw-u32 records; EOF remains untraced |
| `0x02BF` | `CMSG_SET_ACTIONBAR_TOGGLES` | C→S | Required by audit; native sender writes one u8 and returns after send; raw-u8 codec delivered provisionally under SPEC-056 |
| `0x01E0` | `CMSG_SET_SHEATHED` / `CMSG_SETSHEATHED` | C→S | Required ordinary weapon-state request; native sender writes one u32 and returns through both post-send paths |
| `0x01F4` | `CMSG_ZONEUPDATE` | C→S | Required by audit; raw-u32 sender/body directly traced; provisional codec under SPEC-056; server receive/EOF untraced |
| `0x01F8` | `SMSG_EXPLORATION_EXPERIENCE` | S→C | Required for RS-115/117 discovery XP; implemented under canonical SPEC-050 as two raw u32 words; native EOF remains untraced; see [owner dossier](../../docs/evidence/spec-050-review.md#admitted-message-contracts) |
| `0x00FE` | `CMSG_TUTORIAL_FLAG` | C→S | Required by audit; native sender conditionally writes one u32, sends on changed flag, and returns; raw-u32 codec delivered provisionally under SPEC-056 |
| `0x00FF` | `CMSG_TUTORIAL_CLEAR` | C→S | Required by audit; native empty-body sender returns after send; codec delivered provisionally under SPEC-056 |
| `0x0100` | `CMSG_TUTORIAL_RESET` | C→S | Required by audit; native empty-body sender returns after send; codec delivered provisionally under SPEC-056 |

Reuse existing `SMSG_TUTORIAL_FLAGS` and account-data bodies; account-data blobs
do not substitute for player or pet action-button messages. All audit-named
settings requests are in scope; preserve wire values without application-policy
validation.

### Scripted speech, emotes, sound, and cinematics — canonical owners SPEC-044 / SPEC-057

| Opcode | Message | Direction | Requirement |
| --- | --- | --- | --- |
| `0x0096` | `SMSG_MESSAGECHAT` | S→C | Required; provisional raw-value/conditional-route codec under SPEC-044; native parser branches including achievement u32 for raw types `0x30`/`0x31` followed through return; EOF/trailing-byte policy untraced; complete-body trailing rejection is codec policy only |
| `0x0103` | `SMSG_EMOTE` | S→C | Required for one-shot creature emotes; provisional raw-u32/full-GUID codec from native/AC/wowm; EOF trace untraced |
| `0x0095` | `CMSG_MESSAGECHAT` | C→S | Required; provisional conditional CString codec from native sender/ACore/wowm; raw selectors retained; EOF and invocation traces untraced |
| `0x0102` | `CMSG_EMOTE` | C→S | Required; provisional raw-u32 codec; native sender/body confirmed; native server EOF and concrete Rustshire invocation untraced |
| `0x0104` | `CMSG_TEXT_EMOTE` | C→S | Required; provisional 16-byte codec from native/AC/wowm; EOF trace untraced |
| `0x0105` | `SMSG_TEXT_EMOTE` | S→C | Required; provisional dual count-convention raw-name codec under SPEC-044; native count handling is documented; EOF trace untraced; see [emote review](../../docs/evidence/spec-071-emote-review.md) |
| `0x0277` | `SMSG_PLAY_MUSIC` | S→C | Required; provisional raw-u32 codec under SPEC-057 from native/AC/wowm; EOF trace untraced |
| `0x02D2` | `SMSG_PLAY_SOUND` | S→C | Required; provisional raw-u32 codec under SPEC-057 from native/AC/wowm; EOF trace untraced |
| `0x00F9` | `CMSG_OPENING_CINEMATIC` | C→S | Required; empty-body codec delivered provisionally under SPEC-057 from native-only sender evidence; AC handler/wowm declaration absent; no invocation claim |
| `0x00FA` | `SMSG_TRIGGER_CINEMATIC` | S→C | Required by audit; first-login body contract reviewed |
| `0x00FB` | `CMSG_NEXT_CINEMATIC_CAMERA` | C→S | Required by audit; first-login response body reviewed |
| `0x00FC` | `CMSG_COMPLETE_CINEMATIC` | C→S | Required by audit; first-login completion body reviewed |

The first-login dispositions and reviewed body evidence are recorded in
[the cinematic review](../../docs/evidence/spec-071-cinematic-review.md).
`CMSG_OPENING_CINEMATIC` (`0x00F9`) is included because the Rustshire audit names
it; native code establishes an empty-body sender, but no invocation claim is
made. Reuse existing object-sound and movie codecs; they do not substitute for
distinct sound/music/cinematic exchanges.

## Unknown future discoveries

Every message named by the current audits is in scope, including rows previously
qualified by content/script applicability. The exhaustive SPEC-116
source-binding inventory is not needed to decide scope for those messages and
does not block completion. The source-binding map
[checkpoint](../../docs/evidence/spec-071-source-binding-map.md) records limits of
current source research. Additional messages not named by these audits remain
out of scope until an explicit scope amendment and canonical-owner coverage
update. SPEC-071 completion does not claim full Rustshire integration or rule
out future discoveries.

## Architecture integration

Follow `docs/architecture.md`, `docs/bootstrap.md`, and the shared
[`CONTRACT.md`](../CONTRACT.md). Add no `rustshire` module. Place every codec under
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

## Wire contracts and evidence policy

Use message candidates in the canonical owner specs and `WIRE-TYPES.md` only as
research inputs. Before coding each row, freeze a reviewed field table with
opcode, direction, body boundary, field widths/order, signedness, raw values,
selectors, conditional branches, count/length formulas, nested boundaries,
EOF/trailing behavior and error mapping. Candidate layouts in references are
not contracts; do not guess absent fields or booleans from names.

For each selected row and admitted direction:

1. Compare reusable native disassembly, pinned wowdecomp, matching AzerothCore,
   and wow_messages in priority order; record exact revisions, paths, and limits.
2. Native registration and body reads remain authoritative except for the
   explicit user-approved source-consensus exception on `0x018B`, `0x018D`,
   `0x018F`, and `0x0192`. For those rows, wowdecomp and AzerothCore agree on
   body layouts while native opcode routing differs; accept the source layout
   without claiming native opcode/body association.
3. Inspect `KNOWN-ORACLE-BUGS.md`, preserve raw values, and include named
   regressions. Independent fixtures establish codec behavior, not native
   compatibility or captures.
4. The broader row-by-row audit and exact native opcode census are tracked as
   follow-up compatibility work, outside SPEC-071 closure. No source-maturity
   metadata is exposed at runtime.

## Acceptance tests and completion

- Deliver public codecs for all retained rows; apply the one explicit
  source-consensus exception to `0x018B`, `0x018D`, `0x018F`, and `0x0192` as
  documented above. Preserve native routing discrepancies in evidence docs.
- Add independently hand-authored exact-byte read/write fixtures and size
  agreement for every new body and every evidenced conditional/nested layout.
- Exercise zero, maximum feasible and infeasible counts; every truncation point
  of representative fixed/conditional/nested bodies; malformed selectors;
  string terminators/lengths; trailing bytes; unknown values/bits; and checked
  overflow. Add structured and arbitrary-input tests for decoder surfaces.
- Exercise stateful codec operations where applicable; verify failure leaves
  documented reader/writer/output/state progress. Do not imply retry safety after
  irreversible crypto advancement.
- Update canonical owner dossiers and coverage inventory with source revisions,
  native trace limits, exact fixture IDs, and row disposition. Runtime catalog
  records carry no evidence-maturity labels.
- Record all audit-named Rustshire RS-096–117 requirements in a completion
  matrix, including reused baseline and newly delivered codecs. Unnamed future
  messages remain conditional and outside this slice. SPEC-071 does not itself
  establish RS-117 acceptance; every in-scope required exchange must be supported.
- Add arbitrary-input tests now; no fuzz assurance is claimed without approved
  targets and a reproducible smoke run.
- Run focused message tests, `cargo test --test architecture` for structural
  changes, and `make check`. Report unavailable gates separately. Consumer
  migration and real-client journey results remain Rustshire-owned; full native
  census and exhaustive compatibility audit remain outside this slice.

## Planning sources and revision record

The Rustshire checkout was observed at HEAD
`3a6280a26e46910f5331be5c1cc009f49dd4a868` with a dirty working tree. Its queued
specs are consumer requirements, not protocol evidence. The message-coverage
audit and cumulative dependency audit in `.upstream/rustshire/.codex/` name the
in-scope packet requirements. Any additional message not named by those audits
is conditional and outside this slice until scope is amended.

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
