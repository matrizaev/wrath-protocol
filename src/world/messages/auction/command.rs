use super::AuctionError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Lossless command-result branch selected by native action/result words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum AuctionCommandResult {
    /// Result word zero; action `2` carries a minimum-increment word.
    Success {
        /// `Some` only for action `2`.
        minimum_increment: Option<u32>,
    },
    /// Result word one; native reads a raw u32 inventory result.
    InventoryError {
        /// Raw inventory result word.
        inventory_result: u32,
    },
    /// Native result word five; bidder GUID, bid, and minimum increment follow.
    HigherBid {
        /// Full bidder GUID.
        bidder: Guid,
        /// Raw bid amount.
        bid: u32,
        /// Raw minimum-increment word.
        minimum_increment: u32,
    },
    /// Any other result selector, retained without interpretation or tail.
    Other {
        /// Raw result selector, excluding native selectors 0, 1, and 5.
        code: u32,
    },
}

impl AuctionCommandResult {
    const fn code(self) -> u32 {
        match self {
            Self::Success { .. } => 0,
            Self::InventoryError { .. } => 1,
            Self::HigherBid { .. } => 5,
            Self::Other { code } => code,
        }
    }

    const fn tail_len(self) -> usize {
        match self {
            Self::HigherBid { .. } => 16,
            Self::Success {
                minimum_increment: Some(_),
            }
            | Self::InventoryError { .. } => 4,
            Self::Success {
                minimum_increment: None,
            }
            | Self::Other { .. } => 0,
        }
    }
}

/// Server-to-client auction command result (`0x025B`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionCommandResult {
    auction_id: u32,
    action: u32,
    result: AuctionCommandResult,
}

impl SmsgAuctionCommandResult {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x025B;

    /// Creates a command result whose branch agrees with raw action selector.
    ///
    /// Native result zero with action `2` requires `Success { minimum_increment:
    /// Some(_) }`; all other success actions require `None`. `Other` cannot use
    /// native branch selectors 0, 1, or 5.
    ///
    /// # Errors
    /// Returns `CommandResultMismatch` for an inconsistent selector/branch pair.
    pub fn try_new(
        auction_id: u32,
        action: u32,
        result: AuctionCommandResult,
    ) -> Result<Self, AuctionError> {
        let result_code = result.code();
        let valid = match result {
            AuctionCommandResult::Success { minimum_increment } => {
                (action == 2) == minimum_increment.is_some()
            }
            AuctionCommandResult::InventoryError { .. }
            | AuctionCommandResult::HigherBid { .. } => true,
            AuctionCommandResult::Other { .. } => !matches!(result_code, 0 | 1 | 5),
        };
        if !valid {
            return Err(AuctionError::CommandResultMismatch {
                action,
                result: result_code,
            });
        }
        Ok(Self {
            auction_id,
            action,
            result,
        })
    }

    /// Auction identifier.
    #[must_use]
    pub const fn auction_id(&self) -> u32 {
        self.auction_id
    }

    /// Raw action selector.
    #[must_use]
    pub const fn action(&self) -> u32 {
        self.action
    }

    /// Exact result selector and selected tail.
    pub const fn result(&self) -> AuctionCommandResult {
        self.result
    }

    /// Decodes one complete command result using native selector branches.
    ///
    /// Result one has a raw u32 inventory tail. Native result five has bidder,
    /// bid, and increment words; result zero/action two has an increment word.
    /// Unknown result words are retained as no-tail `Other` values.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        let auction_id = reader.read_u32_le()?;
        let action = reader.read_u32_le()?;
        let result_code = reader.read_u32_le()?;
        let result = match result_code {
            0 if action == 2 => AuctionCommandResult::Success {
                minimum_increment: Some(reader.read_u32_le()?),
            },
            0 => AuctionCommandResult::Success {
                minimum_increment: None,
            },
            1 => AuctionCommandResult::InventoryError {
                inventory_result: reader.read_u32_le()?,
            },
            5 => AuctionCommandResult::HigherBid {
                bidder: Guid::new(reader.read_u64_le()?),
                bid: reader.read_u32_le()?,
                minimum_increment: reader.read_u32_le()?,
            },
            code => AuctionCommandResult::Other { code },
        };
        Self::try_new(auction_id, action, result)
    }

    /// Returns exact body length for the selected branch.
    ///
    /// # Errors
    /// The validated selectors have fixed, representable widths.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        12_usize
            .checked_add(self.result.tail_len())
            .ok_or(AuctionError::LengthOverflow {
                field: "SMSG_AUCTION_COMMAND_RESULT body",
            })
    }

    /// Encodes the selected command-result branch without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.auction_id)?;
        writer.write_u32_le(self.action)?;
        writer.write_u32_le(self.result.code())?;
        match self.result {
            AuctionCommandResult::Success {
                minimum_increment: Some(minimum_increment),
            } => writer.write_u32_le(minimum_increment)?,
            AuctionCommandResult::InventoryError { inventory_result } => {
                writer.write_u32_le(inventory_result)?;
            }
            AuctionCommandResult::HigherBid {
                bidder,
                bid,
                minimum_increment,
            } => {
                writer.write_u64_le(bidder.value())?;
                writer.write_u32_le(bid)?;
                writer.write_u32_le(minimum_increment)?;
            }
            AuctionCommandResult::Success {
                minimum_increment: None,
            }
            | AuctionCommandResult::Other { .. } => {}
        }
        Ok(writer.finish())
    }
}
