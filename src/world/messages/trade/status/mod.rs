//! Wire message: `SMSG_TRADE_STATUS` (S→C, opcode `0x0120`).

use super::TradeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One known build-12340 trade-status selector and its selected tail.
///
/// Unsupported u32 selectors are returned as [`TradeError::UnsupportedStatus`]
/// rather than silently interpreted as a status-only value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum TradeStatus {
    /// Selector 0: BUSY.
    Busy,
    /// Selector 1: `BEGIN_TRADE`, followed by partner's full GUID.
    BeginTrade {
        /// Full partner GUID.
        partner: Guid,
    },
    /// Selector 2: `OPEN_WINDOW`, followed by native trade ID.
    OpenWindow {
        /// Raw trade identifier.
        trade_id: u32,
    },
    /// Selector 3: `TRADE_CANCELED`.
    TradeCanceled,
    /// Selector 4: `TRADE_ACCEPT`.
    TradeAccept,
    /// Selector 5: `BUSY_2`.
    Busy2,
    /// Selector 6: `NO_TARGET`.
    NoTarget,
    /// Selector 7: `BACK_TO_TRADE`.
    BackToTrade,
    /// Selector 8: `TRADE_COMPLETE`.
    TradeComplete,
    /// Selector 9: `TRADE_REJECTED`.
    TradeRejected,
    /// Selector 10: `TARGET_TOO_FAR`.
    TargetTooFar,
    /// Selector 11: `WRONG_FACTION`; body has no tail.
    WrongFaction,
    /// Selector 12: `CLOSE_WINDOW`, with all selected raw fields.
    CloseWindow {
        /// Raw inventory-result u32; does not select a body layout.
        inventory_result: u32,
        /// Raw target-error octet; not normalized to bool.
        target_error: u8,
        /// Raw item ID associated with the inventory-limit result.
        limited_item_id: u32,
    },
    /// Selector 13: known status-only selector with no asserted semantic label.
    Unknown13,
    /// Selector 14: `IGNORE_YOU`.
    IgnoreYou,
    /// Selector 15: `YOU_STUNNED`.
    YouStunned,
    /// Selector 16: `TARGET_STUNNED`.
    TargetStunned,
    /// Selector 17: `YOU_DEAD`.
    YouDead,
    /// Selector 18: `TARGET_DEAD`.
    TargetDead,
    /// Selector 19: `YOU_LOGOUT`.
    YouLogout,
    /// Selector 20: `TARGET_LOGOUT`.
    TargetLogout,
    /// Selector 21: `TRIAL_ACCOUNT`.
    TrialAccount,
    /// Selector 22: raw slot tail; source labels disagree on its meaning.
    Status22 {
        /// Raw slot octet, including values such as `0xFF`.
        slot: u8,
    },
    /// Selector 23: `NOT_ON_TAPLIST`.
    Status23 {
        /// Raw slot octet.
        slot: u8,
    },
}

/// Server-to-client trade status body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTradeStatus {
    /// Known selector and exactly its selected wire fields.
    pub status: TradeStatus,
}

impl SmsgTradeStatus {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0120;

    /// Decodes one complete status body.
    ///
    /// The u32 selector selects either no tail, a full u64 GUID, a u32 trade ID,
    /// a u32/u8/u32 close tail, or a raw slot octet. No application state is
    /// changed.
    ///
    /// # Errors
    /// Returns truncation, trailing bytes, or the full unsupported selector.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, TradeError> {
        let selector = reader.read_u32_le()?;
        let status = match selector {
            0 => TradeStatus::Busy,
            1 => TradeStatus::BeginTrade {
                partner: Guid::new(reader.read_u64_le()?),
            },
            2 => TradeStatus::OpenWindow {
                trade_id: reader.read_u32_le()?,
            },
            3 => TradeStatus::TradeCanceled,
            4 => TradeStatus::TradeAccept,
            5 => TradeStatus::Busy2,
            6 => TradeStatus::NoTarget,
            7 => TradeStatus::BackToTrade,
            8 => TradeStatus::TradeComplete,
            9 => TradeStatus::TradeRejected,
            10 => TradeStatus::TargetTooFar,
            11 => TradeStatus::WrongFaction,
            12 => TradeStatus::CloseWindow {
                inventory_result: reader.read_u32_le()?,
                target_error: reader.read_u8()?,
                limited_item_id: reader.read_u32_le()?,
            },
            13 => TradeStatus::Unknown13,
            14 => TradeStatus::IgnoreYou,
            15 => TradeStatus::YouStunned,
            16 => TradeStatus::TargetStunned,
            17 => TradeStatus::YouDead,
            18 => TradeStatus::TargetDead,
            19 => TradeStatus::YouLogout,
            20 => TradeStatus::TargetLogout,
            21 => TradeStatus::TrialAccount,
            22 => TradeStatus::Status22 {
                slot: reader.read_u8()?,
            },
            23 => TradeStatus::Status23 {
                slot: reader.read_u8()?,
            },
            actual => return Err(TradeError::UnsupportedStatus { actual }),
        };
        Ok(Self { status })
    }

    /// Returns the exact body length selected by the status variant.
    ///
    /// # Errors
    /// Every known status layout has a fixed, representable size.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, TradeError> {
        Ok(match self.status {
            TradeStatus::BeginTrade { .. } => 12,
            TradeStatus::OpenWindow { .. } => 8,
            TradeStatus::CloseWindow { .. } => 13,
            TradeStatus::Status22 { .. } | TradeStatus::Status23 { .. } => 5,
            _ => 4,
        })
    }

    /// Encodes the selector and exactly its selected tail.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        match self.status {
            TradeStatus::Busy => writer.write_u32_le(0)?,
            TradeStatus::BeginTrade { partner } => {
                writer.write_u32_le(1)?;
                writer.write_u64_le(partner.value())?;
            }
            TradeStatus::OpenWindow { trade_id } => {
                writer.write_u32_le(2)?;
                writer.write_u32_le(trade_id)?;
            }
            TradeStatus::TradeCanceled => writer.write_u32_le(3)?,
            TradeStatus::TradeAccept => writer.write_u32_le(4)?,
            TradeStatus::Busy2 => writer.write_u32_le(5)?,
            TradeStatus::NoTarget => writer.write_u32_le(6)?,
            TradeStatus::BackToTrade => writer.write_u32_le(7)?,
            TradeStatus::TradeComplete => writer.write_u32_le(8)?,
            TradeStatus::TradeRejected => writer.write_u32_le(9)?,
            TradeStatus::TargetTooFar => writer.write_u32_le(10)?,
            TradeStatus::WrongFaction => writer.write_u32_le(11)?,
            TradeStatus::CloseWindow {
                inventory_result,
                target_error,
                limited_item_id,
            } => {
                writer.write_u32_le(12)?;
                writer.write_u32_le(inventory_result)?;
                writer.write_u8(target_error)?;
                writer.write_u32_le(limited_item_id)?;
            }
            TradeStatus::Unknown13 => writer.write_u32_le(13)?,
            TradeStatus::IgnoreYou => writer.write_u32_le(14)?,
            TradeStatus::YouStunned => writer.write_u32_le(15)?,
            TradeStatus::TargetStunned => writer.write_u32_le(16)?,
            TradeStatus::YouDead => writer.write_u32_le(17)?,
            TradeStatus::TargetDead => writer.write_u32_le(18)?,
            TradeStatus::YouLogout => writer.write_u32_le(19)?,
            TradeStatus::TargetLogout => writer.write_u32_le(20)?,
            TradeStatus::TrialAccount => writer.write_u32_le(21)?,
            TradeStatus::Status22 { slot } => {
                writer.write_u32_le(22)?;
                writer.write_u8(slot)?;
            }
            TradeStatus::Status23 { slot } => {
                writer.write_u32_le(23)?;
                writer.write_u8(slot)?;
            }
        }
        Ok(writer.finish())
    }
}
