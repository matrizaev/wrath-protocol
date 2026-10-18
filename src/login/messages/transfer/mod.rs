//! Login protocol-8 patch-transfer message codecs.
//!
//! Wire messages: `CMD_XFER_INITIATE` and `CMD_XFER_DATA` (S→C, opcodes
//! `0x30` and `0x31`), plus `CMD_XFER_ACCEPT`, `CMD_XFER_RESUME`, and
//! `CMD_XFER_CANCEL` (C→S, opcodes `0x32`–`0x34`).

pub use self::accept::CmsgTransferAccept;
pub use self::cancel::CmsgTransferCancel;
pub use self::data::SmsgTransferData;
pub use self::error::TransferError;
pub use self::initiate::SmsgTransferInitiate;
pub use self::resume::CmsgTransferResume;

mod accept;
mod cancel;
mod data;
mod error;
mod initiate;
mod resume;

const TRANSFER_INITIATE_OPCODE: u8 = 0x30;
const TRANSFER_DATA_OPCODE: u8 = 0x31;
const TRANSFER_ACCEPT_OPCODE: u8 = 0x32;
const TRANSFER_RESUME_OPCODE: u8 = 0x33;
const TRANSFER_CANCEL_OPCODE: u8 = 0x34;
const MAX_TRANSFER_FILENAME_LENGTH: usize = 254;
const MAX_TRANSFER_CHUNK_LENGTH: usize = 65_535;
const TRANSFER_INITIATE_FIXED_LENGTH: usize = 26;
const TRANSFER_INITIATE_SUFFIX_LENGTH: usize = 24;
const TRANSFER_DATA_FIXED_LENGTH: usize = 3;
const TRANSFER_RESUME_PACKET_LENGTH: usize = 9;
