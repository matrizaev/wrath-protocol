//! `SMSG_MINIGAME_SETUP` (S→C, opcode `0x02F6`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// The only successful minigame setup selector evidenced in build 12340.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum MinigameType {
    /// Native `TicTacToe` minigame selector, raw value 1.
    TicTacToe,
}

impl MinigameType {
    /// Returns selector's raw wire byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        match self {
            Self::TicTacToe => 1,
        }
    }
}

impl TryFrom<u8> for MinigameType {
    type Error = DanceMinigameError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::TicTacToe),
            value => Err(DanceMinigameError::UnsupportedLayout {
                selector: "game_type",
                value,
            }),
        }
    }
}

/// Validated setup payload with a state-selected final byte.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMinigameSetup {
    guid: Guid,
    game_type: MinigameType,
    state: u8,
    unknown_0010: u64,
    unknown_0018: u64,
    board: [u8; 64],
    state_2_value: Option<u8>,
}

impl SmsgMinigameSetup {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02F6;

    /// Constructs a setup and validates state-2 tail coupling.
    ///
    /// # Errors
    /// Returns `SetupTailMismatch` when state 2 and tail presence disagree.
    pub fn try_new(
        guid: Guid,
        game_type: MinigameType,
        state: u8,
        unknown_0010: u64,
        unknown_0018: u64,
        board: [u8; 64],
        state_2_value: Option<u8>,
    ) -> Result<Self, DanceMinigameError> {
        validate_tail(state, state_2_value)?;
        Ok(Self {
            guid,
            game_type,
            state,
            unknown_0010,
            unknown_0018,
            board,
            state_2_value,
        })
    }

    /// Returns full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Returns validated game type.
    pub const fn game_type(&self) -> MinigameType {
        self.game_type
    }
    /// Returns raw state selector.
    #[must_use]
    pub const fn state(&self) -> u8 {
        self.state
    }
    /// Returns first raw unknown word.
    #[must_use]
    pub const fn unknown_0010(&self) -> u64 {
        self.unknown_0010
    }
    /// Returns second raw unknown word.
    #[must_use]
    pub const fn unknown_0018(&self) -> u64 {
        self.unknown_0018
    }
    /// Borrows all 64 board bytes.
    #[must_use]
    pub const fn board(&self) -> &[u8; 64] {
        &self.board
    }
    /// Returns state-2-only raw byte.
    #[must_use]
    pub const fn state_2_value(&self) -> Option<u8> {
        self.state_2_value
    }

    /// Decodes the exact native field sequence and state-selected tail.
    ///
    /// # Errors
    /// Returns typed read/selector errors for malformed or unsupported input.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DanceMinigameError> {
        let guid = Guid::read_full(reader)?;
        let game_type = MinigameType::try_from(reader.read_u8()?)?;
        let state = reader.read_u8()?;
        let unknown_0010 = reader.read_u64_le()?;
        let unknown_0018 = reader.read_u64_le()?;
        let board = reader.read_array::<64>()?;
        let state_2_value = if state == 2 {
            Some(reader.read_u8()?)
        } else {
            None
        };
        Self::try_new(
            guid,
            game_type,
            state,
            unknown_0010,
            unknown_0018,
            board,
            state_2_value,
        )
    }

    /// Returns exact body length (90 bytes, or 91 when state is 2).
    ///
    /// # Errors
    /// Returns `SetupTailMismatch` if an invalid value was somehow constructed.
    pub fn encoded_body_len(&self) -> Result<usize, DanceMinigameError> {
        validate_tail(self.state, self.state_2_value)?;
        Ok(if self.state == 2 { 91 } else { 90 })
    }

    /// Encodes setup into a fresh buffer; no partial output escapes on error.
    ///
    /// # Errors
    /// Returns a typed validation, allocation, or writer error.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.game_type.value())?;
        writer.write_u8(self.state)?;
        writer.write_u64_le(self.unknown_0010)?;
        writer.write_u64_le(self.unknown_0018)?;
        writer.write_bytes(&self.board)?;
        if let Some(value) = self.state_2_value {
            writer.write_u8(value)?;
        }
        Ok(writer.finish())
    }
}

fn validate_tail(state: u8, state_2_value: Option<u8>) -> Result<(), DanceMinigameError> {
    let required = state == 2;
    let present = state_2_value.is_some();
    if required != present {
        return Err(DanceMinigameError::SetupTailMismatch {
            state,
            required,
            present,
        });
    }
    Ok(())
}
