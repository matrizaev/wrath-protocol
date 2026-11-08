use std::collections::TryReserveError;

use thiserror::Error;

use super::FrameError;
use crate::codec::ReadError;
use crate::world::envelope::{EnvelopeError, server_payload::ServerPayloadError};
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
use crate::world::messages::dance_minigame::DanceMinigameError;
use crate::world::messages::death::DeathError;
use crate::world::messages::diagnostic::DiagnosticError;
use crate::world::messages::gamemaster::GameMasterError;
use crate::world::messages::gameobject::GameObjectError;
use crate::world::messages::gossip::GossipError;
use crate::world::messages::group::GroupError;
use crate::world::messages::guild::GuildError;
use crate::world::messages::inventory::InventoryError;
use crate::world::messages::legacy_service::LegacyServiceError;
use crate::world::messages::lfg::LfgError;
use crate::world::messages::liveness::LivenessError;
use crate::world::messages::loot::LootError;
use crate::world::messages::mail::MailError;
use crate::world::messages::monster_movement::MonsterMovementError;
use crate::world::messages::movement_control::MovementControlError;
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
use crate::world::opcode::{ClientOpcode, OpcodeError, ServerOpcode};

/// Failure while decoding or encoding a typed world message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DispatchError {
    /// Catalog resolution rejected the requested opcode or direction.
    #[error("world opcode resolution failed: {0}")]
    Opcode(#[from] OpcodeError),
    /// World framing size or preparation failed.
    #[error("world frame constraint failed: {0}")]
    Frame(#[from] FrameError),
    /// Shared body reader failed.
    #[error("world dispatch body read failed: {0}")]
    Read(#[from] ReadError),
    /// An owning client achievement codec failed.
    #[error("world client achievement codec failed: {0}")]
    ClientAchievement(#[from] AchievementError),
    /// An owning client tutorial, account-data, or setting codec failed.
    #[error("world client-settings codec failed: {0}")]
    ClientSettings(#[from] ClientSettingsError),
    /// An owning client-presentation codec failed.
    #[error("world client-presentation codec failed: {0}")]
    ClientPresentation(#[from] PresentationError),
    /// An owning client combat-control or duel codec failed.
    #[error("world client combat-control codec failed: {0}")]
    ClientCombatControl(#[from] CombatControlError),
    /// An owning client Warden outer-body codec failed.
    #[error("world client Warden codec failed: {0}")]
    ClientWarden(#[from] WardenError),
    /// An owning SPEC-059 ticket, survey, report, or response codec failed.
    #[error("world client game-master codec failed: {0}")]
    ClientGameMaster(#[from] GameMasterError),
    /// An owning client gameobject or area-trigger codec failed.
    #[error("world client gameobject codec failed: {0}")]
    ClientGameObject(#[from] GameObjectError),
    /// An owning calendar-complaint codec failed.
    #[error("world client calendar codec failed: {0}")]
    ClientCalendar(#[from] CalendarError),
    /// An owning client arena-team or commentator codec failed.
    #[error("world arena codec failed: {0}")]
    ClientArena(#[from] ArenaError),
    /// An owning client authentication codec failed.
    #[error("world client authentication codec failed: {0}")]
    ClientAuthentication(#[from] AuthenticationError),
    /// An owning client diagnostic codec failed.
    #[error("world client diagnostic codec failed: {0}")]
    ClientDiagnostic(#[from] DiagnosticError),
    /// An owning client battleground or `PvP` codec failed.
    #[error("world client battleground codec failed: {0}")]
    ClientBattleground(#[from] BattlegroundError),
    /// An owning client liveness codec failed.
    #[error("world client liveness codec failed: {0}")]
    ClientPayload(#[from] LivenessError),
    /// An owning client mail codec failed.
    #[error("world client mail codec failed: {0}")]
    ClientMail(#[from] MailError),
    /// An owning client character codec failed.
    #[error("world client character codec failed: {0}")]
    ClientCharacter(#[from] CharacterError),
    /// An owning client death or resurrection codec failed.
    #[error("world client death/resurrection codec failed: {0}")]
    ClientDeath(#[from] DeathError),
    /// An owning client query codec failed.
    #[error("world client query codec failed: {0}")]
    ClientQuery(#[from] QueryError),
    /// An owning client spell-cast codec failed.
    #[error("world spell-cast codec failed: {0}")]
    SpellCast(#[from] SpellCastError),
    /// An owning client spell-state codec failed.
    #[error("world spell-state codec failed: {0}")]
    SpellState(#[from] SpellStateError),
    /// An owning client spellbook codec failed.
    #[error("world spellbook codec failed: {0}")]
    ClientSpellbook(#[from] SpellbookError),
    /// An owning client inventory or item codec failed.
    #[error("world inventory codec failed: {0}")]
    ClientInventory(#[from] InventoryError),
    /// An owning client vendor, bank, trainer, or auction codec failed.
    #[error("world vendor codec failed: {0}")]
    ClientVendor(#[from] VendorError),
    /// An owning client loot or roll codec failed.
    #[error("world loot codec failed: {0}")]
    ClientLoot(#[from] LootError),
    /// An owning client trade codec failed.
    #[error("world trade codec failed: {0}")]
    ClientTrade(#[from] TradeError),
    /// An owning client auction codec failed.
    #[error("world auction codec failed: {0}")]
    ClientAuction(#[from] AuctionError),
    /// An owning client quest codec failed.
    #[error("world quest codec failed: {0}")]
    ClientQuest(#[from] QuestError),
    /// An owning client gossip codec failed.
    #[error("world gossip codec failed: {0}")]
    ClientGossip(#[from] GossipError),
    /// An owning client group/raid codec failed.
    #[error("world group codec failed: {0}")]
    ClientGroup(#[from] GroupError),
    /// An owning client guild codec failed.
    #[error("world client guild codec failed: {0}")]
    ClientGuild(#[from] GuildError),
    /// An owning client pet or stable codec failed.
    #[error("world client pet codec failed: {0}")]
    ClientPet(#[from] PetError),
    /// An owning client progression or faction codec failed.
    #[error("world client progression codec failed: {0}")]
    ClientProgression(#[from] ProgressionError),
    /// An owning client social/contact codec failed.
    #[error("world client social codec failed: {0}")]
    ClientSocial(#[from] SocialError),
    /// An owning refer-a-friend or level-grant codec failed.
    #[error("world client referral codec failed: {0}")]
    ClientReferral(#[from] ReferralError),
    /// An owning dance or minigame codec failed.
    #[error("world client dance/minigame codec failed: {0}")]
    ClientDanceMinigame(#[from] DanceMinigameError),
    /// An owning client legacy-service codec failed.
    #[error("world client legacy-service codec failed: {0}")]
    ClientLegacyService(#[from] LegacyServiceError),
    /// An owning client redirection or communication-control codec failed.
    #[error("world client redirection codec failed: {0}")]
    ClientRedirection(#[from] RedirectionError),
    /// An owning client transfer or teleport codec failed.
    #[error("world client transfer codec failed: {0}")]
    ClientTransfer(#[from] TeleportError),
    /// An owning SPEC-020 movement-control or acknowledgement codec failed.
    #[error("world client movement-control codec failed: {0}")]
    ClientMovementControl(#[from] MovementControlError),
    /// An owning SPEC-021 spline-completion codec failed.
    #[error("world client monster-movement codec failed: {0}")]
    ClientMonsterMovement(#[from] MonsterMovementError),
    /// An owning client taxi or mount codec failed.
    #[error("world client taxi/mount codec failed: {0}")]
    ClientTaxi(#[from] TaxiError),
    /// An owning client vehicle body codec failed.
    #[error("world client vehicle codec failed: {0}")]
    ClientVehicle(#[from] VehicleError),
    /// An owning client player-movement codec failed.
    #[error("world client movement codec failed: {0}")]
    ClientMovement(#[from] PlayerMovementError),
    /// An owning client chat or emote codec failed.
    #[error("world client chat codec failed: {0}")]
    ClientChat(#[from] ChatError),
    /// An owning client channel or voice-control codec failed.
    #[error("world client channel codec failed: {0}")]
    ClientChannel(#[from] ChannelError),
    /// An owning client LFG codec failed.
    #[error("world client LFG codec failed: {0}")]
    ClientLfg(#[from] LfgError),
    /// Catalogued implemented client opcode has no typed dispatch route yet.
    #[error("implemented client opcode {opcode:?} ({canonical_name}) has no typed dispatch route")]
    ClientCodecNotRouted {
        /// Original client opcode and its wire width.
        opcode: ClientOpcode,
        /// Canonical catalog name.
        canonical_name: &'static str,
    },
    /// An owning server payload codec failed.
    #[error("world server payload codec failed: {0}")]
    ServerPayload(#[from] ServerPayloadError),
    /// An envelope composition failed.
    #[error("world envelope codec failed: {0}")]
    Envelope(#[from] EnvelopeError),
    /// The supplied server message is not one of the movement mini envelopes.
    #[error("server message {opcode:?} is not a mini-move envelope")]
    NotMiniMoveEnvelope {
        /// Opcode of the supplied message.
        opcode: ServerOpcode,
    },
    /// Could not reserve mini-move dispatch results.
    #[error("could not reserve mini-move dispatch results")]
    MiniMoveAllocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// A known mini-move child failed typed decoding.
    #[error("mini-move child {index} ({opcode:?}) failed: {source}")]
    MiniMoveChild {
        /// Zero-based mini-record index.
        index: usize,
        /// Child server opcode.
        opcode: ServerOpcode,
        /// Typed static-dispatch or payload failure.
        #[source]
        source: Box<DispatchError>,
    },
    /// A typed mini-move child failed body preparation or u8-boundary encoding.
    #[error("mini-move child {index} ({opcode:?}) could not be encoded: {source}")]
    MiniMoveEncode {
        /// Zero-based mini-record index.
        index: usize,
        /// Child server opcode.
        opcode: ServerOpcode,
        /// Typed body or envelope failure.
        #[source]
        source: Box<DispatchError>,
    },
}
