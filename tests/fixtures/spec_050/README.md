# SPEC-050 independent body fixtures

Hand-authored independent body literals for completed SPEC-050 codecs and
reviewed build-12340 contracts. Files contain bodies without frames or captures.
Primary per-row evidence and limitations are in
[`docs/evidence/spec-050-review.md`](../../../docs/evidence/spec-050-review.md);
SPEC-070/SPEC-071 dossiers retain supplemental earlier trace locators. Public
tests are in [`tests/spec_050.rs`](../../spec_050.rs). Large IDs exercise wire
widths and do not assert client content membership.

| Fixture ID | File | Bytes | Message/direction | Expected representation |
| --- | --- | ---: | --- | --- |
| `REP-VISIBLE-00` | `visible-zero.hex` | 4 | `SMSG_SET_FACTION_VISIBLE`, S→C, `0x0123` | List index 0. |
| `REP-VISIBLE-127` | `visible-127.hex` | 4 | `SMSG_SET_FACTION_VISIBLE`, S→C, `0x0123` | List index 127. |
| `REP-VISIBLE-128` | `visible-128.hex` | 4 | `SMSG_SET_FACTION_VISIBLE`, S→C, `0x0123` | List index 128; no application cap. |
| `REP-VISIBLE-32` | `visible-32.hex` | 4 | `SMSG_SET_FACTION_VISIBLE`, S→C, `0x0123` | List index 257; corrected u32 width. |
| `REP-VISIBLE-MAX-MINUS-ONE` | `visible-max-minus-one.hex` | 4 | `SMSG_SET_FACTION_VISIBLE`, S→C, `0x0123` | Raw index `u32::MAX - 1`. |
| `REP-WATCH-NONE` | `watch-none.hex` | 4 | `CMSG_SET_WATCHED_FACTION`, C→S, `0x0318` | Raw `u32::MAX` no-watched-faction sentinel. |
| `REP-ATWAR-ZERO` | `atwar-zero.hex` | 5 | `CMSG_SET_FACTION_ATWAR`, C→S, `0x0125` | List index 257, false byte 0. |
| `REP-ATWAR-ONE` | `atwar-one.hex` | 5 | `CMSG_SET_FACTION_ATWAR`, C→S, `0x0125` | List index 257, canonical true byte 1. |
| `REP-ATWAR-RAW` | `atwar-raw.hex` | 5 | `CMSG_SET_FACTION_ATWAR`, C→S, `0x0125` | List index 257, raw noncanonical true byte 2. |
| `REP-ATWAR-FF` | `atwar-ff.hex` | 5 | `CMSG_SET_FACTION_ATWAR`, C→S, `0x0125` | List index 257, raw noncanonical true byte `0xFF`. |
| `REP-ATWAR-SERVER-RAW` | `atwar-server-raw.hex` | 5 | `SMSG_SET_FACTION_ATWAR`, S→C, `0x0313` | Index 257, raw state bits `0x02`; native handler tests bit `0x02`. |
| `REP-INACTIVE-RAW` | `inactive-raw.hex` | 5 | `CMSG_SET_FACTION_INACTIVE`, C→S, `0x0317` | List index 257, raw noncanonical true byte `0xFF`. |
| `REP-STANDING-EMPTY` | `standing-empty.hex` | 9 | `SMSG_SET_FACTION_STANDING`, S→C, `0x0124` | Bonus bits `0x3F800000`, false rank-change byte, zero records. |
| `REP-STANDING-32` | `standing-32.hex` | 17 | `SMSG_SET_FACTION_STANDING`, S→C, `0x0124` | Bonus 0, rank-change 1, count 1, index 257, standing bits `0xFFFFF448` (-3000). |
| `REP-STANDING-TWO-RAW` | `standing-two-records.hex` | 25 | `SMSG_SET_FACTION_STANDING`, S→C, `0x0124` | Unequal indices 0/128 and standing words `u32::MAX`/`0x80000000`. |
| `REP-STANDING-RANK-02` | `standing-rank-byte-02.hex` | 9 | `SMSG_SET_FACTION_STANDING`, S→C, `0x0124` | Raw `any_rank_increased` octet `0x02`; native nonzero test is not Bool validation. |
| `REP-STANDING-RANK-FF` | `standing-rank-byte-ff.hex` | 9 | `SMSG_SET_FACTION_STANDING`, S→C, `0x0124` | Raw `any_rank_increased` octet `0xFF`; preserved on read/write. |
| `REP-FORCED-EMPTY` | `forced-empty.hex` | 4 | `SMSG_SET_FORCED_REACTIONS`, S→C, `0x02A5` | Zero reactions. |
| `REP-FORCED-32` | `forced-32.hex` | 12 | `SMSG_SET_FORCED_REACTIONS`, S→C, `0x02A5` | Count 1, base faction ID `0x00012345`, raw rank 4. |
| `REP-FORCED-TWO-RAW` | `forced-two-records.hex` | 20 | `SMSG_SET_FORCED_REACTIONS`, S→C, `0x02A5` | Two base IDs `u32::MAX`/256 and distinct raw rank words. |
| `REP-INIT-ZERO` | `initialize-count-zero.hex` | 4 | `SMSG_INITIALIZE_FACTIONS`, S→C, `0x0122` | Count 0, no records. |
| `REP-INIT-ONE` | `initialize-count-one.hex` | 9 | `SMSG_INITIALIZE_FACTIONS`, S→C, `0x0122` | Count 1, flag `0x40`, standing bits `0x12345678`. |
| `REP-INIT-128-ZEROS` | `initialize-count-128-zero-records.hex` | 644 | `SMSG_INITIALIZE_FACTIONS`, S→C, `0x0122` | Count 128, 128 zero-valued five-byte records; structural fixture, not capture or native cap. |
| `XP-LOG-KILL-RAW-FLOAT` | `xp-gain-kill-raw-float.hex` | 22 | `SMSG_LOG_XPGAIN`, S→C, `0x01D0` | Selector zero, full GUID, kill fields, NaN payload bits, true recruit flag. |
| `XP-LOG-UNKNOWN-NONZERO` | `xp-gain-unknown-nonzero.hex` | 14 | `SMSG_LOG_XPGAIN`, S→C, `0x01D0` | Unknown selector `0xFE` takes native nonzero branch; no kill tail. |
| `XP-LOG-REFER-A-FRIEND-RAW-02` | `xp-gain-recruit-raw-02.hex` | 14 | `SMSG_LOG_XPGAIN`, S→C, `0x01D0` | Non-kill body with raw recruit-a-friend byte `0x02`; native nonzero semantics, no Bool validation. |
| `XP-LOG-REFER-A-FRIEND-RAW-FF` | `xp-gain-recruit-raw-ff.hex` | 14 | `SMSG_LOG_XPGAIN`, S→C, `0x01D0` | Non-kill body with raw recruit-a-friend byte `0xFF`; preserved exactly. |
| `XP-LEVELUP-ALL-WORDS` | `level-up-all-words.hex` | 56 | `SMSG_LEVELUP_INFO`, S→C, `0x01D4` | Fourteen unequal u32 words in native level/health/power/stat order. |
| `XP-EXPLORATION-ZERO` | `exploration-experience-zero.hex` | 8 | `SMSG_EXPLORATION_EXPERIENCE`, S→C, `0x01F8` | Zero area and experience words. |
| `XP-EXPLORATION-RAW` | `exploration-experience-raw.hex` | 8 | `SMSG_EXPLORATION_EXPERIENCE`, S→C, `0x01F8` | Raw area ID `0x12345678`, experience `0xDEADBEEF`. |
| `XP-EXPLORATION-MAX` | `exploration-experience-max.hex` | 8 | `SMSG_EXPLORATION_EXPERIENCE`, S→C, `0x01F8` | Maximum raw words. |
| `XP-TOGGLE-0` | `xp-toggle-zero.hex` | 1 | `SMSG_TOGGLE_XP_GAIN`, S→C, `0x04ED` | Raw disabled byte `0x00`. |
| `XP-TOGGLE-1` | `xp-toggle-one.hex` | 1 | `SMSG_TOGGLE_XP_GAIN`, S→C, `0x04ED` | Canonical enabled byte `0x01`. |
| `XP-TOGGLE-2` | `xp-toggle-raw-02.hex` | 1 | `SMSG_TOGGLE_XP_GAIN`, S→C, `0x04ED` | Raw noncanonical enabled byte `0x02`; retained without normalization. |
| `XP-TOGGLE-FF` | `xp-toggle-raw-ff.hex` | 1 | `SMSG_TOGGLE_XP_GAIN`, S→C, `0x04ED` | Raw noncanonical enabled byte `0xFF`; retained without normalization. |

All fixtures are hand-authored body literals independent of codec output.
Public tests compare decoded values and separately constructed writes, exact
lengths, every strict prefix, trailing bytes, count feasibility, raw unknown
selector/flag preservation, and arbitrary byte inputs. The 128-record body is
AzerothCore's standard output count, not a native parser limit. Arbitrary-input
tests do not constitute fuzz assurance.

## Two-source and native evidence

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`: faction and XP
  `wowm` declarations plus Wrath codecs were inspected. `Faction<u16>` in
  visible/standing/request/forced-reaction declarations is wrong for these
  build-12340 paths; `FactionStanding` and `ForcedReaction` codecs use eight-byte
  entries. wow_messages' strict Bool for the standing rank octet is overridden
  by native u8 read/nonzero-use evidence (ORACLE-050-STANDING-RANK-RAW-OCTET).
  The XP codec enum accepts only 0/1 and uses strict Bool for the final
  recruit-a-friend byte; native reads both as raw u8 and branches/tests
  zero/nonzero. Local codecs preserve every selector and toggle octet. The
  level codec narrows its u32 read to u8; this codec preserves the native u32
  word. The wowm/generated `SMSG_TOGGLE_XP_GAIN` declaration is empty, while
  native `OnPlayerEvent` registers a receiver that reads one u8.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `ReputationMgr.cpp::{SendInitialReputations,SendVisible,SendState,SendForceReactions}`
  writes native-selected u32 widths and five-/eight-byte records; `SendState`
  writes a canonical 0/1 rank-indicator byte, not an input-validity rule;
  `CharacterHandler.cpp::{HandleSetFactionAtWar,HandleSetFactionInactiveOpcode,HandleSetWatchedFactionOpcode}`
  reads u32 indices and raw u8 toggles; `PlayerMisc.cpp::SendExplorationExperience`
  writes area and experience u32s; `Player.cpp::SendLogXPGain` writes
  conditional 22-/14-byte bodies with canonical recruit-a-friend 0/1;
  `MiscPackets.cpp::LevelUpInfo::Write` emits fourteen u32 words. Application
  behavior and AzerothCore's normal 128-entry table do not constrain codec
  validity.
- Native build-12340 evidence identifies the `SMSG_EXPLORATION_EXPERIENCE`
  dispatch through `OnPlayerEvent` tables and its two u32 reads (see the
  progression review); the u32 count plus count × (u8,u32)
  initialization loop; u32/u32 standing and forced-reaction records; raw u8
  standing rank indicator; u32 scalar faction indices; raw request toggles;
  zero/nonzero XP selector/recruit-a-friend behavior; fourteen-u32 level-up
  body; and `SMSG_TOGGLE_XP_GAIN` registration plus one-byte read. Native
  receiver `0x0313` reads u32 plus raw u8 and tests bit `0x02`. Pinned
  AzerothCore has no operational `0x0313` writer, and pinned wow_messages has
  no `SMSG_SET_FACTION_ATWAR` body declaration; that row relies on reviewed
  native receiver evidence, not claimed two-source agreement. Exact paths,
  all-source catalog-only dispositions for `0x03F7`/`0x04EC`, and trace limits
  are in the [owner evidence review](../../../docs/evidence/spec-050-review.md).

Twelve admitted directional codecs cover twelve slots. `0x03F7` and `0x04EC`
are reviewed catalog-only metadata rows with no body fixtures. No capture-level
confirmation, native EOF policy or fuzz assurance is claimed.
