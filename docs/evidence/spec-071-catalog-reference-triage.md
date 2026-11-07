# SPEC-071 catalog-reference triage index

This index routes SPEC-071 catalog findings to their canonical owner reviews. It does not duplicate native traces, field contracts, fixture IDs, or current row status. [COVERAGE.md](../../specs/COVERAGE.md) is authoritative for current row dispositions; linked owner dossiers hold the evidence.

## Provisional codecs

| Rows | Canonical owner | Detailed review |
| --- | --- | --- |
| `0x0299`, `0x0331`, `0x0332` chat messages | SPEC-044 | [SPEC-071 emote/chat review](spec-071-emote-review.md), [SPEC-044 review](spec-044-review.md) |
| `0x001D` `SMSG_PETGODMODE` | SPEC-049 | [SPEC-071 pet review](spec-071-pet-review.md), [SPEC-049 review](spec-049-review.md) |

## Reviewed catalog-only dispositions

| Rows | Canonical owner | Detailed review |
| --- | --- | --- |
| `0x03B2` `CMSG_GM_WHISPER` | SPEC-044 | [SPEC-044 review](spec-044-review.md) |
| `0x001C` `CMSG_PETGODMODE`, `0x0274` `CMSG_STABLE_REVIVE_PET`, `0x047B` `CMSG_PET_UNLEARN_TALENTS` | SPEC-049 | [SPEC-071 pet review](spec-071-pet-review.md), [SPEC-049 review](spec-049-review.md) |
| `0x019A` `SMSG_QUESTUPDATE_ADD_ITEM`, `0x0489` `CMSG_START_QUEST` | SPEC-040 | [SPEC-071 quest review](spec-071-quest-review.md), [SPEC-040 review](spec-040-review.md) |
| `0x0181` `SMSG_NPC_WONT_TALK` | SPEC-041 | [SPEC-071 gossip review](spec-071-gossip-review.md), [SPEC-041 review](spec-041-gossip-review.md) |

Apply the shared [source hierarchy](../oracles.md) and [wire contract](../../specs/CONTRACT.md). These records describe bounded build-12340 findings, not universal absence or native packet-boundary behavior.
