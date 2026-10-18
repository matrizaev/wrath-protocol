//! Reconnect challenge replies and proof packets for login protocol 8.
//!
//! Wire messages: `CMD_AUTH_RECONNECT_CHALLENGE_Server` (S→C, opcode `0x02`),
//! `CMD_AUTH_RECONNECT_PROOF_Client` (C→S, opcode `0x03`), and
//! `CMD_AUTH_RECONNECT_PROOF_Server` (S→C, opcode `0x03`).

pub use self::challenge_server::SmsgReconnectChallengeReply;
pub use self::error::ReconnectError;
pub use self::proof_client::CmsgReconnectProof;
pub use self::proof_server::SmsgReconnectProofReply;

mod challenge_server;
mod error;
mod proof_client;
mod proof_server;

const CHALLENGE_OPCODE: u8 = 0x02;
const PROOF_OPCODE: u8 = 0x03;
const CHALLENGE_FAILURE_LENGTH: usize = 2;
const CHALLENGE_SUCCESS_LENGTH: usize = 34;
const PROOF_FIXED_LENGTH: usize = 58;
const TELEMETRY_KEY_LENGTH: usize = 30;
const SERVER_PROOF_FAILURE_LENGTH: usize = 2;
const SERVER_PROOF_SUCCESS_LENGTH: usize = 4;
