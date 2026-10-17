//! Typed build-12340 world message payloads.

/// Authentication exchange and contextual addon negotiation messages.
pub mod authentication;
/// Character-screen and character-service message bodies.
pub mod character;
/// Reviewed combat control, combat logs, and duel message bodies.
pub mod combat_control;
/// Gameobject interaction requests and object/area-trigger notifications.
pub mod gameobject;
/// World login/logout, ping/pong, keep-alive, movie and time-sync bodies.
pub mod liveness;
/// Monster/transport paths and spline speed, state and completion bodies.
pub mod monster_movement;
/// Reviewed movement controls and explicitly assigned metadata requests.
pub mod movement_control;
/// Object update records, create movement blocks, raw values, and destruction.
pub mod object_update;
/// Player movement events with reviewed mover GUID and shared movement state.
pub mod player_movement;
/// Reviewed query bodies; other query opcodes remain unimplemented.
pub mod query;
/// Taxi node queries, activation paths, masks and mount notifications.
pub mod taxi;
/// World transfers, teleports, ACKs and bind-location metadata.
pub mod transfer;
/// Reviewed vehicle control and vehicle-record message bodies.
pub mod vehicle;
