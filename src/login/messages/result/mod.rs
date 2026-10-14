use thiserror::Error;

/// Raw result byte shared by login server replies.
///
/// Result `0x00` denotes success where message contract selects that branch.
/// Every other byte remains representable; catalogs do not determine packet
/// shape or reject unknown values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LoginResult(u8);

impl LoginResult {
    /// Successful login result.
    pub const SUCCESS: Self = Self(0x00);
    /// First reserved/unknown failure result.
    pub const FAIL_UNKNOWN0: Self = Self(0x01);
    /// Second reserved/unknown failure result.
    pub const FAIL_UNKNOWN1: Self = Self(0x02);
    /// Banned account.
    pub const FAIL_BANNED: Self = Self(0x03);
    /// Unknown account.
    pub const FAIL_UNKNOWN_ACCOUNT: Self = Self(0x04);
    /// Incorrect password.
    pub const FAIL_INCORRECT_PASSWORD: Self = Self(0x05);
    /// Account already online.
    pub const FAIL_ALREADY_ONLINE: Self = Self(0x06);
    /// No game time.
    pub const FAIL_NO_TIME: Self = Self(0x07);
    /// Authentication database busy.
    pub const FAIL_DB_BUSY: Self = Self(0x08);
    /// Invalid client version.
    pub const FAIL_VERSION_INVALID: Self = Self(0x09);
    /// Client should download an update file.
    pub const LOGIN_DOWNLOAD_FILE: Self = Self(0x0a);
    /// Invalid server.
    pub const FAIL_INVALID_SERVER: Self = Self(0x0b);
    /// Account suspended.
    pub const FAIL_SUSPENDED: Self = Self(0x0c);
    /// Account has no access.
    pub const FAIL_NO_ACCESS: Self = Self(0x0d);
    /// Successful survey result.
    pub const SUCCESS_SURVEY: Self = Self(0x0e);
    /// Parental-control restriction.
    pub const FAIL_PARENTAL_CONTROL: Self = Self(0x0f);
    /// Account locked by enforcement.
    pub const FAIL_LOCKED_ENFORCED: Self = Self(0x10);
    /// Trial period ended.
    pub const FAIL_TRIAL_ENDED: Self = Self(0x11);
    /// Battle.net account required.
    pub const FAIL_USE_BATTLENET: Self = Self(0x12);
    /// Anti-indulgence restriction.
    pub const FAIL_ANTI_INDULGENCE: Self = Self(0x13);
    /// Account expired.
    pub const FAIL_EXPIRED: Self = Self(0x14);
    /// No game account is associated with the login.
    pub const FAIL_NO_GAME_ACCOUNT: Self = Self(0x15);
    /// Account chargeback restriction.
    pub const FAIL_CHARGEBACK: Self = Self(0x16);
    /// Internet game room requires Battle.net.
    pub const FAIL_INTERNET_GAME_ROOM_WITHOUT_BATTLENET: Self = Self(0x17);
    /// Game account is locked.
    pub const FAIL_GAME_ACCOUNT_LOCKED: Self = Self(0x18);
    /// Country-lock mismatch; operationally emitted by `AzerothCore`.
    pub const FAIL_UNLOCKABLE_LOCK: Self = Self(0x19);
    /// Account conversion is required.
    pub const FAIL_CONVERSION_REQUIRED: Self = Self(0x20);
    /// Disconnected result.
    pub const FAIL_DISCONNECTED: Self = Self(0xff);

    /// Constructs a result while preserving any raw byte.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns the unmodified wire result byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

impl From<u8> for LoginResult {
    fn from(value: u8) -> Self {
        Self::new(value)
    }
}

impl From<LoginResult> for u8 {
    fn from(value: LoginResult) -> Self {
        value.value()
    }
}

/// A login result known to select a failure branch in its owning message.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LoginFailure(LoginResult);

impl LoginFailure {
    /// Returns the preserved nonzero result.
    pub const fn result(self) -> LoginResult {
        self.0
    }

    /// Returns the preserved nonzero wire byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0.value()
    }
}

impl TryFrom<LoginResult> for LoginFailure {
    type Error = LoginResultError;

    fn try_from(result: LoginResult) -> Result<Self, Self::Error> {
        if result == LoginResult::SUCCESS {
            Err(LoginResultError::NotFailure {
                actual: result.value(),
            })
        } else {
            Ok(Self(result))
        }
    }
}

/// Failure converting a raw login result into a failure-only value.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[must_use]
pub enum LoginResultError {
    /// Success result cannot inhabit [`LoginFailure`].
    #[error("login result {actual:#04x} is success, not failure")]
    NotFailure {
        /// Raw success result byte.
        actual: u8,
    },
}
