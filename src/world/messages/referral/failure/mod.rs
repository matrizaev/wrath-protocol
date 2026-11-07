//! Result-selected refer-a-friend failure body.

use super::ReferralError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{PrimitiveError, WireCString};

/// Wire message: `SMSG_REFER_A_FRIEND_FAILURE` (S→C, opcode `0x0421`).
///
/// Body starts with a full-width little-endian result `u32`. Result 9 alone
/// carries a raw-byte NUL-terminated target name, scanned within the supplied
/// body. The native 48-byte destination does not establish a wire-length cap.
/// This codec rejects unsupported result values per SPEC-060 even though
/// native UI forwards non-9 values.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgReferAFriendFailure {
    result: ReferAFriendFailureCode,
    target_name: Option<WireCString>,
}

impl SmsgReferAFriendFailure {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0421;

    /// Constructs a failure after validating result/name coupling.
    ///
    /// # Errors
    /// Returns a selector/name-presence mismatch.
    pub fn try_new(
        result: ReferAFriendFailureCode,
        target_name: Option<WireCString>,
    ) -> Result<Self, ReferralError> {
        validate_target_name(result, target_name.as_ref())?;
        Ok(Self {
            result,
            target_name,
        })
    }

    /// Returns the validated result selector.
    pub const fn result(&self) -> ReferAFriendFailureCode {
        self.result
    }

    /// Borrows the optional raw target-name bytes.
    #[must_use]
    pub fn target_name(&self) -> Option<&WireCString> {
        self.target_name.as_ref()
    }

    /// Decodes the full-width result and its result-9 name tail, bounded by the
    /// supplied body.
    ///
    /// # Errors
    /// Returns typed read/primitive errors or the full unsupported result value.
    pub fn decode_body(input: &[u8]) -> Result<Self, ReferralError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ReferralError> {
        let raw_result = reader.read_u32_le()?;
        let result = ReferAFriendFailureCode::try_from(raw_result)?;
        let target_name = if result == ReferAFriendFailureCode::NotInGroup {
            let name = reader.c_string().map_err(PrimitiveError::from)?;
            Some(WireCString::try_from_bytes(name)?)
        } else {
            None
        };
        Self::try_new(result, target_name)
    }

    /// Returns the checked complete-body length.
    ///
    /// # Errors
    /// Returns validation or checked-size errors if the value was not
    /// constructed through [`Self::try_new`].
    pub fn encoded_body_len(&self) -> Result<usize, ReferralError> {
        validate_target_name(self.result, self.target_name.as_ref())?;
        let name_len = self
            .target_name
            .as_ref()
            .map(WireCString::encoded_nul_len)
            .transpose()?;
        4_usize
            .checked_add(name_len.unwrap_or(0))
            .ok_or(ReferralError::Write(
                crate::codec::WriteError::LengthOverflow {
                    field: "refer-a-friend failure body",
                },
            ))
    }

    /// Encodes the full result word and its optional raw C-string tail.
    ///
    /// # Errors
    /// Returns validation, allocation, or writer errors; no partial buffer
    /// escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ReferralError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.result.value())?;
        if let Some(target_name) = &self.target_name {
            target_name.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// Supported build-12340 refer-a-friend failure result values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ReferAFriendFailureCode {
    /// No failure.
    None,
    /// Target was not referred by this player.
    NotReferredBy,
    /// Target level exceeds grant eligibility.
    TargetTooHigh,
    /// Insufficient grantable levels remain.
    InsufficientGrantableLevels,
    /// Players are too far apart.
    TooFar,
    /// Players belong to different factions.
    DifferentFaction,
    /// Operation is not currently available.
    NotNow,
    /// Maximum grant level has been reached.
    GrantLevelMax,
    /// Target player could not be found.
    NoTarget,
    /// Target is not in the required group; carries a target name.
    NotInGroup,
    /// Maximum summon level has been reached.
    SummonLevelMax,
    /// Summon is on cooldown.
    SummonCooldown,
    /// Insufficient expansion level.
    InsufficientExpansionLevel,
    /// Target player is offline.
    SummonOffline,
}

impl ReferAFriendFailureCode {
    /// Returns the exact wire result value.
    #[must_use]
    pub const fn value(self) -> u32 {
        match self {
            Self::None => 0,
            Self::NotReferredBy => 1,
            Self::TargetTooHigh => 2,
            Self::InsufficientGrantableLevels => 3,
            Self::TooFar => 4,
            Self::DifferentFaction => 5,
            Self::NotNow => 6,
            Self::GrantLevelMax => 7,
            Self::NoTarget => 8,
            Self::NotInGroup => 9,
            Self::SummonLevelMax => 10,
            Self::SummonCooldown => 11,
            Self::InsufficientExpansionLevel => 12,
            Self::SummonOffline => 13,
        }
    }
}

impl TryFrom<u32> for ReferAFriendFailureCode {
    type Error = ReferralError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::NotReferredBy),
            2 => Ok(Self::TargetTooHigh),
            3 => Ok(Self::InsufficientGrantableLevels),
            4 => Ok(Self::TooFar),
            5 => Ok(Self::DifferentFaction),
            6 => Ok(Self::NotNow),
            7 => Ok(Self::GrantLevelMax),
            8 => Ok(Self::NoTarget),
            9 => Ok(Self::NotInGroup),
            10 => Ok(Self::SummonLevelMax),
            11 => Ok(Self::SummonCooldown),
            12 => Ok(Self::InsufficientExpansionLevel),
            13 => Ok(Self::SummonOffline),
            value => Err(ReferralError::UnsupportedFailureCode { value }),
        }
    }
}

fn validate_target_name(
    result: ReferAFriendFailureCode,
    target_name: Option<&WireCString>,
) -> Result<(), ReferralError> {
    let required = result == ReferAFriendFailureCode::NotInGroup;
    let present = target_name.is_some();
    if required != present {
        return Err(ReferralError::TargetNamePresenceMismatch {
            result,
            required,
            present,
        });
    }
    Ok(())
}
