# SPEC-038 exhaustive native literal dispositions

Evidence base: identity-pinned build-12340 PE SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, complete
cached LLVM 18.1.3 `.text` disassembly SHA-256
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`, and
`.upstream/native-12340/spec-038/*-all-literals.txt`. The extractor queried all
14 owned opcode values across the full literal cross-reference index. It reports
109 instruction-level immediate hits; hits are navigation candidates, not proof.

## Positive wire evidence

- S→C registration and clear table: `CGAuctionHouse__InitializeGame`
  (`0x005A0BA0..0x005A0DF6`) registers exactly these nine receiver rows at
  `ClientServices__SetMessageHandler` call sites: `0x0255` →
  `CGAuctionHouse__OnAuctionHello` (`0x0059FF40`), `0x025B` →
  `CGAuctionHouse__OnAuctionCommandResult` (`0x0059FFB0`), `0x025C` →
  `CGAuctionHouse__OnAuctionList` (`0x0059E160`), `0x025D` →
  `CGAuctionHouse__OnAuctionList` (`0x0059E480`), `0x0265` →
  `CGAuctionHouse__OnBidderAuctionList` (`0x0059ECD0`), `0x025E` →
  `CGAuctionHouse__OnBidderNotification` (`0x005A0480`), `0x025F` →
  `CGAuctionHouse__OnOwnerNotification` (`0x005A0790`), `0x028D` →
  `CGAuctionHouse__OnAuctionRemovedNotification` (`0x005A0AC0`), and `0x0490` →
  `CGAuctionHouse__OnOwnerPendingSalesList` (`0x0059E880`). Matching clear calls
  are in `CGAuctionHouse__ShutdownGame` (`0x0059E090..0x0059E160`). The retained
  initialization/shutdown instructions establish runtime receiver membership;
  the body traces are in `native-cases.md`.
- C→S client sender instructions: `0x0255` `CGPlayer_C__TalkToAuctioneer`
  (`0x006D2640`); `0x0258` `Script_QueryAuctionItems` (`0x0059BCF0`);
  `0x0259` `CGAuctionHouse__GetOwnerList` (`0x0059CC50`); `0x025A`
  `Script_PlaceAuctionBid` (`0x0059DA40`); `0x0264`
  `CGAuctionHouse__GetBidderList` (`0x0059CE50`); `0x048F`
  `CGAuctionHouse__GetOwnerList` (`0x0059CC50`) and
  `CGAuctionHouse__GetOwnerListPendingSales` (`0x0059CD90`). The 0x0259 owner
  request's 0x048F side effect is a separate GUID-only pending-sales request.
  Field order is documented in `native-cases.md`.

## Complete hit accounting

Lists below enumerate every raw hit address from the named cached report. Positive
wire/lifecycle addresses are separated; every remaining address is a reviewed
numeric collision in its full instruction context. The dominant collision
classes are integer comparisons/arithmetic and stack/allocation sizes, UI error
IDs passed to `CGGameUI__DisplayError` (`0x005216F0`), script event IDs passed to
`FrameScript_SignalEvent` (`0x0081B530`), data/table selectors, and unrelated
subsystem constants. None of the remaining hits establishes an auction send,
registration, or message read. Specifically, `0x0051D792` is passed to
`FrameScript_SignalEvent`, `0x005AC304` is an argument to `SStrDupA`
(`0x0076F9E0`), and `0x006D57E4` is passed to `CGGameUI__DisplayError`; these
three `0x0255` literal collisions are not packet paths. The two `0x025D` hits at
`0x006DA416` and `0x006DA486` call `FrameScript_SignalEvent`, not the owner-list
receiver. The raw reports preserve instruction text for each address.

| Opcode | Total hits | Positive wire/lifecycle hits | Remaining reviewed non-packet hit addresses |
| --- | ---: | --- | --- |
| `0x0255` | 6 | `0x0059E092` clear; `0x005A0BAA` register; `0x006D2649` client sender | `0x0051D792`, `0x005AC304`, `0x006D57E4` |
| `0x0258` | 24 | `0x0059C019` client sender | `0x00474FEC`, `0x0048112E`, `0x004813DE`, `0x004A857E`, `0x004A8FF8`, `0x004F2502`, `0x005218E8`, `0x0052B0DD`, `0x0052B128`, `0x00533743`, `0x0054F148`, `0x00584C02`, `0x005B3143`, `0x005B368D`, `0x00769E90`, `0x0076A37A`, `0x0076ACC3`, `0x0078DFD6`, `0x007E9149`, `0x009CD86A`, `0x009CD93A`, `0x009CD99A`, `0x009D2750` |
| `0x0259` | 8 | `0x0059CC9A` client sender | `0x004DFE0B`, `0x005218F7`, `0x0058AB5F`, `0x005B321F`, `0x005B3473`, `0x005B3766`, `0x0073F2F9` |
| `0x025A` | 3 | `0x0059DC91` client sender | `0x00521906`, `0x005B347F` |
| `0x025B` | 4 | `0x0059E09C` clear; `0x005A0BBA` register | `0x00521915`, `0x005D3142` |
| `0x025C` | 9 | `0x0059E0A6` clear; `0x005A0BCA` register | `0x00521924`, `0x00537D8E`, `0x0057CAC1`, `0x005B0647`, `0x0066C483`, `0x006E5B75`, `0x007DA475` |
| `0x025D` | 6 | `0x0059E0B0` clear; `0x005A0BDA` register | `0x00521933`, `0x005B0667`, `0x006DA416`, `0x006DA486` |
| `0x025E` | 20 | `0x0059E0C4` clear; `0x005A0BFA` register | `0x00521942`, `0x0053EC1B`, `0x005427CA`, `0x0067BC11`, `0x0067C2B1`, `0x0067C911`, `0x0067CFA1`, `0x0067D641`, `0x0067DD61`, `0x0067E2B1`, `0x0067E911`, `0x0067EE51`, `0x0067F391`, `0x0067F933`, `0x0067FFFA`, `0x006805A1`, `0x00680AF1`, `0x00680F43` |
| `0x025F` | 5 | `0x0059E0CE` clear; `0x005A0C0D` register | `0x00521951`, `0x00540197`, `0x008482EA` |
| `0x0264` | 7 | `0x0059CE67` client sender | `0x00433668`, `0x00521A08`, `0x006DAB27`, `0x00763816`, `0x0089E806`, `0x0099BD96` |
| `0x0265` | 4 | `0x0059E0BA` clear; `0x005A0BEA` register | `0x00521A17`, `0x006DAB07` |
| `0x028D` | 4 | `0x0059E0D8` clear; `0x005A0C1D` register | `0x005215E5`, `0x0080CB1E` |
| `0x048F` | 4 | `0x0059CCE6`, `0x0059CDC4` client senders | `0x0071CA19`, `0x00959D7E` |
| `0x0490` | 5 | `0x0059E0E2` clear; `0x005A0C2D` register | `0x0044FA1B`, `0x0050D903`, `0x005A0B10` |

The counts sum to 109. Literal hits include arithmetic immediates, local UI
selectors, collision values, and lifecycle arguments; the evidence is the
reviewed instruction dataflow and direct handler/sender paths, not a numeric
match. Native reports are reproducible using the cached full `.text` index and
`extract-message-evidence.py`; source comparisons and exact body contracts remain
in `native-cases.md`.
