use thiserror::Error;

use crate::codec::ReadError;
use crate::world::envelope::EnvelopeError;
use crate::world::messages::achievement::AchievementError;
use crate::world::messages::arena::ArenaError;
use crate::world::messages::auction::AuctionError;
use crate::world::messages::authentication::AuthenticationError;
use crate::world::messages::battleground::BattlegroundError;
use crate::world::messages::calendar::CalendarError;
use crate::world::messages::channel::ChannelError;
use crate::world::messages::character::CharacterError;
use crate::world::messages::chat::ChatError;
use crate::world::messages::client_settings::ClientSettingsError;
use crate::world::messages::combat_control::CombatControlError;
use crate::world::messages::combat_log::CombatLogError;
use crate::world::messages::console::ConsoleError;
use crate::world::messages::dance_minigame::DanceMinigameError;
use crate::world::messages::death::DeathError;
use crate::world::messages::diagnostic::DiagnosticError;
use crate::world::messages::gamemaster::GameMasterError;
use crate::world::messages::gameobject::GameObjectError;
use crate::world::messages::gossip::GossipError;
use crate::world::messages::group::GroupError;
use crate::world::messages::guild::GuildError;
use crate::world::messages::inventory::InventoryError;
use crate::world::messages::lfg::LfgError;
use crate::world::messages::liveness::LivenessError;
use crate::world::messages::loot::LootError;
use crate::world::messages::mail::MailError;
use crate::world::messages::monster_movement::MonsterMovementError;
use crate::world::messages::movement_control::MovementControlError;
use crate::world::messages::object_update::ObjectUpdateError;
use crate::world::messages::pet::PetError;
use crate::world::messages::player_movement::PlayerMovementError;
use crate::world::messages::presentation::PresentationError;
use crate::world::messages::progression::ProgressionError;
use crate::world::messages::query::QueryError;
use crate::world::messages::quest::QuestError;
use crate::world::messages::redirection::RedirectionError;
use crate::world::messages::referral::ReferralError;
use crate::world::messages::social::SocialError;
use crate::world::messages::spell_cast::SpellCastError;
use crate::world::messages::spell_state::SpellStateError;
use crate::world::messages::spellbook::SpellbookError;
use crate::world::messages::taxi::TaxiError;
use crate::world::messages::trade::TradeError;
use crate::world::messages::transfer::TeleportError;
use crate::world::messages::vehicle::VehicleError;
use crate::world::messages::vendor::VendorError;
use crate::world::messages::warden::WardenError;
use crate::world::opcode::{OpcodeError, ServerOpcode};

/// Failure resolving or decoding one typed server-to-client payload.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ServerPayloadError {
    /// Shared child-reader boundary failed.
    #[error("server payload child read failed: {0}")]
    Read(#[from] ReadError),
    /// Catalog resolution rejected the server opcode.
    #[error("server payload opcode resolution failed: {0}")]
    Opcode(#[from] OpcodeError),
    /// A SPEC-028 combat-control, damage, or duel body codec failed.
    #[error("server combat-control body failed: {0}")]
    CombatControl(#[from] CombatControlError),
    /// An achievement inspection or notification body codec failed.
    #[error("server achievement body failed: {0}")]
    Achievement(#[from] AchievementError),
    /// An arena-team, inspect, or commentator body codec failed.
    #[error("server arena body failed: {0}")]
    Arena(#[from] ArenaError),
    /// A battleground or `PvP` body codec failed.
    #[error("server battleground body failed: {0}")]
    Battleground(#[from] BattlegroundError),
    /// An authentication body codec failed.
    #[error("server authentication body failed: {0}")]
    Authentication(#[from] AuthenticationError),
    /// A contextual LFG body codec failed.
    #[error("server LFG body failed: {0}")]
    Lfg(#[from] LfgError),
    /// No caller-supplied addon count remains for this wire-order message.
    #[error("missing addon-count context for message index {message_index}")]
    MissingAddonCountContext {
        /// Zero-based `SMSG_ADDON_INFO` occurrence index.
        message_index: usize,
    },
    /// No caller-supplied kick-reason context remains for this wire-order message.
    #[error("missing kick-reason context for message index {message_index}")]
    MissingKickReasonContext {
        /// Zero-based `SMSG_KICK_REASON` occurrence index.
        message_index: usize,
    },
    /// Caller supplied addon counts that did not correspond to decoded messages.
    #[error("{unused} unused addon-count context entries")]
    UnusedAddonCountContext {
        /// Number of context entries left unused.
        unused: usize,
    },
    /// Caller supplied kick-reason states that did not correspond to decoded messages.
    #[error("{unused} unused kick-reason context entries")]
    UnusedKickReasonContext {
        /// Number of context entries left unused.
        unused: usize,
    },
    /// Context traversal index arithmetic failed.
    #[error("server decode context index arithmetic overflowed for {field}")]
    ContextIndexOverflow {
        /// Context cursor operation that failed.
        field: &'static str,
    },
    /// A death, corpse, or resurrection body codec failed.
    #[error("server death/resurrection body failed: {0}")]
    Death(#[from] DeathError),
    /// A client-settings body codec failed.
    #[error("server client-settings body failed: {0}")]
    ClientSettings(#[from] ClientSettingsError),
    /// A game-master ticket or response body codec failed.
    #[error("server game-master body failed: {0}")]
    GameMaster(#[from] GameMasterError),
    /// A client-presentation body codec failed.
    #[error("server presentation body failed: {0}")]
    Presentation(#[from] PresentationError),
    /// A SPEC-013 or compressed-object envelope codec failed.
    #[error("server envelope body failed: {0}")]
    Envelope(#[from] EnvelopeError),
    /// A movement-control or acknowledgement body codec failed.
    #[error("server movement-control body failed: {0}")]
    MovementControl(#[from] MovementControlError),
    /// A monster movement or spline notification body codec failed.
    #[error("server monster-movement body failed: {0}")]
    MonsterMovement(#[from] MonsterMovementError),
    /// The structured SPEC-026 object-update body failed.
    #[error("server object-update body failed: {0}")]
    ObjectUpdate(#[from] ObjectUpdateError),
    /// A compressed server payload was decoded without caller limits.
    #[error("server opcode {opcode:?} requires caller-supplied world decode limits")]
    MissingWorldDecodeLimits {
        /// Compressed server opcode requiring the limit.
        opcode: ServerOpcode,
    },
    /// An inventory, item, or equipment body codec failed.
    #[error("server inventory body failed: {0}")]
    Inventory(#[from] InventoryError),
    /// A vendor, bank, trainer, or auction body codec failed.
    #[error("server vendor body failed: {0}")]
    Vendor(#[from] VendorError),
    /// A loot or roll body codec failed.
    #[error("server loot body failed: {0}")]
    Loot(#[from] LootError),
    /// An auction body codec failed.
    #[error("server auction body failed: {0}")]
    Auction(#[from] AuctionError),
    /// A quest body codec failed.
    #[error("server quest body failed: {0}")]
    Quest(#[from] QuestError),
    /// A gossip body codec failed.
    #[error("server gossip body failed: {0}")]
    Gossip(#[from] GossipError),
    /// A guild body codec failed.
    #[error("server guild body failed: {0}")]
    Guild(#[from] GuildError),
    /// A character body codec failed.
    #[error("server character body failed: {0}")]
    Character(#[from] CharacterError),
    /// A calendar body codec failed.
    #[error("server calendar body failed: {0}")]
    Calendar(#[from] CalendarError),
    /// A channel body codec failed.
    #[error("server channel body failed: {0}")]
    Channel(#[from] ChannelError),
    /// A chat, emote, notice, or user-list body codec failed.
    #[error("server chat body failed: {0}")]
    Chat(#[from] ChatError),
    /// A combat-log body codec failed.
    #[error("server combat-log body failed: {0}")]
    CombatLog(#[from] CombatLogError),
    /// A social body codec failed.
    #[error("server social body failed: {0}")]
    Social(#[from] SocialError),
    /// A spell-cast body codec failed.
    #[error("server spell-cast body failed: {0}")]
    SpellCast(#[from] SpellCastError),
    /// A spell-state body codec failed.
    #[error("server spell-state body failed: {0}")]
    SpellState(#[from] SpellStateError),
    /// A spellbook, talent, skill, or proficiency body codec failed.
    #[error("server spellbook body failed: {0}")]
    Spellbook(#[from] SpellbookError),
    /// A trade body codec failed.
    #[error("server trade body failed: {0}")]
    Trade(#[from] TradeError),
    /// The bot-check body codec failed.
    #[error("SMSG_CHECK_FOR_BOTS body failed: {0}")]
    Diagnostic(#[from] DiagnosticError),
    /// A console/developer body codec failed.
    #[error("server console body failed: {0}")]
    Console(#[from] ConsoleError),
    /// A dance or minigame body codec failed.
    #[error("server dance/minigame body failed: {0}")]
    DanceMinigame(#[from] DanceMinigameError),
    /// A liveness body codec failed.
    #[error("server liveness body failed: {0}")]
    Liveness(#[from] LivenessError),
    /// A gameobject interaction or notification body codec failed.
    #[error("server gameobject body failed: {0}")]
    GameObject(#[from] GameObjectError),
    /// The Warden opaque-remainder body codec failed.
    #[error("server Warden body failed: {0}")]
    Warden(#[from] WardenError),
    /// A transfer body codec failed.
    #[error("server transfer body failed: {0}")]
    Transfer(#[from] TeleportError),
    /// A taxi or mount notification body codec failed.
    #[error("server taxi/mount body failed: {0}")]
    Taxi(#[from] TaxiError),
    /// A vehicle-control or vehicle-data body codec failed.
    #[error("server vehicle body failed: {0}")]
    Vehicle(#[from] VehicleError),
    /// A player-movement body codec failed.
    #[error("server player-movement body failed: {0}")]
    PlayerMovement(#[from] PlayerMovementError),
    /// A mail body codec failed.
    #[error("server mail body failed: {0}")]
    Mail(#[from] MailError),
    /// A query body codec failed.
    #[error("server query body failed: {0}")]
    Query(#[from] QueryError),
    /// A pet or stable body codec failed.
    #[error("server pet body failed: {0}")]
    Pet(#[from] PetError),
    /// A progression or faction body codec failed.
    #[error("server progression body failed: {0}")]
    Progression(#[from] ProgressionError),
    /// A refer-a-friend or level-grant body codec failed.
    #[error("server referral body failed: {0}")]
    Referral(#[from] ReferralError),
    /// A redirection or communication-control body codec failed.
    #[error("server redirection body failed: {0}")]
    Redirection(#[from] RedirectionError),
    /// A group body codec failed.
    #[error("server group body failed: {0}")]
    Group(#[from] GroupError),
    /// Catalogued codec exists but its static SPEC-068 route is not implemented yet.
    #[error(
        "typed dispatch route for implemented server opcode {opcode:?} ({canonical_name}) is not implemented"
    )]
    CodecNotRouted {
        /// Implemented server opcode without a dispatch arm.
        opcode: ServerOpcode,
        /// Canonical catalog name retained for diagnostics.
        canonical_name: &'static str,
    },
}
