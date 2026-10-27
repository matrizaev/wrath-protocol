# SPEC-064 implementation-stage catalog evidence

This dossier records one implementation-stage catalog-only classification. It contains no packet bytes: no body contract is established, so no codec fixture is fabricated. This is not a final reviewed catalog-only disposition or a full-coverage claim.

## Evidence pins and limits

- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Build-12340 native trace not performed for this implementation-stage classification. The shared contract does not require native disassembly solely to mark a row catalog-only when pinned wowdecomp has no matching handler/body path and no body layout is established.

## `0x000C CMSG_DEBUG_CHANGECELLZONE`

- Direction remains catalog metadata C→S; this evidence does not establish native sender applicability or body shape.
- wowdecomp `WoW/Source/Net/Types.h:20` names the enum value only. Search of `WoW/Source` found no matching sender, handler, reader, or writer path.
- AzerothCore `src/server/game/Server/Protocol/Opcodes.h:42` and `Opcodes.cpp:143` contain the catalog registration; the registration uses `STATUS_NEVER` and `WorldSession::Handle_NULL`, with no message reader or writer found.
- No matching `wow_messages` declaration/body codec was found.
- Disposition: implementation-stage catalog-only, no codec. Native applicability and body contract remain unresolved. Do not infer absence, empty body, or no traffic; reopen if concrete build-12340 wire evidence appears.

## Positive source lead: `0x0015 SMSG_CHECK_FOR_BOTS`

This row remains unimplemented and is not classified implementation-stage catalog-only: available evidence establishes a matching handler that reads body bytes, but does not freeze a complete wire contract or independent fixtures. The approved plan has no worksheet for this source lead; planning-owner reconciliation is required before codec work. The selected spec and plan were not changed.

- Native client identity: PE32/i386 build-12340 SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Native registration: `0x006B995D–0x006B9964` passes handler `0x006B9670` and opcode `0x0015` to `ClientServices__SetMessageHandler` (`0x006B0B80`). `AccountDataInitializeBasicSystem` registers this message family.
- Native handler: `0x006B9670–0x006B9722` takes the message datastore, calls `CDataStore::GetArray` (`0x0047B560`) with length `0x10` into a 16-byte local array, bounds-checks the resulting cursor, then passes that array and length `0x10` to helper `0x0086FAF0`. This establishes an S→C handler and a 16-byte read, not exact packet EOF or a complete body schema. Full instruction bytes are in ignored cache `.upstream/native-12340/client-12340.text.disassembly.txt` at those addresses.
- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`: `WoW/Source/WowSvcs/WowSvcsClient/AccountData.cpp:518` registers `Packet_SMSG_CHECK_FOR_BOTS`; `WoW/Source/Win64/BotCheck.cpp:48–52` reads `uint8_t key[16]` using `GetArray`. This corroborates the native 16-byte read; reconstructed source is not native proof.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`: `Opcodes.h:51` / `Opcodes.cpp:152` provide catalog metadata only (`STATUS_NEVER` server opcode); no sender/writer was found.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`: no matching declaration/body codec found.
- Remaining questions: complete body boundary and any suffix semantics are not established; no AzerothCore sender, wow_messages body, or independent byte fixture is available here. Do not implement a codec from this partial reader trace. Planning owner must reconcile the frozen handoff before implementation.
