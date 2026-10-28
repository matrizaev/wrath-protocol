//! Typed build-12340 world message payloads.

/// Reviewed achievement earned/progress, inspect, and data-list bodies owned by SPEC-054.
pub mod achievement;
/// Reviewed arena-team, inspect, commentator, and skirmish bodies owned by SPEC-052.
pub mod arena;
/// Reviewed build-12340 auction requests, results, and notifications.
pub mod auction;
/// Authentication exchange and contextual addon negotiation messages.
pub mod authentication;
/// Reviewed battleground queue, status, PvP log, and metadata bodies owned by SPEC-051.
pub mod battleground;
/// Calendar events, invitations, alerts, lockouts, and pending-count bodies.
pub mod calendar;
/// Channel administration, channel rosters, and world voice-control message bodies.
pub mod channel;
/// Character-screen and character-service message bodies.
pub mod character;
/// Provisional chat and emote message bodies owned by SPEC-044.
pub mod chat;
/// Tutorial, target-selection and account-data message bodies owned by SPEC-056.
pub mod client_settings;
/// Reviewed combat control and duel message bodies.
pub mod combat_control;
/// Combat, spell, and threat-log bodies owned by SPEC-032.
/// `0x0250` remains SPEC-070 provisional.
pub mod combat_log;
/// Native-evidenced console/developer message bodies owned by SPEC-062.
pub mod console;
/// Native dance and minigame message bodies; lottery rows remain codec-free.
pub mod dance_minigame;
/// Death, corpse-reclaim, and resurrection message bodies.
pub mod death;
/// Build-12340 diagnostic and bot-check message bodies.
pub mod diagnostic;
/// Game-master ticket request bodies.
pub mod gamemaster;
/// Gameobject interaction requests and object/area-trigger notifications.
pub mod gameobject;
/// Provisional gossip menus, NPC text, POIs, open/selection and close bodies.
pub mod gossip;
/// Group, raid, and party message bodies.
pub mod group;
/// Guild queries, roster/rank updates, events, and permissions.
pub mod guild;
/// Provisional item and inventory message bodies owned by SPEC-034.
pub mod inventory;
/// Native-evidenced low-level raid service request bodies.
pub mod legacy_service;
/// Reviewed LFG and meetingstone message bodies owned by SPEC-053.
pub mod lfg;
/// World login/logout, ping/pong, keep-alive, movie and time-sync bodies.
pub mod liveness;
/// Loot requests, result-selected response bodies and item records.
pub mod loot;
/// Mail list, send/action, notification, and next-mail-time bodies.
pub mod mail;
/// Monster/transport paths and spline speed, state and completion bodies.
pub mod monster_movement;
/// Reviewed movement controls and explicitly assigned metadata requests.
pub mod movement_control;
/// Object update records, create movement blocks, raw values, and destruction.
pub mod object_update;
/// Provisional pet message bodies owned by SPEC-049.
pub mod pet;
/// Player movement events with reviewed mover GUID and shared movement state.
pub mod player_movement;
/// Reviewed client-presentation message bodies owned by SPEC-057.
pub mod presentation;
/// Progression, reputation, and faction message bodies owned by SPEC-050.
pub mod progression;
/// Reviewed query bodies; other query opcodes remain unimplemented.
pub mod query;
/// Quest template and questgiver message bodies.
pub mod quest;
/// Native-evidenced legacy redirection and communication-control bodies.
pub mod redirection;
/// Refer-a-friend expiry, level-grant, and failure bodies owned by SPEC-060.
pub mod referral;
/// Social, stand-state, WHO, and player-metadata bodies.
pub mod social;
/// Provisional spell-casting and channel message bodies owned by SPEC-030.
pub mod spell_cast;
/// Aura, cooldown, and target-clear message bodies owned by SPEC-031.
pub mod spell_state;
/// Provisional spellbook initialization body owned by SPEC-033.
pub mod spellbook;
/// Taxi node queries, activation paths, masks and mount notifications.
pub mod taxi;
/// Trade requests, status selectors, and extended item updates.
pub mod trade;
/// World transfers, teleports, ACKs and bind-location metadata.
pub mod transfer;
/// Reviewed vehicle control and vehicle-record message bodies.
pub mod vehicle;
/// Vendor, bank, trainer, and auction message bodies owned by SPEC-035.
pub mod vendor;
/// Opaque Warden message bodies with no inner command or crypto interpretation.
pub mod warden;
