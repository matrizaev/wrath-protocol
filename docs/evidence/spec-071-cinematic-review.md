# SPEC-071 cinematic source review

Scope: first-login cinematic exchange and `CMSG_OPENING_CINEMATIC` applicability.
This review resolves source paths for the four SPEC-071 cinematic candidates; it
is not a complete SPEC-116 starter-binding inventory or a compatibility claim.

Promotion note: these four codecs are now canonically owned by archived SPEC-057.
Any “provisional” wording below describes original SPEC-071 delivery status;
current wire contracts and dispositions are in the [SPEC-057 dossier](spec-057-review.md).

## Pinned sources

- Native build 12340 image SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

## First-login exchange

AzerothCore `src/server/game/Handlers/CharacterHandler.cpp`, in the first-login
path around line 893, starts the class cinematic sequence when present, otherwise
the race sequence. `CinematicMgr::StartCinematic` calls
`Player::SendCinematicStart`; `src/server/game/Entities/Player/Player.cpp` around
line 5859 writes one `uint32` sequence ID for `SMSG_TRIGGER_CINEMATIC`.
AzerothCore handlers in `src/server/game/Handlers/MiscHandler.cpp` around lines
940–951 handle `CMSG_COMPLETE_CINEMATIC` by ending the cinematic and
`CMSG_NEXT_CINEMATIC_CAMERA` by starting its camera sequence. Both handlers
consume no fields. Opcode registration is `src/server/game/Server/Protocol/Opcodes.cpp`
around lines 380–383.

The pinned wow_messages Wrath declaration gives `SMSG_TRIGGER_CINEMATIC` one
`u32` sequence value; `CMSG_NEXT_CINEMATIC_CAMERA` and
`CMSG_COMPLETE_CINEMATIC` have empty bodies. The sequence declaration's named
values are not a codec validity restriction; preserve the raw `u32` unless a
separate native validity contract proves otherwise.

Native evidence is retained in the ignored `.upstream/native-12340/` cache:

- `client-12340.text.disassembly.txt` shows registration at
  `0x006E8997..0x006E89A3`: opcode `0x00FA` maps to handler target VA
  `0x006E2E90`. At that target, `cmp $0xFA` at `0x006E2EAC` and the equal
  branch at `0x006E2EB7` route to `0x006E2F3E..0x006E2F69`; it calls the
  datastore `u32` reader `0x0047B3C0` at `0x006E2F44` and passes the value to
  `CGGameUI__StartCinematic` (`0x00528AF0`) at `0x006E2F5A`. This establishes
  native receiver direction and four-byte sequence field. The cached
  `0x006E2E90_OnPlayerEvent.asm` filename uses a Binana locator label, not a
  native symbol; wowdecomp labels its shared source routine
  `Player_C::Packet_Group_9`.
- `client-12340.text.disassembly.txt`, `Script_OpeningCinematic`
  (`0x005166F0..0x00516758`), pushes opcode `0x00F9` at `0x005166F9`,
  initializes a datastore, writes that opcode word through the u32 writer at
  `0x0047B0A0`, then passes the datastore to `ClientServices__Send` at
  `0x00516727`. No additional body-field write occurs on this path. This
  supports an empty body for the native sender path; it is static code evidence,
  not a packet capture or proof of transport framing.
- `client-12340.text.disassembly.txt`, `CGGameUI__StartCinematicCamera`
  (`0x00526370..0x005264ED`), sends `0x00FB` at `0x0052646C` through
  `ClientServices__Send` at `0x00526482` without an explicit payload-field
  write.
- `client-12340.text.disassembly.txt`, `CGGameUI__StopCinematicInternal`
  (`0x0051D7C0..0x0051D95B`), sends `0x00FC` at `0x0051D89D` through
  `ClientServices__Send` at `0x0051D8C3` without an explicit payload-field
  write.

These static paths establish the sender/receiver functions and field behavior
observed above; they do not establish packet captures, framing, EOF policy, or
that every optional UI path runs in each starter session. Native cache locators
are not proof without the instruction review recorded here.

## Row disposition

- `0x00FA` `SMSG_TRIGGER_CINEMATIC`: required for AzerothCore's normal first
  login path when a class/race sequence is configured; native and both sources
  agree on one `u32` field.
- `0x00FB` `CMSG_NEXT_CINEMATIC_CAMERA`: required response in that cinematic
  path; native sender and AzerothCore handler establish an empty body.
- `0x00FC` `CMSG_COMPLETE_CINEMATIC`: completion/skip response in that path;
  native sender and AzerothCore handler establish an empty body.
- `0x00F9` `CMSG_OPENING_CINEMATIC`: this audit-named row remains required
  regardless of traced Rustshire binding. Native `Script_OpeningCinematic`
  sends an opcode-only datastore, supporting an empty body on that sender path.
  AzerothCore registers `STATUS_NEVER`/`Handle_NULL`, and wowm has no
  declaration; neither provides a contrary layout. Deliver as a native-only
  provisional codec, without claiming two-source agreement or a Rustshire
  creation-flow invocation.

SPEC-071 provisionally implements these four rows under canonical owner
SPEC-057 in `src/world/messages/presentation/`. Independent fixtures
`S057-00F9-CS-OPENING-CINEMATIC-EMPTY`, `S057-00FA-SC-TRIGGER-CINEMATIC-U32`,
`S057-00FB-CS-NEXT-CAMERA-EMPTY`, and
`S057-00FC-CS-COMPLETE-CINEMATIC-EMPTY` are indexed in
`tests/fixtures/spec_057/README.md`; public body tests are in `tests/spec_057.rs`.
The implementation preserves raw sequence IDs and requires exact empty request
bodies. SPEC-116's complete source-binding inventory and other SPEC-071
conditional rows remain open.
