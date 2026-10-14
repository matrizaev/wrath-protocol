use thiserror::Error;

use crate::codec::ReadError;
use crate::login::messages::challenge_request::ChallengeError;
use crate::login::messages::logon_challenge_reply::LogonChallengeError;
use crate::login::messages::logon_proof::LogonProofError;
use crate::login::messages::realm_list::RealmListError;
use crate::login::messages::reconnect::ReconnectError;
use crate::login::messages::survey::SurveyResultError;
use crate::login::messages::transfer::TransferError;

/// Direction of a login packet on the wire.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum LoginDirection {
    /// Packet originated at the client and travels to the server.
    ClientToServer,
    /// Packet originated at the server and travels to the client.
    ServerToClient,
}

/// Failure while inspecting, decoding, or encoding one login packet.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LoginFrameError {
    /// Opcode is not admitted in this login direction.
    #[error("unknown login opcode {opcode:#04x} in {direction:?} direction")]
    UnknownOpcode {
        /// Unrecognized opcode byte.
        opcode: u8,
        /// Direction in which the byte was received.
        direction: LoginDirection,
    },
    /// Opcode is admitted only in the opposite login direction.
    #[error("login opcode {opcode:#04x} is invalid in {direction:?} direction")]
    WrongDirection {
        /// Known opcode byte.
        opcode: u8,
        /// Direction in which the byte was received.
        direction: LoginDirection,
    },
    /// Shared byte-reader failure, including exact-mode trailing bytes.
    #[error("login packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Checked framing length arithmetic overflowed.
    #[error("login framing length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose framing length overflowed.
        field: &'static str,
    },
    /// Client challenge request codec failed.
    #[error("client challenge packet failed: {0}")]
    Challenge(#[source] ChallengeError),
    /// Server logon challenge reply codec failed.
    #[error("server logon challenge packet failed: {0}")]
    LogonChallenge(#[source] LogonChallengeError),
    /// Logon proof codec failed in either direction.
    #[error("logon proof packet failed: {0}")]
    LogonProof(#[source] LogonProofError),
    /// Client survey-result codec failed.
    #[error("survey-result packet failed: {0}")]
    Survey(#[source] SurveyResultError),
    /// Realm-list codec failed in either direction.
    #[error("realm-list packet failed: {0}")]
    Realm(#[source] RealmListError),
    /// Transfer codec failed in either direction.
    #[error("transfer packet failed: {0}")]
    Transfer(#[source] TransferError),
    /// Reconnect codec failed in either direction.
    #[error("reconnect packet failed: {0}")]
    Reconnect(#[source] ReconnectError),
}
