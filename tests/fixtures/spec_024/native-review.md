# SPEC-024 native build-12340 endpoint review

## Artifact and method

Target is WoW 3.3.5a Windows 386 build 12340. Reused ignored cache
`.upstream/native-12340/`: `client-12340.pe` SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, and
raw-byte `.text` disassembly `client-12340.text.disassembly.txt` generated from
that pinned PE. Cache manifest/README document identity, tool, indexes, and
static-analysis limitations. No new disassembly or initialized-data extraction
was made.

Reviewed cached `native-message-handler-map.tsv`, handler excerpts, send-call
sites, handler-API call sites, function-symbol index, opcode/function-name
candidates, immediate-reference index, and exhaustive
`opcode-literal-crossrefs.tsv`. The cache extractor is reproducible with
`python3 .upstream/native-12340/extract-message-evidence.py <opcode-name>
and its documented `--all-literals` option. Literal hits and symbol names are
leads only; positive endpoints below are traced through body access or writer
helpers. Static review is not a packet capture or native-EOF proof.

## Per-row endpoint findings

| Opcode | Native endpoint and reviewed result |
| --- | --- |
| `023F` S→C | No direct registered handler or sender endpoint. `SMSG_FORCE_SET_VEHICLE_REC_ID` has 14 literal hits, all unrelated local uses detailed below. Native map does register `CGUnit_C__SetVehicleRecID` for `04A7`, not `023F`; do not borrow that body's layout. |
| `0240` C→S | No direct registered handler or sender endpoint. `CMSG_SET_VEHICLE_REC_ID_ACK` has 35 literal hits, all unrelated stack-size, UI, calendar, loot, map/geometry, mask, or address-arithmetic uses detailed below. |
| `046D` C→S | `CMovement_C__UpdatePlayerMovement` (`0x6EF860`) pushes opcode `0x46D` at `0x6F06C6` into the common local-event path (`0x6EFAA0` → `CGUnit_C__ProcessLocalMoveEvent`, `0x7413F0`). Separately, generic sender `CGUnit_C__SendMovementUpdate` (`0x71F0C0`) calls common writer `CGUnit_C__BuildMovementUpdate` (`0x71EF80`), which writes its supplied opcode and packed mover GUID; helper `0x7164B0` serializes shared MovementInfo through SPEC-018 writer `0x4F4ED0` for this non-`0xC7` opcode. The writer's state gate (`0x71EF20`) calls `IsMessageAllowedWhileOnSpline` (`0x9904E0`); branch `0x99051F` explicitly admits `0x46D`. Successful send follows at `0x71F1C8`. The path is traceable through `0x7413F0`: after allowed-opcode checks at `0x741484–0x74148F`, the nonzero send-enabled branch for opcode `0x046D` reaches generic movement send at `0x741529–0x741544`, calling `0x71F0C0`; that sender forwards its opcode at `0x71F127–0x71F134` to `0x71EF80`, which writes packed GUID (`0x71EF99–0x71EFAC`) and delegates `MovementInfo` to `0x7164B0` (`0x71EFF1–0x71EFF7`). The writer permits `0x046D` while on spline (`0x99051F`). This proves a native body-producing branch; other state-dependent local-event branches are not generalized. AzerothCore's matching receiver confirms packed mover GUID plus MovementInfo; together these resolve the empty wow_messages candidate. |
| `0476` C→S | `CGUnit_C__VehiclePassengerRequestExit` (`0x74C7F0`) writes opcode `0x0476` via `0x47B0A0`, then calls send `0x6B0B50` at `0x74C883`; no body field writer occurs. AzerothCore ignores packet body. |
| `0477` C→S | `CGUnit_C__VehiclePassengerRequestPrevSeat` (`0x74C8B0`) writes only opcode `0x0477`, then sends at `0x74C96F`. AzerothCore branch performs previous-seat action without reading body. |
| `0478` C→S | `CGUnit_C__VehiclePassengerRequestNextSeat` (`0x74C9A0`) writes only opcode `0x0478`, then sends at `0x74CA5C`. AzerothCore branch performs next-seat action without reading body. |
| `0479` C→S | `CGUnit_C__VehiclePassengerRequestSwitchToVirtualSeat` (`0x74CA90`) writes `0x0479`, packed GUID through `0x76DD00`, seat octet through `0x47AFE0`, then sends at `0x74CC03`. This independently matches AzerothCore's explicit packed-GUID / `int8` branch and overrides wow_messages' full-GUID fixed-nine-byte codec. |
| `049B` C→S | `CGUnit_C__SendMovementUpdate` (`0x71F0C0`) calls common writer `0x71EF80`; its `0x049B` branch at `0x71F16A–0x71F196` appends packed accessory GUID (`0x76DD00`) and seat octet (`0x47AFE0`) before send `0x71F1C8`. The shared movement writer supplies packed mover GUID and MovementInfo. AzerothCore reads packed vehicle GUID, conditional MovementInfo, packed accessory GUID, and signed seat. The complete native/source conditional selector matrix for nested MovementInfo is independently reviewed in [SPEC-018's dossier](../spec_018/README.md): reader `0x004F4D40`, writer `0x004F4ED0`, and shared movement helpers. Vehicle packets add no movement-specific selectors. |
| `049D` S→C | Native handler map registers `OnCancelExpectedRideVehicleAuraHandler` (`0x800510`) for `0x049D` at `0x81027A`. Handler excerpt performs no packet-reader access. AzerothCore writers initialize this opcode with body size zero at `Unit.cpp:10535,15665` and `SpellAuraEffects.cpp:5924`. |
| `04A5` C→S | No literal hits, registered native handler, or sender endpoint found in reviewed cache indexes. AzerothCore has only `STATUS_NEVER/Handle_NULL`; wow_messages has no declaration. No layout inferred. |
| `04A7` S→C | Native handler map registers `CGUnit_C__SetVehicleRecID` (`0x716DB0`) at `0x742A2C`. Handler calls packed-GUID reader `0x76DC20`, then u32 reader `0x47B3C0`. AzerothCore writers and wow_messages agree on packed GUID then `u32 vehicle_id`. |
| `04A8` C→S | Native sender `0x6D27C0` writes opcode `0x04A8`, reads the two words of the supplied GUID, appends them with full-u64 writer `0x47B100`, then sends at `0x6D2809`. AzerothCore reads full GUID. |
| `04A9` C→S | Native sender `0x757200` writes opcode `0x04A9`, appends the supplied two GUID words with full-u64 writer `0x47B100`, then sends at `0x757247`. AzerothCore reads full GUID. |

### Catalog-only literal review

`023F` has exactly 14 exhaustive literal cross-reference rows:
`0x5B78FD` in `NameCacheCallback` passes a local identifier to `0x615020`;
`0x5BF142`, `0x5BF229`, `0x5BF317`, `0x5BF401`, `0x5BF546`, `0x5BF6C1`,
`0x5C0225`, `0x5C0BB1`, `0x5C0F2A` are local `CGCalendar` processing/action
calls; `0x753D9F` is a `CGBag_C__GetGameError` return code; `0x780787` is a
`World__ValidateFarClip` numeric check; `0x9CE792` initializes 575 fixed-size
records and `0x9DBD43` iterates those records. None is an opcode registration,
packet field writer, or indexed send call.

`0240` has exactly 35 exhaustive literal rows. Frame reservations are
`0x45592B`, `0x53ABC3`, `0x5F79A3`, `0x7EFD03`, `0x9376C3`. Local UI/resource
uses are `0x56622F`, `0x5675FD`, `0x5725EC`, `0x588EF2`, `0x589762`,
`0x589799`, `0x5897D7`, `0x589A0C`, `0x5A79D0`, `0x5A79E1`, `0x5A79F2`,
`0x5A7A03`, `0x5BF010`, `0x5F1AB1`, `0x5F1AC7`, `0x79FA17`, `0x79FB4A`,
`0x79FCE6`, `0x79FD9B`, `0x88E95C`, `0x9306AB`, `0x935699`, `0x953D44`,
`0x95E3E1`; their indexed functions are loot/action-bar/calendar/map code,
local checks or local values, not send/receive endpoints. Remaining literal
arithmetic/offset operations are `0x903728`, `0x9073F2`, `0x90A3A2`,
`0x90CA91`, `0x934E67`, and `0x9356B1`. None maps to a native handler or
ClientServices send call. `04A5` has zero exhaustive literal rows.

These are bounded endpoint findings, not claims that an opcode can never be
used by modified clients or other software. Together with the pinned source
catalogs and AzerothCore `STATUS_NEVER` rows, they support the owning spec's
reviewed catalog-only/nonblocking disposition without inventing a body.

## Complete native literal/index audit

Ran `extract-message-evidence.py` by every canonical opcode name twice: focused
(default protocol-context immediate index) and exhaustive (`--all-literals`,
`opcode-literal-crossrefs.tsv`). Also inspected all matching function-name
candidate rows, handler-map rows, and candidate send-call rows. The focused
immediate index has zero rows for all thirteen values; this is an index-filter
miss, not negative evidence. The exhaustive counts and disposition of every
literal are below. The already detailed `023F`/`0240` list above is repeated by
reference, not omitted from the audit.

| Opcode | Name-overlap candidates | Handler-map rows | Focused refs | Exhaustive refs | Review |
| --- | ---: | ---: | ---: | ---: | --- |
| `023F` | 0 | 0 | 0 | 14 | All fourteen unrelated local references listed above; no packet endpoint. |
| `0240` | 1 | 0 | 0 | 35 | The name-overlap is `CGUnit_C__SetVehicleRecID`, whose registration is `04A7`; all 35 literal hits listed above are stack sizing, local UI/game values, or arithmetic, not `0240`. |
| `046D` | 2 | 0 | 0 | 2 | Both reviewed: `006F06C6` emits this opcode through the movement sender; `0099051F` is an opcode-range check in `IsMessageAllowedWhileOnSpline`, not a body field. |
| `0476` | 9 | 0 | 0 | 1 | `0074C85D` is the `CGUnit_C__VehiclePassengerRequestExit` sender literal; its following writer/send path is traced above. |
| `0477` | 2 | 0 | 0 | 1 | `0074C949` is the previous-seat sender literal; writer emits opcode only before `ClientServices__Send` at `0074C96F`. |
| `0478` | 2 | 0 | 0 | 2 | `004EF843` allocates a `0x478`-byte stack frame in `CCharacterComponent__AddShoulders`; `0074CA36` is the next-seat sender literal, followed by opcode-only send at `0074CA5C`. |
| `0479` | 4 | 0 | 0 | 1 | `0074CBBB` is the switch-seat sender literal; subsequent calls write packed GUID and seat octet before send at `0074CC03`. |
| `049B` | 0 | 0 | 0 | 2 | `006F06FA` selects the vehicle-change event; `0071F16A` selects its accessory/seat suffix in the shared movement writer. Both are relevant; no unrelated exhaustive hit. |
| `049D` | 1 | 1 | 0 | 4 | `00810275` is the registered handler operand. `0080749F` calls `ClientServices__ClearMessageHandler` during `Spell_C_Destroy`; `00962F67` is a `CSimpleEditBox__GrowText` local helper argument; `007EA7C9` is the source-line immediate passed to `SMemAlloc` (`0x76E540`), alongside allocation filename/size arguments, not a transport opcode. |
| `04A5` | 0 | 0 | 0 | 0 | No literal or endpoint found in the exhaustive index or reviewed native routes. |
| `04A7` | 2 | 1 | 0 | 2 | `00742A27` registers `CGUnit_C__SetVehicleRecID`; `007430AC` clears that handler during `CGUnit_C__Shutdown`, not a packet producer. |
| `04A8` | 0 | 0 | 0 | 6 | `006D27C9` is the full-GUID sender and calls `ClientServices__Send` at `006D2809`. `005D4C36`, `006E71D3`, and `008CD323` are stack-frame sizes; `00759C85` is a camera-helper argument; `0091074A` is an `AssertAndCrash` diagnostic argument. |
| `04A9` | 0 | 0 | 0 | 1 | `00757209` is `CVehicle_C__EjectPassenger`; full-GUID writer call precedes `ClientServices__Send` at `00757247`. |

The focused extractor's send-call correlation was also checked rather than treated
as complete. Its named-function matches locate the `0476`–`0479` senders,
`049B` shared sender, and `04A9` sender. The `04A8` sender has no function-symbol
annotation, so it is absent from that correlation despite the direct
`006D2809 -> ClientServices__Send` call in the full disassembly. `046D` likewise
travels through its generic movement-event path, not a direct named sender
candidate. These are documented examples of why index misses were followed into
full `.text`, not used as exclusions.
