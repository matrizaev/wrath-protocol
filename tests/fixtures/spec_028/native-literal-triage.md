# SPEC-028 native route and literal-reference triage

Owner: [archived SPEC-028](../../../specs/implemented/SPEC-028-combat-control-and-duels.md).
Target: identity-pinned WoW 3.3.5a Windows 386 build 12340, PE SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; Binana
profile revision `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`. Oracle pins:
`wow_messages` `c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

Reproduce all per-opcode focused candidates, exhaustive raw-immediate query
outputs, receiver/sender windows, and helper excerpts from existing cache:

```sh
python3 .upstream/native-12340/cache-spec-028-evidence.py
```

This verifies cached PE identity; reads existing disassembly and indexes; does
not execute the client, re-disassemble it, or mutate either oracle checkout.
Ignored outputs live under `.upstream/native-12340/spec-028/`, especially
`opcode-candidates/`, `all-literal-queries/`, `0x00756800-OnUnitCombatEvent.asm`,
`0x00755630-ATTACKROUNDINFO__Unpack.asm`, `0x008071c0-OnResetRangedCombatTimer.asm`,
manual helper excerpts at `0x0047b290`, `0x0047b340`, `0x0047b3c0`, `0x0047b440`,
`0x007161c0`, and `0x0076dc20`. `.upstream/native-12340/SHA256SUMS` records
cache artifact digests. Raw immediate matches are candidate references only;
linear decoding can include embedded data.

## Per-opcode native route audit

`Raw hits` counts exact all-instruction literal-cross-reference rows for each
opcode value. Every row's complete list is retained in the matching ignored
`all-literal-queries/<opcode>-<name>.txt` output. `Native route` identifies
reviewed route/branch, not merely a function-name overlap.

| Opcode | Dir. | Raw hits | Reviewed native route and body evidence |
| --- | --- | ---: | --- |
| `0x013C` AI reaction | S→C | 40 | Registration `0x007426E4` → `OnUnitReaction` `0x00716B10`; full GUID + `u32`. |
| `0x0141` attack swing | C→S | 12 | `CGPlayer_C__MeleeModeEnter` `0x006E2610`; sends full target GUID. |
| `0x0142` attack stop | C→S | 4 | `CGUnit_C__StopAttack` `0x007559E0`; sends empty body. |
| `0x0143` attack start | S→C | 7 | Registration `0x00756BDC` → `OnUnitCombatEvent` `0x00756800`, table branch `0x00756834`; two full GUIDs. |
| `0x0144` attack stop | S→C | 25 | Registration `0x00756BED` → shared branch `0x00756B21`; two packed GUIDs + `u32`. |
| `0x0145` not in range | S→C | 14 | Registration `0x00756C0F` → shared branch `0x00756A1D`; no body read. |
| `0x0146` bad facing | S→C | 7 | Registration `0x00756C20` → shared branch `0x00756A2F`; no body read. |
| `0x0148` dead target | S→C | 42 | Registration `0x00756C31` → shared branch `0x00756A41`; no body read. |
| `0x0149` cannot attack | S→C | 6 | Registration `0x00756C45` → same no-read branch `0x00756A41` as `0x0148`. See [ORACLE-028-CANT-ATTACK](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-028-cant-attack-native-dispatch-branch-reads-no-body). |
| `0x014A` attacker-state update | S→C | 5 | Registration `0x00756BFE` → branch `0x007568A1` → `ATTACKROUNDINFO__Unpack` `0x00755630`; detailed trace below. |
| `0x014E` cancel combat | S→C | 13 | Registration `0x006E871F` → `OnCancelCombat` `0x006E2210`; no body read. |
| `0x0167` duel requested | S→C | 5 | Registration `0x005CFDDC` → `CGDuelInfo__OnDuelRequested` `0x005CFCD0`; two full GUIDs. |
| `0x0168` duel out of bounds | S→C | 74 | Registration `0x005CFDED` → `CGDuelInfo__OnDuelOutOfBounds` `0x005CF910`; no body fields. |
| `0x0169` duel in bounds | S→C | 8 | Registration `0x005CFDFE` → `CGDuelInfo__OnDuelInBounds` `0x005CF930`; no body fields. |
| `0x016A` duel complete | S→C | 14 | Registration `0x005CFE20` → `CGDuelInfo__OnDuelComplete` `0x005CFA90`; one raw byte. |
| `0x016B` duel winner | S→C | 8 | Registration `0x005CFE31` → `CGDuelInfo__OnDuelWinner` `0x005CFB20`; reason byte and two terminated names. |
| `0x016C` duel accepted | C→S | 19 | `CGDuelInfo__AcceptDuel` `0x005CFBD0`; sends full arbiter GUID. |
| `0x016D` duel cancelled | C→S | 13 | `CGDuelInfo__CancelDuel` `0x005CFC50`; sends full arbiter GUID. |
| `0x01FC` environmental damage | S→C | 11 | Registration `0x00756C56`; comparison at `0x00756819` branches to `0x00756A5D`; packed GUID, byte, three `u32`s. |
| `0x0254` zone under attack | S→C | 10 | Registration `0x0050F252` → `CGChat__OnZoneUnderAttack` `0x0050C3C0`; one `u32`. |
| `0x0260` proc resist | S→C | 25 | Registration `0x0075393B` → `ProcResistHandler` `0x00750D40`; two full GUIDs, `u32`, byte. |
| `0x0298` reset ranged timer | S→C | 9 | Registration `0x0081029A` → `OnResetRangedCombatTimer` `0x008071C0`; one `ReadU32` at entry. No source body path. |
| `0x02B7` duel countdown | S→C | 2 | Registration `0x005CFE0F` → `CGDuelInfo__OnDuelCountdown` `0x005CFA50`; one `u32`. |
| `0x02BD` durability damage death | S→C | 7 | Registration `0x0050F33B` → `CGChat__OnDurabilityDamageDeath` `0x0050C810`; no body fields. |

For S→C rows, direct `SetMessageHandler` registrations establish the receive
route; shared-handler jump tables and comparisons establish branch selection.
For C→S rows, the client functions above construct and send the exact opcode;
matching AzerothCore handlers are recorded in the [source review table](README.md#reviewed-row-contracts).
The client has no server-side request receiver; direction is not inferred from
opcode naming. `0x0298` direction and one-word body are supported by native
registration and use, but native reader's unchecked success and lack of a
store-finish check do not establish malformed/trailing-input behavior.

## Literal-hit disposition and false correlations

The exhaustive scan found 380 machine-level immediate matches total. Each raw
row has an individual disposition in
[`native-literal-decisions.tsv`](native-literal-decisions.tsv), cross-indexed by
opcode and instruction address. The ledger retains function, instruction class,
full instruction, next-call address where present, and reason. It distinguishes
40 handler registration/removal references, four actual client senders, the
`0x01FC` dispatch comparison, arithmetic/stack-size collisions, static/cache
keys, and local UI/error/signal/allocator/object-lookup uses. No unmatched hit
supplies a second wire route or different body layout. Full raw rows remain
available in the per-opcode cache outputs.

Several hits are especially plausible by name or because a nearby function
contains `ClientServices::Send`; function-level co-occurrence is not dataflow:

| Candidate hit | Resolution |
| --- | --- |
| `StaticDBLoadAll` values matching 18 opcodes | Each is passed to an indirect static-table callback beside a table descriptor; this function loads static DB data, not network handlers. |
| `UnitCombatClientInitialize` / shutdown literals | Calls `ClientServices__SetMessageHandler` / `ClearMessageHandler`; these are genuine receive registrations/removals, not body fields. Per-opcode route targets are in the route table. |
| `Script_SendUnitSpellSignal` literals `0x0145`, `0x0146`, `0x0148`, `0x014A` | Internal unit/spell signal arguments reach `FrameScript_SignalEvent`; no `ClientServices::Send` or packet serialization. |
| Script `Unit*` functions with literal `0x0148` | Values are passed to `ClntObjMgrObjectPtr` during client object lookup; not `SMSG_ATTACKSWING_DEADTARGET`. |
| `0x0144`, `0x0146`, `0x0168`, and other allocation-sized literals | Several hits are stack counts or arguments to `0x0076E540`/allocator wrappers; code rounds and allocates requested local buffer size. |
| `CGUnit_C__StopAttack` name overlap for `0x0144` | Its sender at `0x007559E0` constructs `0x0142` (`CMSG_ATTACKSTOP`), not `0x0144`; the server `0x0144` receive route is registration `0x00756BED`. |
| `CGPlayer_C__TalkToTabardVendor` literal `0x0143` | Passes the value to `CGGameUI__DisplayError` (`0x005216F0`); unrelated to attack-start body. |
| `SendCast` literal `0x0143` | Passes the value to `FrameScript_SignalEvent` (`0x0081B530`); its separate send call does not associate that literal with an opcode. |
| Guild script functions with literal `0x0145` | Pass value to `CGGameUI__DisplayError`; their nearby sends are unrelated guild requests. |
| `CGUnit_C__Disable` literal `0x0145` | Passes the value to `Script_SendUnitSpellSignal` (`0x0060BF60`), not a packet serializer. |
| `Script_DeleteCursorItem` literal `0x0168` | Passes value to `CGGameUI__DisplayError`; unrelated to duel-out-of-bounds body. |
| `CGGameUI__StopCinematicInternal` literal `0x0169` | Passes value to `FrameScript_SignalEvent`; nearby client send is not opcode evidence. |
| `CGPlayer_C__OnLootResponse` literal `0x01FC` | Passes value to `CGGameUI__DisplayError`; two sends elsewhere in this function are unrelated response flow. |
| `FriendList__AddIgnore` hit for `0x0254` | Hit is `sub esp, 0x254` (stack allocation), not a message constant; its send call is unrelated. |
| `Script_CompleteLFGRoleCheck` literal `0x02BD` | Passes value to `CGGameUI__DisplayError`; nearby send is unrelated to durability notification. |

Actual client-send evidence is limited to the four C→S senders in the route
table: `MeleeModeEnter` (`0x0141`), `StopAttack` (`0x0142`), `AcceptDuel`
(`0x016C`), and `CancelDuel` (`0x016D`). `ClientServices::Send` correlation
outputs are leads only; the actual opcode value is tied to packet construction
and bytes in those functions.

## Attacker-state helper trace (`0x014A`)

`OnUnitCombatEvent` maps `0x014A` to `0x007568A1`, initializes its local
`ATTACKROUNDINFO` with `0x007161C0`, then calls `ATTACKROUNDINFO__Unpack`
(`0x00755630`). The unpacker reads, in order: flags `u32`; two packed GUIDs;
total damage and overkill `u32`; record count `u8`; `count` records of school
mask `u32`, `f32` bits, damage `u32`; when `(flags & 0x60) != 0`, `count`
absorb `u32`s; when `(flags & 0x180) != 0`, `count` resist `u32`s; victim-state
byte; two always-present `u32`s; optional block `u32` for `0x2000`; optional
rage `u32` for `0x00800000`; and an `UNK1` branch for bit `0x1`. That branch
attempts one `u32`, ten sequential `f32` reads (eight fixed fields, then a
two-iteration loop reading two floats total), and a final `u32`. No read is
selected by `UNK19` (`0x00080000`).

The packed GUIDs use `0x0076DC20`; scalar `u32` and `f32` reads call
`0x0047B3C0` and `0x0047B440`. Helpers use `0x0047B290` bounds checks, return
the store object whether or not a check succeeds, and callers inspect no
success status. Failed scalar reads leave the initialized destination fields
zero; `ReadBounds` advances cursor by one on failure. The pinned wowm
declaration and exercised AzerothCore writer both define ten float words,
matching this native read sequence. Ignored read failures do not prove strict
EOF validation; the codec contract uses a 48-byte tail (`u32 + 10*f32 + u32`)
without claiming native rejection of missing tail bytes. Local decoder validates
every declared byte before constructing values. Exact comparison is recorded in
[ORACLE-028-ATTACKER-STATE](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-028-attacker-state-update-native-conditional-shape).
