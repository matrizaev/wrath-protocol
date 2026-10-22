/// Raw voice-chat and microphone setting octets carried by `0x03AF`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct VoiceControl {
    /// Raw voice-chat setting byte.
    pub voice_enabled: u8,
    /// Raw microphone setting byte.
    pub microphone_enabled: u8,
}
