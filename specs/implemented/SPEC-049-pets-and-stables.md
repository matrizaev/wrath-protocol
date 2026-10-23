# SPEC-049: Pets, stables and pet talents

Status: implemented and archived. All 38 directions resolved; 33 codecs and five reviewed catalog-only dispositions.

Prerequisite: [SPEC-048](SPEC-048-petitions-and-tabards.md). This is the next numeric feature after SPEC-048.

## Scope and disposition

Own all 37 listed build-12340 world opcode slots and all 38 directions. Implement
33 typed body codecs across 32 codec-bearing slots. Keep five directions
catalog-only with no body codecs and no inferred empty-body contracts. `MSG_LIST_STABLED_PETS`
(`0x026F`) is bidirectional and has two independent layouts.

| Opcode | Message | Direction | Contract / disposition |
| --- | --- | --- | --- |
| `0x001C` | `CMSG_PETGODMODE` | C→S | Reviewed catalog-only; no sender/body codec; not an empty-body claim. |
| `0x001D` | `SMSG_PETGODMODE` | S→C | One raw u8. |
| `0x0052` | `CMSG_PET_NAME_QUERY` | C→S | u32 pet number + full u64 GUID; 12 bytes. |
| `0x0053` | `SMSG_PET_NAME_QUERY_RESPONSE` | S→C | u32 + CString + u32 + raw u8 selector + five CStrings iff selector != 0. |
| `0x0173` | `SMSG_PET_TAME_FAILURE` | S→C | One raw u8 reason. |
| `0x0174` | `CMSG_PET_SET_ACTION` | C→S | u64 GUID + one u32 pair, optional second pair; 16 or 24 bytes. |
| `0x0175` | `CMSG_PET_ACTION` | C→S | u64 pet GUID + raw u32 action word + u64 target GUID; 20 bytes. |
| `0x0176` | `CMSG_PET_ABANDON` | C→S | Full u64 pet GUID; 8 bytes. |
| `0x0177` | `CMSG_PET_RENAME` | C→S | u64 GUID + CString + raw selector + five CStrings iff nonzero. |
| `0x0178` | `SMSG_PET_NAME_INVALID` | S→C | raw u32 reason + CString + raw selector + five CStrings iff nonzero. |
| `0x0179` | `SMSG_PET_SPELLS` | S→C | u64 GUID; zero GUID removal, otherwise active fields and u8-counted spell/cooldown arrays. |
| `0x017A` | `SMSG_PET_MODE` | S→C | u64 GUID + four raw u8 state fields; 12 bytes. |
| `0x026B` | `CMSG_PET_CANCEL_AURA` | C→S | u64 GUID + raw u32 spell ID; 12 bytes. |
| `0x026F` | `MSG_LIST_STABLED_PETS` | C→S | Full u64 stable-master GUID; 8 bytes. |
| `0x026F` | `MSG_LIST_STABLED_PETS` | S→C | u64 NPC GUID + two u8 counts + count records (three u32, unbounded CString within the body, raw u8). |
| `0x0270` | `CMSG_STABLE_PET` | C→S | Full u64 stable-master GUID; exactly 8 bytes. |
| `0x0271` | `CMSG_UNSTABLE_PET` | C→S | u64 stable-master GUID + raw u32 pet number; 12 bytes. |
| `0x0272` | `CMSG_BUY_STABLE_SLOT` | C→S | Full u64 stable-master GUID; 8 bytes. |
| `0x0273` | `SMSG_STABLE_RESULT` | S→C | One raw u8 result. |
| `0x0274` | `CMSG_STABLE_REVIVE_PET` | C→S | Reviewed catalog-only; ACore stub is not an empty-body contract. |
| `0x0275` | `CMSG_STABLE_SWAP_PET` | C→S | u64 stable-master GUID + raw u32 pet number; 12 bytes. |
| `0x0279` | `CMSG_REQUEST_PET_INFO` | C→S | Empty body, active native sender. |
| `0x02AF` | `SMSG_PET_BROKEN` | S→C | Empty body, active native error handler. |
| `0x02C6` | `SMSG_PET_ACTION_FEEDBACK` | S→C | raw u8 feedback + raw u32 spell ID iff feedback is 2 or 3. |
| `0x02EA` | `CMSG_PET_STOP_ATTACK` | C→S | Full u64 pet GUID; 8 bytes. |
| `0x02F0` | `CMSG_PET_UNLEARN` | C→S | Reviewed catalog-only; wowm body not admitted as native contract. |
| `0x02F1` | `SMSG_PET_UNLEARN_CONFIRM` | S→C | Reviewed catalog-only; no native handler/body evidence. |
| `0x02F3` | `CMSG_PET_SPELL_AUTOCAST` | C→S | u64 GUID + raw u32 spell + bool u8 restricted to 0/1; 13 bytes. |
| `0x0324` | `SMSG_PET_ACTION_SOUND` | S→C | u64 GUID + raw u32 reason; 12 bytes. |
| `0x0325` | `SMSG_PET_DISMISS_SOUND` | S→C | raw u32 sound ID + three lossless binary32 words; 16 bytes. |
| `0x0475` | `SMSG_PET_RENAMEABLE` | S→C | Empty body, active native event handler. |
| `0x047A` | `CMSG_PET_LEARN_TALENT` | C→S | u64 pet GUID + raw u32 talent ID + raw u32 requested rank; 16 bytes. |
| `0x047B` | `CMSG_PET_UNLEARN_TALENTS` | C→S | Reviewed catalog-only; no sender/body codec. |
| `0x048D` | `CMSG_DISMISS_CRITTER` | C→S | Full u64 critter GUID; 8 bytes. |
| `0x0492` | `SMSG_PET_UPDATE_COMBO_POINTS` | S→C | Two packed GUIDs + raw u8 points. |
| `0x0499` | `SMSG_PET_LEARNED_SPELL` | S→C | One raw u32 spell word. |
| `0x049A` | `SMSG_PET_UNLEARNED_SPELL` | S→C | One raw u32 spell word. |
| `0x04AA` | `SMSG_PET_GUIDS` | S→C | u32 count + exactly count full u64 GUIDs. |

## Wire invariants

- Wire fields are little-endian. `Guid` fields are full u64 except the two
  explicitly packed GUIDs in `0x0492`. Raw names remain bytes, not UTF-8.
- Pet action words and selectors preserve unknown bits/values. `PetAction` only
  exposes low-24/high-8 views; it does not impose command, catalog, or gameplay
  validation. Conditional string tails are selected by zero/nonzero, not enum
  membership. The sole strict selector is `CMSG_PET_SPELL_AUTOCAST` bool u8.
- `SMSG_PET_SPELLS` uses GUID zero for the 8-byte removal form. Active form has
  60 fixed body bytes plus 4 bytes per spell and 14 bytes per cooldown. The
  decoder checks each u8 count against remaining input before allocation or
  iteration. `SMSG_PET_GUIDS` checks its u32 count similarly. No arbitrary
  count/record cap is added.
- Stable-list count is a native u8 and records have minimum length 14 bytes;
  strings must leave room for the current state byte and following minimum
  records. Native `CGStableInfo::m_pets` has six entries, with index 0 reserved
  for the current pet. The receiver writes each row to `m_pets[i + 1]` before
  reading its raw state byte. State bit `0x02` advances `i`; when clear, native
  copies the row to index 0, decrements `m_numPets` and `i`, then the loop's
  increment restores `i`, so the next row reuses the same temporary array slot.
  At most five rows may have bit `0x02` set, and no row may follow the fifth;
  decoder and constructor reject any state/count sequence that would address
  index 6. This is not a total-row cap: count remains u8, and rows with bit `0x02`
  clear do not advance the storage index. Preserve all other state bits; see
  [ORACLE-049-STABLED-PET-NATIVE-ARRAY-CAPACITY](../KNOWN-ORACLE-BUGS.md#oracle-049-stabled-pet-native-array-capacity-state-dependent-record-bound).
  The native receiver passes an 80-byte destination to `GetString`. When that
  helper fills all 80 bytes, it advances past one more input byte without
  checking it for NUL, then the handler reads state. An 80-byte name followed
  by NUL is therefore consumed; no downstream rejection was established. The
  codec imposes no local name-length cap; the enclosing body bounds CString
  scanning and following fields remain required. Behavior beyond the full native
  destination is not CString-equivalent for longer names; no native rejection
  limit or native EOF policy is claimed. Records
  are pet number u32, entry u32, level u32, CString, raw flags u8. wowm's extra
  `loyalty:u32` is excluded by native reader and ACore writer; see
  [ORACLE-049-STABLED-PET-LOYALTY](../KNOWN-ORACLE-BUGS.md#oracle-049-stabled-pet-loyalty-wowm-inserts-non-native-u32)
  and [ORACLE-049-STABLED-PET-NAME-CAPACITY](../KNOWN-ORACLE-BUGS.md#oracle-049-stabled-pet-name-capacity-full-native-name-buffer-does-not-validate-skipped-byte).
- `CMSG_STABLE_PET` is exactly GUID-only. The GUID+u32 forms belong to
  `CMSG_UNSTABLE_PET` and `CMSG_STABLE_SWAP_PET`, not `0x0270`.
- Successful decoding proves wire shape only, not pet identity, authorization,
  stable eligibility, action policy, or gameplay validity. Complete-body APIs
  reject truncation and trailing bytes. Strict suffix rejection is local API
  behavior; no native EOF policy is claimed.

## Architecture and implementation

Owned codecs are in `src/world/messages/pet/` and use shared `codec::Reader`,
`codec::Writer`, `Guid`, `WireCString`, and `F32Bits`/`Vector3`. They are
hand-maintained, standalone message bodies; framing, socket/session orchestration,
and application conversions remain caller-owned. No dependency or generator
was added. `StabledPet` exposes its independent fields publicly; `StablePetName`
retains raw CString bytes without a codec-local length limit. `StabledPet`,
`PetAction`, action-bar, and cooldown records are public protocol
types; details are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md).

## Evidence and verification

Pinned revisions, native image/disassembly hashes, per-direction traces,
source comparisons, catalog-only review, false-positive literal adjudication,
and remaining evidence limits are recorded in the
[native/source dossier](../../docs/evidence/spec-049-review.md). It identifies
AzerothCore, wow_messages, and wowdecomp findings separately from native proof.
Native artifacts and reproducible query reports remain under the ignored
`.upstream/native-12340/` cache; no captures are claimed.

Independent synthetic fixtures are indexed in
[`tests/fixtures/spec_049/README.md`](../../tests/fixtures/spec_049/README.md).
`tests/fixtures/spec_049/` contains 94 independent synthetic body fixtures;
`tests/spec_049.rs` has 37 public tests with exact-byte reads/writes, body-length
checks, conditional-shape and strict-prefix cases, stable request suffix
rejection and empty-prefix stable-result truncation, the 80-content-byte
stable-name fixture and state-dependent native stable-array capacity regressions,
malformed bool/count cases, packed-GUID coverage, and arbitrary-input property
tests. Fuzz infrastructure
is not available; no fuzz assurance is claimed. Final gates and local results
are recorded in [`docs/bootstrap.md`](../../docs/bootstrap.md).
