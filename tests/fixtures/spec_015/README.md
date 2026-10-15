# SPEC-015 independent byte fixtures

All payloads are synthetic, hand-constructed build-12340 body bytes, not captures or oracle-encoder output. All sizes below exclude world framing. The implementations require exact-byte reads/writes, strict-prefix rejection for each complete fixture, and trailing-byte rejection. `SMSG_INVALID_PROMOTION_CODE` is an exact local empty-body contract; native trailing-byte behavior is unknown.

| Fixture ID | Path | Opcode / direction | Size | Expected content |
|---|---|---:|---:|---|
| S015-0036-CS-CMSG_CHAR_CREATE-BASE | `cmsg-char-create.hex` | 0036 C→S | 11 | raw name X, unrecognized appearance IDs retained, outfit 0 |
| S015-0036-CS-CMSG_CHAR_CREATE-RAW-OUTFIT | `cmsg-char-create-raw-outfit.hex` | 0036 C→S | 11 | same independent values as BASE, raw outfit A5; ORACLE-015 regression |
| S015-0037-CS-CMSG_CHAR_ENUM-EMPTY | `cmsg-char-enum-empty.hex` | 0037 C→S | 0 | empty body |
| S015-0038-CS-CMSG_CHAR_DELETE-HIGH-GUID | `cmsg-char-delete.hex` | 0038 C→S | 8 | GUID F123456789ABCDEF |
| S015-003A-SC-SMSG_CHAR_CREATE-RAW-RESULT | `smsg-char-create.hex` | 003A S→C | 1 | result 81 |
| S015-003B-SC-SMSG_CHAR_ENUM-EMPTY | `smsg-char-enum-empty.hex` | 003B S→C | 1 | zero records |
| S015-003B-SC-SMSG_CHAR_ENUM-TWO-RECORDS | `smsg-char-enum-two.hex` | 003B S→C | 545 | two records; different flags, full GUIDs, float words and all 46 distinct equipment records |
| S015-003C-SC-SMSG_CHAR_DELETE-RAW-RESULT | `smsg-char-delete.hex` | 003C S→C | 1 | result FE |
| S015-003D-CS-CMSG_PLAYER_LOGIN-HIGH-GUID | `cmsg-player-login.hex` | 003D C→S | 8 | GUID F123456789ABCDEF |
| S015-0041-SC-SMSG_CHARACTER_LOGIN_FAILED-RAW-RESULT | `smsg-character-login-failed.hex` | 0041 S→C | 1 | result 7F |
| S015-01E7-SC-SMSG_INVALID_PROMOTION_CODE-EMPTY | `smsg-invalid-promotion-code.hex` | 01E7 S→C | 0 | reviewed empty body |
| S015-0236-SC-SMSG_LOGIN_VERIFY_WORLD-BASE | `smsg-login-verify-world.hex` | 0236 S→C | 20 | asymmetric raw map and float words |
| S015-02C7-CS-CMSG_CHAR_RENAME-BASE | `cmsg-char-rename.hex` | 02C7 C→S | 11 | high GUID and raw name Nm |
| S015-02C8-SC-SMSG_CHAR_RENAME-FAILURE | `smsg-char-rename-failure.hex` | 02C8 S→C | 1 | nonzero result, absent tail |
| S015-02C8-SC-SMSG_CHAR_RENAME-SUCCESS | `smsg-char-rename-success.hex` | 02C8 S→C | 12 | success, high GUID and raw name RR |
| S015-02C8-SC-SMSG_CHAR_RENAME-SUCCESS-EMPTY-NAME | `smsg-char-rename-success-empty.hex` | 02C8 S→C | 10 | success with zero GUID and valid empty name, distinct from an absent tail |
| S015-038B-SC-SMSG_REALM_SPLIT-BASE | `smsg-realm-split.hex` | 038B S→C | 11 | raw realm/state and date |
| S015-038C-CS-CMSG_REALM_SPLIT-BASE | `cmsg-realm-split.hex` | 038C C→S | 4 | raw realm ID |
| S015-0426-CS-CMSG_ALTER_APPEARANCE-BASE | `cmsg-alter-appearance.hex` | 0426 C→S | 12 | three distinct raw words |
| S015-0427-SC-SMSG_ENABLE_BARBER_SHOP-EMPTY | `smsg-enable-barber-shop.hex` | 0427 S→C | 0 | empty body |
| S015-0428-SC-SMSG_BARBER_SHOP_RESULT-BASE | `smsg-barber-shop-result.hex` | 0428 S→C | 4 | raw result 12345678 |
| S015-0473-CS-CMSG_CHAR_CUSTOMIZE-BASE | `cmsg-char-customize.hex` | 0473 C→S | 17 | high GUID, raw name and six distinct appearance bytes |
| S015-0474-SC-SMSG_CHAR_CUSTOMIZE-FAILURE | `smsg-char-customize-failure.hex` | 0474 S→C | 1 | nonzero result, absent tail |
| S015-0474-SC-SMSG_CHAR_CUSTOMIZE-SUCCESS | `smsg-char-customize-success.hex` | 0474 S→C | 18 | success data, raw name CC and appearance values |
| S015-04D9-CS-CMSG_CHAR_FACTION_CHANGE-BASE | `cmsg-char-faction-change.hex` | 04D9 C→S | 18 | high GUID, raw name and seven identifiers |
| S015-04DA-SC-SMSG_CHAR_FACTION_CHANGE-FAILURE | `smsg-char-faction-change-failure.hex` | 04DA S→C | 1 | nonzero result, absent tail |
| S015-04DA-SC-SMSG_CHAR_FACTION_CHANGE-SUCCESS | `smsg-char-faction-change-success.hex` | 04DA S→C | 19 | success data including raw race and name FF |
| S015-04F8-CS-CMSG_CHAR_RACE_CHANGE-BASE | `cmsg-char-race-change.hex` | 04F8 C→S | 18 | distinct native message, high GUID and raw identifiers |

The two-character enumeration fixture has one-byte and three-byte names. For each record the fixed portion excluding name bytes is 269 bytes; the NUL terminator adds one, so sizes are 271 and 273 bytes respectively, plus the leading count byte. Equipment slot values are distinct across every slot and across the two records. Character flags deliberately combine bits; appearance, race, class, and inventory identifiers are raw wire values and are not content-validated.

Raw outfit regression derives from native `ClientServices__RequestCharacterCreate`
(`0x006B173F–0x006B1747`), which loads input byte `+0x38` before calling byte
writer `0x0047AFE0`, and pinned AzerothCore `HandleCharCreateOpcode`
(`CharacterHandler.cpp:275–288`, `CharacterCreateInfo::OutfitId` is `uint8`).
Pinned wow_messages `cmsg_char_create.wowm:46–59` and its Wrath codec instead
specify/write constant zero and discard the read byte. ORACLE-015 records this
correction; `A5` is a synthetic raw-value case, not evidence of UI emission.
Public tests cover all 256 outfit values and structured raw names, service
success/failure branches, enumeration/equipment, malformed names/cardinality,
plus exact opcode widths, frame lengths, and wrong-direction resolution.

Mandatory source review pins and implementation findings are recorded in `../../../specs/implemented/SPEC-015-character-screen.md`; exact source paths, client addresses, AzerothCore packet functions, and layout decisions are retained there. Tests use only the literal fixture files and public codec APIs; reference checkouts are not needed.
