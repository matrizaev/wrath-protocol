# SPEC-044: Chat, emotes, notices, and user lists

Status: **implementation, complete native/source audit, and mandatory local gates complete; ready for independent review**.

Target unmodified WoW 3.3.5a build 12340. Owner covers 26 world opcode slots.
24 admitted directions have typed codecs; `0x032D` and `0x03B2` are reviewed
catalog-only/nonblocking and have no body codec. SPEC-071's earlier codec
work is now adopted only where owner-spec review below and its linked source
dossiers establish this contract; SPEC-071 remains a separate historical slice.

Prerequisite: [SPEC-043](SPEC-043-social-contacts-and-who.md).
Numeric implementation order remains binding.

## Scope and final row dispositions

| Opcode | Message / alias | Direction | Final contract / disposition | Rust type or evidence |
| --- | --- | --- | --- | --- |
| `0x008C` | `CMSG_GUILD_DEMOTE` | C→S | one CString name | `CmsgGuildDemote` |
| `0x0095` | `CMSG_MESSAGECHAT` | C→S | raw u32 type/language; target CString required for types 7/17, optional for type 47; message CString | `CmsgMessageChat` |
| `0x0096` | `SMSG_MESSAGECHAT` | S→C | common prefix and native route/target/count branches; optional achievement tail; channel CString max 128 wire bytes | `SmsgMessageChat` |
| `0x0097` | `CMSG_JOIN_CHANNEL` | C→S | u32 ID, two raw u8 fields, two CStrings | `CmsgJoinChannel` |
| `0x0098` | `CMSG_LEAVE_CHANNEL` | C→S | u32 ID and CString | `CmsgLeaveChannel` |
| `0x0102` | `CMSG_EMOTE` | C→S | one raw u32 | `CmsgEmote` |
| `0x0103` | `SMSG_EMOTE` | S→C | raw u32 plus full GUID | `SmsgEmote` |
| `0x0104` | `CMSG_TEXT_EMOTE` | C→S | two raw u32 words plus full GUID | `CmsgTextEmote` |
| `0x0105` | `SMSG_TEXT_EMOTE` | S→C | GUID, two u32 words, counted name | `SmsgTextEmote` |
| `0x01CB` | `SMSG_NOTIFICATION` | S→C | CString max 4096 wire bytes including NUL | `SmsgNotification` |
| `0x0219` | `SMSG_CHAT_WRONG_FACTION` | S→C | valid empty body | `SmsgChatWrongFaction` |
| `0x0225` | `CMSG_CHAT_IGNORED` / native `CMSG_CHAT_REPORT_IGNORED` | C→S | full GUID plus raw u8 | `CmsgChatIgnored`; native name is catalog alias |
| `0x0291` | `SMSG_CHAT_SERVER_MESSAGE` / `SMSG_SERVER_MESSAGE` | S→C | raw u32 ID plus CString max 1024 wire bytes | `SmsgServerMessage`; alias shares opcode |
| `0x0299` | `SMSG_CHAT_NOT_IN_PARTY` | S→C | one raw u32 | `SmsgChatNotInParty` |
| `0x02A9` | `SMSG_CHAT_PLAYER_NOT_FOUND` | S→C | CString max 305 wire bytes | `SmsgChatPlayerNotFound` |
| `0x02FD` | `SMSG_CHAT_RESTRICTED` | S→C | one raw u8; preserve all octets | `SmsgChatRestricted` |
| `0x032D` | `SMSG_CHAT_PLAYER_AMBIGUOUS` | catalog direction S→C | reviewed catalog-only/nonblocking; native body branch has no opcode registration evidence | no body type; see catalog-only review |
| `0x0331` | `CMSG_CHAT_FILTERED` | C→S | full GUID on native guarded type-7 send branch | `CmsgChatFiltered` |
| `0x0332` | `SMSG_EXPECTED_SPAM_RECORDS` | S→C | raw count with native signed loop branch; positive count CStrings | `SmsgExpectedSpamRecords` |
| `0x033A` | `SMSG_DEFENSE_MESSAGE` | S→C | area u32, byte-count u32, counted NUL text | `SmsgDefenseMessage` |
| `0x033D` | `SMSG_MOTD` | S→C | raw signed-branch count; selected CStrings max 100 wire bytes each | `SmsgMotd` |
| `0x03B2` | `CMSG_GM_WHISPER` | catalog direction C→S | reviewed catalog-only/nonblocking; no admitted native body contract | no body type; see catalog-only review |
| `0x03B3` | `SMSG_GM_MESSAGECHAT` | S→C | shared native chat parser with GM-only default-route sender name | `SmsgGmMessageChat` |
| `0x03F0` | `SMSG_USERLIST_ADD` | S→C | GUID, two raw flags, raw u32 count, channel CString max 128 wire bytes | `SmsgUserlistAdd` |
| `0x03F1` | `SMSG_USERLIST_REMOVE` | S→C | GUID, raw flag, raw u32 count, channel CString max 128 wire bytes | `SmsgUserlistRemove` |
| `0x03F2` | `SMSG_USERLIST_UPDATE` | S→C | GUID, two raw flags, raw u32 count, channel CString max 128 wire bytes | `SmsgUserlistUpdate` |

The [final evidence dossier](../../docs/evidence/spec-044-review.md) records pinned
source revisions, native function/registration locators, selected field tables,
source comparisons, catalog-only adjudications, and trace limits. The detailed
chat/emote route comparisons and named branch predicates are in the
[SPEC-071 source-review record](../../docs/evidence/spec-071-emote-review.md), now
cross-referenced as evidence for the canonical owner rather than as owner
completion.

## Wire invariants

- `CMSG_MESSAGECHAT` keeps raw u32 type/language. Native requires target CString
  for types 7 and 17. Type 47 has two native send paths: direct path omits target;
  throttled queue includes target then message. Other raw values have no target
  field and are not narrowed to an enum or application policy. A type-47 body
  ending after its first CString is ambiguous: it may be a direct message or a
  queued-form truncation after target, so decoder treats it as message-only.
- `SMSG_MESSAGECHAT` and `SMSG_GM_MESSAGECHAT` are distinct server message
  opcodes sharing native `ChatMessageReceived`. The common prefix is
  `u8 type, u32 language, u64 sender, u32 flags`. Native route selection
  controls counted sender/target names, channel CString, target GUID and text.
  A u32 achievement suffix is present for types `0x30` and `0x31`. GM default
  routes include counted GM sender name; specialized monster, foreign-whisper,
  battleground and achievement routes omit that GM-only name. In particular,
  foreign whisper `0x08`, battleground `0x24..=0x26`, and achievement
  `0x30..=0x31` are independently fixture-tested. Achievement routes still
  carry their u32 ID after the tag.
- Native GUID masks control conditional target names; implementation preserves
  full GUIDs and follows the exact tested predicates, including the monster
  special high-GUID suppression. It does not copy wowm `NamedGuid`'s different
  nonzero-GUID/name rule or AzerothCore's broader monster predicate.
- `SMSG_TEXT_EMOTE` native reader consumes the declared name count but does not
  establish count/NUL or packet EOF behavior. Codec retains which of two
  evidenced count conventions was decoded: content length plus following NUL,
  or NUL-inclusive length. Names remain raw bytes.
- `SMSG_CHAT_RESTRICTED` preserves every raw octet. Native performs defined
  UI actions only for values 0–3; other values are not wire-invalid.
- `SMSG_MOTD` preserves raw u32 count. Native signed comparison selects zero
  lines for zero or high-bit counts. Positive counts must be feasible against
  remaining bytes before allocation/iteration. Construction requires line
  count consistent with raw count; `raw_line_count()` exposes the exact raw word
  after decoding, including distinct high-bit values.
- Native inbound bounded CStrings retain each `GetString` destination size
  including NUL: notification 4096 bytes, server-message text 1024, player-not-
  found name 305, MOTD lines 100, and user-list/chat channel names 128. Encoders
  reject larger strings too. Outbound client CStrings have no such receiver
  buffer limit inferred from these paths. `SMSG_EXPECTED_SPAM_RECORDS` likewise
  uses 512-byte per-record capacity. These are traced native helper boundaries,
  not application-selected caps.
- User-list member counts and flags are scalar metadata, not list lengths in
  these bodies; preserve raw values, including maximum u32. No gameplay count
  or eligibility validation is applied.
- `SMSG_DEFENSE_MESSAGE` reads area u32, declared byte count u32, then exactly
  that span. Native does not validate its NUL/count relation; pinned wowm
  `SizedCString` writer counts the final NUL, while no matching AzerothCore
  writer was found. Local `WireSizedNul` follows that convention and rejects
  zero counts, missing final NUL, truncated declared spans, and complete-body
  trailing bytes.
- `CMSG_CHAT_IGNORED` is the pinned catalog spelling at `0x0225`; native calls
  the same numeric message `CMSG_CHAT_REPORT_IGNORED` and writes GUID plus one
  raw octet. The 1.12 GUID-only declaration is not the Wrath contract.
- Native active `SMSG_CHAT_WRONG_FACTION` handler performs its defined UI action
  without reading fields; matching AzerothCore sender emits zero body bytes.
  This establishes an empty body, not native suffix policy.
- The `0x032D` body-looking switch branch is not treated as a registered active
  wire handler: static native registration review has no `0x032D` row. Its
  CString lead and unused AzerothCore writer were adjudicated before retaining
  the row as catalog-only. This is bounded to build 12340 and does not claim
  universal nonexistence.

Every decoder validates untrusted bytes at the shared codec boundary, bounds
count-driven work by available input, uses typed errors, and rejects trailing
bytes in complete-body APIs. Native routines often do not establish EOF policy;
that strict suffix behavior is local complete-body API policy. No packet frame,
socket, runtime/session, gameplay policy, chat permission, normalization, or
application model is owned here.

## Implementation and test record

Canonical modules are under `src/world/messages/chat/`;
`tests/spec_044.rs` contains 39 focused public tests. These include the
`gm_message_chat_rejects_sender_name_count_that_overlaps_route_and_message_suffix`
regression and `defense_message_rejects_trailing_bytes_and_malformed_sized_nul_counts`,
plus `motd_exposes_distinct_negative_raw_count_words_after_decode`
for fixtures `S044-033D-SC-MOTD-HIGHBIT-COUNT` and
`S044-033D-SC-MOTD-HIGHBIT-MAX-COUNT` (`0x80000000` and `0xFFFFFFFF`).
Independent fields in
`CmsgGuildDemote`, `CmsgJoinChannel`, `CmsgLeaveChannel`, and
`SmsgDefenseMessage` are publicly constructible and observable; `SmsgMotd` also
exposes its coupled raw count through `raw_line_count()`. Validated string
newtypes retain their own invariants. The fixture dossier
[`tests/fixtures/spec_044/README.md`](../../tests/fixtures/spec_044/README.md)
indexes 71 independent valid exact-byte body files plus six malformed regression
fixtures: one GM-count overlap and five defense-message boundary/count cases.
Coverage includes both directions,
conditional chat/GM routes (including GM foreign-whisper, every battleground
selector, and both achievement selectors), both Battle.net CMSG_MESSAGECHAT
forms, strings/count forms, raw/max scalars, all 256 chat restriction octets,
signed count cases, empty-body handling, truncation, forbidden suffixes, and
arbitrary-input decoder tests. Native `GetString`
capacity boundaries (including max-plus-one rejection) are tested for each
bounded inbound CString field. Fixtures are not captures; no fuzz assurance is
claimed because approved fuzz infrastructure is unavailable.

No production dependency, generator, application adapter, or alternate codec
engine was added. Shared reader/writer and wire-string helpers are reused. Mandatory local gates pass: nightly format check, all-target/all-feature Clippy,
all-feature tests/doctests, warning-denied rustdoc, and `make check`; direct
architecture tests pass too.
Coverage and status are recorded in [PLAN.md](../PLAN.md),
[COVERAGE.md](../COVERAGE.md), and [docs/bootstrap.md](../../docs/bootstrap.md).
Native EOF policy, live-client captures, hosted CI, and fuzz execution remain
unavailable and are not compatibility claims.
