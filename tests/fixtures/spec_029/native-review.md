# SPEC-029 native endpoint review

Build-12340 client SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Pinned wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.

This records static instruction/source review, not client execution or packet
captures. Native addresses refer to the retained
[`client-12340.text.disassembly.txt`](../../../.upstream/native-12340/client-12340.text.disassembly.txt),
`function-symbol-index.tsv`, `opcode-literal-crossrefs.tsv`, and retained
message-handler excerpts. Cache checksums passed with
`sha256sum -c .upstream/native-12340/SHA256SUMS` from repository root. No new
binary extraction or disassembly was performed.

## Per-message and direction findings

| Opcode | Native build-12340 path | AzerothCore / wow_messages comparison | Current wire finding |
| --- | --- | --- | --- |
| `0x015B` `SMSG_RESURRECT_REQUEST` S→C | `OnResurrectRequest` `0x006DBD00`: full GUID, u32-sized name region, then two u8 reads. First stored at `0x00C9EAC0`; second at `0x00C9EAC4`. `Script_ResurrectHasSickness` `0x005159C0` reads first global and treats nonzero as true. `Script_ResurrectHasTimer` `0x00515A00` reads second and treats nonzero as true (with separate client-state gating). | AC `Spell::SendResurrectRequest` (`Spell.cpp:5232–5253`) writes the name-region length, string bytes plus their NUL, an explicit zero octet, then a caster-dependent octet; `SPELL_ATTR3_NO_RES_TIMER` adds u32 zero. Pinned declaration/generated reader uses sized CString plus one strict Bool. | Native requires two raw u8 fields after name region; preserve all octets, do not validate as bool. First/second native API meanings now evidenced as sickness/timer. AC's 15-byte ordinary shape matches width; its field construction/comments do not establish meanings. Conditional u32 and native trailing-byte policy remain unresolved. wowm and AC both declare a sized CString including NUL; native passes the bounded region to C-string consumers. Preserve name octets without UTF-8 conversion and require a NUL within the declared span at the local validation boundary. |
| `0x015C` `CMSG_RESURRECT_RESPONSE` C→S | `CGPlayer_C__AcceptResurrectRequest` `0x006D1D30` writes full GUID then argument u8 and sends. `Script_AcceptResurrect`/`Script_DeclineResurrect` call with 1/0 (`0x0051AAC0`/`0x0051AAF0`). | AC `HandleResurrectResponseOpcode` (`MiscHandler.cpp`, function reads `ObjectGuid` then `uint8 status`); status 0 rejects, nonzero accepts. wowm/generated body is GUID + u8. | Nine-byte body; status is raw u8, not a closed selector. |
| `0x01D2` `CMSG_RECLAIM_CORPSE` C→S | `Script_RetrieveCorpse` `0x0051B800` builds packet with full u64 GUID and sends (`0x0051B873`). | AC `HandleReclaimCorpseOpcode` (`MiscHandler.cpp`, function reads `ObjectGuid`); wowm/generated body is GUID. | Eight-byte full-GUID body. |
| `0x01E5` `CMSG_GHOST` C→S candidate | No native registered receiver or direct `ClientServices::Send` path found. Opcode literals at `0x00526656` and `0x006D7D0E`/`0x006D8178`/`0x006D823C`/`0x006D8333` are passed into diagnostic/error paths. `0x005D3F22` in `CGPetInfo__PetActionsUsable` constructs an internal packet-shaped value (length 8), but reviewed function has no `ClientServices::Send` call; this is not proof of wire applicability or layout. | No wowm declaration. AC opcode registration is `STATUS_NEVER` / `Handle_NULL`. | Still unresolved. Do not infer empty body, two-u32 body, or non-wire status from catalog, missing handler, or static literals alone. |
| `0x021C` `CMSG_SPIRIT_HEALER_ACTIVATE` C→S | `TalkToSpiritHealer` `0x006DB010` sends full u64 GUID (`ClientServices::Send` call in function). | AC `HandleSpiritHealerActivateOpcode` (`NPCHandler.cpp:238–242`) reads `ObjectGuid`; wowm/generated body is GUID. | Eight-byte full-GUID body. |
| `0x0222` `SMSG_SPIRIT_HEALER_CONFIRM` S→C | `OnPlayerEvent` route at `0x006E3A02` reads full u64 GUID and calls `TalkToSpiritHealer`. | wowm/generated body is GUID. No matching AC writer found in pinned game sources. | Eight-byte full-GUID native reader shape; AC writer evidence gap recorded, not source agreement. |
| `0x0252` `SMSG_RESURRECT_FAILED` S→C | `OnPlayerEvent` routes to `0x006CE470`, which calls `CGGameUI__UpdateActivePlayer` without reading body bytes. | wowm declares u32 and labels it ArcEmu-only; no matching AC writer found. | Applicability/body unresolved. Native no-read path does not prove an empty wire body; retain as blocker. |
| `0x0269` `SMSG_CORPSE_RECLAIM_DELAY` S→C | Native opcode dispatch at `0x00526530` maps `0x0269` through table entry `0x0052B57E`; branch `0x005267D8` reads u32 and calls `0x00513A80`. That function adds raw argument to `OsGetAsyncTimeMs` (`0x0086AE20`; symbol index names it `OsGetAsyncTimeMs`). | AC `Player::CalculateCorpseReclaimDelay` returns delay multiplied by `IN_MILLISECONDS`; `SendCorpseReclaimDelay` writes raw u32 (`Player.cpp:13238–13277`). wowm/generated codec interprets field as `Seconds` / `Duration::from_secs`. | Wire field is raw u32 milliseconds. `Seconds` declaration/codec is incorrect; tracked as `ORACLE-029-CORPSE-DELAY-MILLISECONDS`. |
| `0x02B3` `CMSG_SELF_RES` C→S | Native sender is opcode-only. | AC `HandleSelfResOpcode` reads no payload; wowm/generated declaration is empty. | Empty body shape supported by both operational paths. |
| `0x0378` `SMSG_DEATH_RELEASE_LOC` S→C | `OnPlayerEvent` branch `0x006E3DCA–0x006E3E59` reads u32, then three f32 values; passes raw map and position to location-update path `0x0051F690`. | AC writes raw u32 map word plus three floats; `Player::UpdateCorpseLocation` also sends `uint32(-1)` with zero coordinates to clear healer marker. wowm/generated codec converts map word through closed `Map` enum. | Preserve map as raw u32 and floats as raw words. `0xFFFFFFFF` clear marker is an AC-observed valid value rejected by closed Map conversion; tracked as `ORACLE-029-DEATH-LOCATION-MAP-WORD`. |
| `0x037A` `SMSG_FORCED_DEATH_UPDATE` S→C | Native `OnPlayerEvent` route has no body reads and performs forced death/repop update. | wowm/generated declaration is empty. No matching AC writer found. | Native empty read shape plus declaration; AC writer gap. No EOF rejection behavior claimed. |
| `0x0494` `SMSG_PRE_RESURRECT` S→C | Native event branch reads packed GUID through `CDataStore::GetPackedGuid` (`0x0076DC20`). | AC `BuildPlayerRepop` writes packed GUID; wowm/generated declaration is PackedGuid. | Packed GUID, distinct from full-u64 GUID fields above. |
| `0x049C` `CMSG_HEARTH_AND_RESURRECT` C→S | Native sender emits opcode with no payload fields. | AC `HandleHearthAndResurrect` (`MiscHandler.cpp`, function takes unused `recv_data`) reads no fields; wowm/generated declaration is empty. | Empty body shape supported by both operational paths. |

The `SMSG_RESURRECT_REQUEST` control flow at `0x006DBD8E–0x006DBDD1` branches
on the first name byte. Nonempty name path passes EDI to
`CGGameUI__OpenResurrectRequest` (`0x00512500`); the two u8 fields are stored
separately at `0x00C9EAC0`/`0x00C9EAC4` and read by the sickness/timer script
accessors. They are not explicit arguments to the open-request function.

## Corrections and remaining blockers

1. `SMSG_RESURRECT_REQUEST`: native accessors establish semantic names for two raw octets; wowm/AC establish a NUL-terminated sized name region. Native does not establish exact-body EOF behavior. AC's conditional `NO_RES_TIMER` u32 is not read by `OnResurrectRequest`; decide whether it is non-native server extension or supported opaque suffix. Do not silently adopt it as a native field.
2. `SMSG_RESURRECT_FAILED`: native route consumes no body bytes, pinned declaration has ArcEmu-only u32, and no pinned AC writer exists. Need independent evidence for applicability and body before choosing empty/u32/catalog-only disposition.
3. `CMSG_GHOST`: static references remain candidates only; no independent native send/receive evidence. Keep unresolved until candidate constructor use is traced to its consumer and applicability is decided.
4. Native handlers commonly stop after known fields; this dossier does not claim exact-EOF checks or that arbitrary suffixes are valid. Local complete-body codec contract still needs an evidence-backed disposition per message.
5. AC writer gaps for `SMSG_SPIRIT_HEALER_CONFIRM` and `SMSG_FORCED_DEATH_UPDATE` are explicit. Native reader plus declaration support layouts, not two-source agreement.

Independent fixtures are synthetic and remain required for every admitted body,
branch, direction, truncation point, and strict trailing-byte decision. This
review alone authorizes no implementation and establishes no full compatibility.
