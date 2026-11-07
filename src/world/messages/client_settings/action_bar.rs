//! Player action-button request and action-bar update bodies.

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// One raw four-byte action-button word shared by `CMSG_SET_ACTION_BUTTON`
/// and `SMSG_ACTION_BUTTONS`.
///
/// Native code and `AzerothCore` carry this as a packed `u32`; preserve all bits
/// instead of applying action-type or application-policy interpretation.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct ActionButton {
    packed_data: u32,
}

impl ActionButton {
    /// Preserves the complete raw wire word.
    pub const fn new(packed_data: u32) -> Self {
        Self { packed_data }
    }

    /// Returns the complete raw wire word.
    #[must_use]
    pub const fn packed_data(self) -> u32 {
        self.packed_data
    }
}

/// Client-to-server action-bar toggle update (`CMSG_SET_ACTIONBAR_TOGGLES`).
///
/// The body is one raw octet. Preserve all bits; UI conventions do not narrow
/// protocol validity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetActionbarToggles {
    action_bar: u8,
}

impl CmsgSetActionbarToggles {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02BF;

    /// Creates an update preserving every toggle bit.
    pub const fn new(action_bar: u8) -> Self {
        Self { action_bar }
    }

    /// Returns the raw toggle octet.
    #[must_use]
    pub const fn action_bar(&self) -> u8 {
        self.action_bar
    }

    /// Decodes exactly one body octet.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let action_bar = reader.read_u8()?;
        reader.finish()?;
        Ok(Self { action_bar })
    }

    /// Returns the fixed one-byte body length.
    ///
    /// # Errors
    /// This fixed-width length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(1)
    }

    /// Encodes the raw toggle octet.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.action_bar)?;
        Ok(writer.finish())
    }
}

/// Client-to-server update for one action-bar slot.
///
/// Body is one button octet followed by one raw four-byte [`ActionButton`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetActionButton {
    button: u8,
    action: ActionButton,
}

impl CmsgSetActionButton {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0128;

    /// Creates a request without restricting raw slot or action-word values.
    pub const fn new(button: u8, action: ActionButton) -> Self {
        Self { button, action }
    }

    /// Returns the raw slot octet.
    #[must_use]
    pub const fn button(&self) -> u8 {
        self.button
    }

    /// Returns the raw packed action word.
    pub const fn action(&self) -> ActionButton {
        self.action
    }

    /// Decodes exactly five body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let message = Self {
            button: reader.read_u8()?,
            action: ActionButton::new(reader.read_u32_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns the fixed body length, five bytes.
    ///
    /// # Errors
    /// This fixed-width length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(5)
    }

    /// Encodes the button octet and packed action word.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.button)?;
        writer.write_u32_le(self.action.packed_data)?;
        Ok(writer.finish())
    }
}

/// Server-to-client action-bar update.
///
/// Native layout is a raw behavior octet followed by 144 packed u32 words for
/// behaviors 0 and 1. Behavior 2 carries no words. Other raw behaviors remain
/// preserved, and the native handler returns before reading any records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgActionButtons {
    behavior: u8,
    buttons: Option<[ActionButton; 144]>,
}

impl SmsgActionButtons {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0129;

    /// Constructs an update while enforcing native selector-dependent shape.
    ///
    /// Behaviors `0` and `1` require all 144 button words; behavior `2` and
    /// unknown raw behaviors use the selector-only native reader path.
    ///
    /// # Errors
    /// Returns [`ClientSettingsError::ActionButtonsDataMismatch`] if body shape
    /// conflicts with behavior selector.
    pub fn new(
        behavior: u8,
        buttons: Option<[ActionButton; 144]>,
    ) -> Result<Self, ClientSettingsError> {
        let has_array = behavior == 0 || behavior == 1;
        if has_array != buttons.is_some() {
            return Err(ClientSettingsError::ActionButtonsDataMismatch {
                behavior,
                has_button_data: buttons.is_some(),
            });
        }
        Ok(Self { behavior, buttons })
    }

    /// Returns the raw behavior octet.
    #[must_use]
    pub const fn behavior(&self) -> u8 {
        self.behavior
    }

    /// Returns all 144 raw button words for behaviors `0` and `1`; otherwise `None`.
    #[must_use]
    pub const fn buttons(&self) -> Option<&[ActionButton; 144]> {
        self.buttons.as_ref()
    }

    /// Decodes the behavior and its conditional fixed-size button array.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ClientSettingsError> {
        let behavior = reader.read_u8()?;
        let buttons = if behavior == 0 || behavior == 1 {
            let mut buttons = [ActionButton::default(); 144];
            for button in &mut buttons {
                *button = ActionButton::new(reader.read_u32_le()?);
            }
            Some(buttons)
        } else {
            None
        };
        Self::new(behavior, buttons)
    }

    /// Returns 577 bytes for behaviors `0` and `1`, otherwise one byte.
    ///
    /// # Errors
    /// This selector-validated length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        if self.behavior == 0 || self.behavior == 1 {
            Ok(577)
        } else {
            Ok(1)
        }
    }

    /// Encodes behavior and any conditional 144-word array.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.behavior)?;
        if let Some(buttons) = &self.buttons {
            for button in buttons {
                writer.write_u32_le(button.packed_data)?;
            }
        }
        Ok(writer.finish())
    }
}
