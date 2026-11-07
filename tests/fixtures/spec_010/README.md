# SPEC-010 opcode catalog fixture

`catalog.tsv` records each build-12340 candidate numeric slot, canonical name,
direction claims, review-only source findings, and codec state. It is an
independent metadata expectation for public catalog tests. Source findings are
fixture documentation only, not runtime catalog/API state. This is not packet
bytes, a native capture, or proof that every candidate is admitted by the client.
Rows `0x040C CMSG_SET_GRANTABLE_LEVELS` and `0x040E CMSG_REFER_A_FRIEND`
remain in this fixture as documentation-only reviewed candidates; neither has a
runtime opcode record or resolver success. Their candidate direction/name data
is not proof of native runtime membership.

SPEC-067 updates only `0x0080 UMSG_UPDATE_GROUP_MEMBERS`, `0x0094
UMSG_UPDATE_GUILD`, `0x02C0 UMSG_DELETE_GUILD_CHARTER`, and `0x04FE
UMSG_UPDATE_GROUP_INFO` from `CatalogOnly` to `ReviewedCatalogOnly`. Their
candidate names and numeric slots remain visible, both direction claims remain
unresolved, and codecs remain unimplemented. The review is bounded to the
recorded build-12340 evidence; metadata does not assert native runtime membership
or create a packet/body fixture.

The 1,310 candidate canonical numeric/name pairs were compared against AzerothCore's
`enum Opcodes : uint16` in `src/server/game/Server/Protocol/Opcodes.h` at
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Overlapping gtker names were
compared against `opcode_to_name` and Wrath directional dispatch at
`c649e09477528a36472f8c05baff60c0fc7db4d6`; source-name differences remain
research findings only, not runtime aliases. Direction and research-only source-finding columns retain the reviewed snapshot
in `specs/COVERAGE.md`, including unresolved MSG candidates and the
teleport/calendar disputes. Codec-state columns track actual
later delivery: SPEC-014/015 and fourteen reviewed SPEC-016 payloads are marked
implemented. SPEC-017 adds25 query/inspect rows; SPEC-019 adds24 movement rows
with47 reviewed directions (23 bidirectional,034A server-only).034A's native
receiver corrects prior catalog-only label; absent gtker/AC body remains explicit.
BOOTME remains codec-free with `ReviewedCatalogOnly` evidence
from SPEC-016's bounded native endpoint review. SPEC-024 adds ten implemented
vehicle-body rows and three more `ReviewedCatalogOnly` dispositions after source
and native review. SPEC-026 marks A9 implemented with `CorrectionRequired`
evidence (native selector-1 and POSITION-width overrides) and AA implemented
with `LayoutCandidate` evidence; both retain their reviewed S→C catalog claims. This differs from `CatalogOnly`, which merely records absence
of a matching gtker declaration. Neither catalog-only status is codec coverage. SPEC-037 marks all twelve trade
rows (`0x0116–0x0121`) implemented after native/source review; the independent
codec-status snapshot changes do not alter their catalog direction/evidence columns. SPEC-039's 13 mail opcode slots (14 directions, including both `0x0284` directions) are now synchronized to their existing typed codecs and owner fixtures. SPEC-042 has codecs for 55 opcode slots across 61 direction-specific contracts: `0x006E`–`0x006F`, `0x0071`–`0x0074`, `0x0076`–`0x007F`, `0x013F`, `0x01D5`, `0x0214`, `0x027E`–`0x0280`, `0x0286`, `0x028E`–`0x028F`, `0x0292`, `0x02CB`–`0x02CD`, `0x02E8`, `0x02F2`, `0x02FA`, `0x031D`–`0x0322`, `0x032B`, `0x033B`, `0x0371`, `0x038E`, `0x0396`–`0x0397`, `0x03AE`, `0x03C6`, `0x03DD`–`0x03DF`, `0x03F6`, `0x0408`, `0x0411`, `0x047C`, `0x04EB`, and `0x0506`. Bidirectional codecs cover `0x01D5`, `0x0321`, `0x0322`, `0x03C6`, and `0x04EB`; `0x03AE` and `0x03DF` have S→C codecs only. Three slots (`0x0070`, `0x0075`, `0x0415`) have reviewed catalog-only/nonblocking dispositions. Two additional direction dispositions (C→S for `0x03AE` and `0x03DF`) are reviewed catalog-only/nonblocking, with no body claims. `0x03C6` and six other active-handler messages have valid empty bodies; native EOF behavior remains untraced. All 58 opcode rows and candidate directions have completed native/source review; 1,561 literal hits are classified. The archived spec and [review dossier](../../../docs/evidence/spec-042-review.md) record contracts, discrepancies, limits, and fixture IDs. The last recorded `make check` predates the empty-handler additions and was not rerun; hosted CI and fuzz infrastructure remain unavailable. SPEC-045 adds 40 independently recorded `Implemented` codec states in both-direction catalog resolution and preserves five rows as `Unimplemented`: `0x00A8`, `0x03A0`, `0x03A1`, `0x03B0`, and `0x03D4`. SPEC-046 adds 28 implemented guild opcode slots, moves the three guild `MSG` rows (`0x01F1`, `0x03FD`, `0x03FF`) from unresolved direction review to catalogued both-directions, and marks `0x0081 CMSG_GUILD_CREATE` `ReviewedCatalogOnly` while leaving its codec unimplemented. Native/source review and reasons are in the [SPEC-046 dossier](../../../docs/evidence/spec-046-review.md). SPEC-047 adds 12 implemented codec states and updates the three guild-bank `MSG` rows (`0x03EE`, `0x03FE`, `0x040A`) from unreviewed candidates to catalogued both-directions after native review. The earlier independent status snapshot records 770 implemented and 540 unimplemented rows. SPEC-052 adds 31 implemented slots / 32 directional codecs; native evidence resolves both `0x0377` directions and promotes twelve native-admitted rows from source-only `CatalogOnly` to `LayoutCandidate`. SPEC-053 adds 27 implemented catalog states for its 27 codec-bearing rows; `0x0515` changes from `CatalogOnly`/`Unimplemented` to `LayoutCandidate`/`Implemented` after native handler review, and `0x036B` remains reviewed catalog-only/unimplemented. SPEC-056 adds `0x04AB SMSG_CLIENTCACHE_VERSION` as one implemented S→C codec after native dispatch and u32-read review. SPEC-057 synchronizes 15 catalog codec statuses for its 22 reviewed directions; `0x0329` now claims both directions, with separate client/server resolver coverage. Its prior `DirectionReviewRequired` evidence marker is corrected to `CorrectionRequired` for the generated Bool32/raw-word discrepancy. SPEC-058 marks both Warden outer-body codecs (`0x02E6` S→C and `0x02E7` C→S) implemented, with direction-width and resolver checks; its body remains opaque and makes no inner-command or crypto claim. SPEC-059 marks 20 additional slots implemented, completing all 21 admitted directions while preserving five codec-free catalog-only rows as unimplemented; SPEC-068 gives all five bounded `ReviewedCatalogOnly` dispositions, without changing direction or codec state. SPEC-065 adds the native-evidenced one-byte C→S codecs for `0x0508` and `0x0509`; wowdecomp spellings remain source aliases only. SPEC-066 implements native-evidenced bodies for `0x050D`–`0x0512`; its five other rows remain unimplemented with bounded `ReviewedCatalogOnly` dispositions from SPEC-068. Public tests cover all six codecs, frame integration, and known-unimplemented versus wrong-direction candidate resolution. SPEC-064 implements native-evidenced `0x0015 SMSG_CHECK_FOR_BOTS` as one S→C codec; its 16-byte literal is synthetic, and native short-input/suffix/EOF policy remains unclaimed. SPEC-068 marks `0x04CD SMSG_MULTIPLE_PACKETS`, `0x01F6 SMSG_COMPRESSED_UPDATE_OBJECT`, `0x02FB SMSG_COMPRESSED_MOVES`, and `0x051E SMSG_MULTIPLE_MOVES` implemented with typed composition dispatch. The current runtime catalog has 1,308 records: 1,018 implemented and 290 unimplemented. The two documentation-only candidates remain in this 1,310-row fixture but are excluded from runtime counts. These counts describe codec availability, not proof that every remaining catalog candidate is a native message.

`tests/spec_010.rs` compares every runtime row against the public production
catalog, separately checks the two documentation-only fixture rows are runtime
holes, checks each candidate value and name once, and exercises width,
direction, unknown source-only sentinel/extension values, and
unresolved-state behavior. NULL/NUM and TC9 reference labels have no runtime
records or extension-specific status.
