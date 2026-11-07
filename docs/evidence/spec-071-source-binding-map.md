# SPEC-071 source-binding map — research checkpoint

This file is an index of reviewed application/source flows to protocol owners. It is not a wire contract, message-coverage ledger, or complete content-binding census. Per-message body evidence belongs in linked review dossiers; current row ownership and disposition belong in [COVERAGE.md](../../specs/COVERAGE.md).

## Snapshot and limits

- Rustshire queued specifications were inspected at HEAD `3a6280a26e46910f5331be5c1cc009f49dd4a868`. That checkout was dirty; the referenced queued contract files had no observed local changes. They require a source-binding inventory but do not themselves provide concrete content IDs.
- AzerothCore WotLK: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- Native build 12340 image SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

The audit did not complete the requested SQL/SmartAI/C++ source-binding matrix and does not establish that Rustshire invokes every reviewed message. A protocol handler, opcode name, or source registration alone does not prove a consumer binding. These gaps do not change codec ownership or wire dispositions.

## Flow-to-review index

| Source/application flow | Protocol rows | Owner | Detailed review |
| --- | --- | --- | --- |
| First-login and opening cinematics | `0x00F9`–`0x00FC` | SPEC-057 | [Cinematic review](spec-071-cinematic-review.md) |
| Stand-state interaction | `0x0101`, `0x029D` | SPEC-043 | [Stand-state review](spec-071-stand-state-review.md) |
| Gossip, NPC text, and points of interest | `0x017B`–`0x017E`, `0x0180`–`0x0181`, `0x0224`, `0x01B6` | SPEC-041 | [Final gossip review](spec-041-gossip-review.md) |
| Action buttons, tutorials, toggles, and zone updates | `0x00FE`–`0x0100`, `0x0128`–`0x0129`, `0x01F4`, `0x02BF` | SPEC-056 | [Client-settings review](spec-071-client-settings-review.md) |
| Exploration experience | `0x01F8` | SPEC-050 | [SPEC-050 review](spec-050-review.md) |
| Standalone music and sound | `0x0277`, `0x02D2` | SPEC-057 | [Audio review](spec-071-audio-review.md) |
| Chat and emote flows | `0x0095`–`0x0096`, `0x0102`–`0x0105`, `0x0299`, `0x0331`–`0x0332`, `0x03B2` | SPEC-044 | [Emote/chat review](spec-071-emote-review.md); [SPEC-044 review](spec-044-review.md) |
| Quest requests and responses | `0x0187`–`0x019A`, `0x0417`–`0x0418`, `0x01E3`–`0x01E4`, `0x0500`–`0x0501`, and related rows | SPEC-040 | [Quest review](spec-071-quest-review.md); [final SPEC-040 review](spec-040-review.md) |
| Pet and stable flows | Reviewed pet rows owned by SPEC-049 | SPEC-049 | [Pet review](spec-071-pet-review.md); [SPEC-049 review](spec-049-review.md) |

The linked reviews own detailed source paths, field findings, fixture IDs, and evidence limits. The historical SPEC-071 checkpoint and its deferred rows are documented in the [SPEC-071 owner record](../../specs/implemented/SPEC-071-rustshire-queued-feature-protocol-slice.md); consult [COVERAGE.md](../../specs/COVERAGE.md) for current protocol-row state.
