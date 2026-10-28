# SPEC-064 implementation-stage catalog evidence

This dossier records one implementation-stage catalog-only classification and the resolved native contract for `0x0015`. The latter has an independent synthetic body fixture but no codec implementation or capture. Neither entry is a final catalog disposition or a full-coverage claim.

## Evidence pins and limits

- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Build-12340 native trace for the `0x000C` implementation-stage classification was not performed. The shared contract does not require native disassembly solely to mark a row catalog-only when pinned wowdecomp has no matching handler/body path and no body layout is established.

## `0x000C CMSG_DEBUG_CHANGECELLZONE`

- Direction remains catalog metadata C→S; this evidence does not establish native sender applicability or body shape.
- wowdecomp `WoW/Source/Net/Types.h:20` names the enum value only. Search of `WoW/Source` found no matching sender, handler, reader, or writer path.
- AzerothCore `src/server/game/Server/Protocol/Opcodes.h:42` and `Opcodes.cpp:143` contain the catalog registration; the registration uses `STATUS_NEVER` and `WorldSession::Handle_NULL`, with no message reader or writer found.
- No matching `wow_messages` declaration/body codec was found.
- Disposition: implementation-stage catalog-only, no codec. Native applicability and body contract remain unresolved. Do not infer absence, empty body, or no traffic; reopen if concrete build-12340 wire evidence appears.

## Resolved native contract: `0x0015 SMSG_CHECK_FOR_BOTS`

**Evidence status: native direction and field layout resolved; typed codec implemented under canonical owner SPEC-064.** This is an admitted S→C message, not catalog-only. Native evidence establishes one fixed 16-byte opaque field. The handler compares read position with datastore size; when the read position exceeds size, it branches to common exit and returns `1` rather than returning an error. The handler does not require cursor-equals-size, so native short-input, suffix, and EOF policy remain unproven. The complete-body codec requires exactly 16 bytes and rejects trailing bytes as local API policy; it does not claim native rejection of suffixes. SPEC-068 may add this row to successful dispatch through its own typed dispatch work.

- Native client identity: PE32/i386 build-12340 SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Native registration: `0x006B995D–0x006B9964` passes handler `0x006B9670` and opcode `0x0015` to `ClientServices__SetMessageHandler` (`0x006B0B80`). `AccountDataInitializeBasicSystem` registers this message family.
- Native handler: `0x006B9670–0x006B9722` takes the message datastore, calls `CDataStore::GetArray` (`0x0047B560`) with count `0x10` into a 16-byte local array (`0x006B967A–0x006B9682`), then compares `m_read` with `m_size` (`0x006B9687–0x006B968D`). If `m_read > m_size`, it branches to common exit (`0x006B9719`), which returns `1`; this branch is not a native rejection. Otherwise it passes the array and length `0x10` to helper `0x0086FAF0` (`0x006B9693–0x006B9699`). The handler does not require cursor-equals-size. It is active: it invokes the helper, whose traced path derives/compares a 20-byte result and conditionally invokes a callback. Thus direction and the 16-byte field are established; native short-input, EOF, and suffix policy are not. Full instructions are in ignored `.upstream/native-12340/client-12340.text.disassembly.txt` at those addresses.
- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`: `WoW/Source/WowSvcs/WowSvcsClient/AccountData.cpp:518` registers `Packet_SMSG_CHECK_FOR_BOTS`; `WoW/Source/Win64/BotCheck.cpp:48–52` reads `uint8_t key[16]` using `GetArray`. This corroborates the native 16-byte read; reconstructed source is not native proof.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`: `Opcodes.h:51` / `Opcodes.cpp:152` provide catalog metadata only (`STATUS_NEVER` server opcode); no sender/writer was found.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`: no matching declaration/body codec found.
- AzerothCore `STATUS_NEVER` and absence of a writer, plus wow_messages absence, are recorded discrepancies/gaps; they do not override the higher-priority native trace. wowdecomp independently reconstructs the 16-byte read. No capture is available or claimed.
- Independent synthetic body literal `S064-0015-SC-RAW-16` is stored in `smsg-check-for-bots-raw-16.hex`: `10 32 54 76 98 BA DC FE 01 23 45 67 89 AB CD EF` (16 bytes). Expected decoded field is exactly these 16 raw octets. Values are a deliberately varied constructed pattern, not observed traffic. Public codec tests cover exact read/write/length, every strict prefix, one trailing byte, arbitrary input, and directional resolver availability; no capture is claimed.
