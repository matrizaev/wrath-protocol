//! Reviewed build-12340 combat-control, combat-log, and duel bodies.
//!
//! Body codecs are direction-specific, own decoded values, preserve raw flags
//! and catalog values, and reject truncation or trailing bytes. `SMSG_ATTACKERSTATEUPDATE`
//! uses native-client conditional arrays and debug-tail layout; native findings
//! also override conflicting source GUID widths for selected messages. No
//! gameplay eligibility or authorization rules belong here.

pub use self::attack::{
    AiReaction, AttackerStateFields, CmsgAttackStop, CmsgAttackSwing, HitInfoFlags, SmsgAiReaction,
    SmsgAttackStart, SmsgAttackStop, SmsgAttackSwingBadFacing, SmsgAttackSwingCantAttack,
    SmsgAttackSwingDeadTarget, SmsgAttackSwingNotInRange, SmsgAttackerStateUpdate,
    SmsgCancelCombat, SubDamage, UnknownHitInfoTail, VictimState,
};
pub use self::combat_log::{
    SmsgDurabilityDamageDeath, SmsgEnvironmentalDamageLog, SmsgProcResist,
    SmsgResetRangedCombatTimer, SmsgZoneUnderAttack,
};
pub use self::duel::{
    CmsgDuelAccepted, CmsgDuelCancelled, DuelWinnerReason, SmsgDuelComplete, SmsgDuelCountdown,
    SmsgDuelInBounds, SmsgDuelOutOfBounds, SmsgDuelRequested, SmsgDuelWinner,
};
pub use self::error::CombatControlError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

mod attack;
mod combat_log;
mod duel;
mod error;

pub(crate) fn decode_empty(input: &[u8]) -> Result<(), CombatControlError> {
    let reader = Reader::new(input);
    reader.finish()?;
    Ok(())
}

pub(crate) fn encode_empty() -> Vec<u8> {
    Vec::new()
}

pub(crate) fn decode_full_guid_pair(input: &[u8]) -> Result<(Guid, Guid), CombatControlError> {
    let mut reader = Reader::new(input);
    let first = Guid::read_full(&mut reader)?;
    let second = Guid::read_full(&mut reader)?;
    reader.finish()?;
    Ok((first, second))
}

pub(crate) fn encode_full_guid_pair(
    first: Guid,
    second: Guid,
) -> Result<Vec<u8>, CombatControlError> {
    let mut writer = Writer::with_capacity(16)?;
    writer.write_u64_le(first.value())?;
    writer.write_u64_le(second.value())?;
    Ok(writer.finish())
}
