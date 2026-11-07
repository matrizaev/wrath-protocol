//! Server-to-client chat delivery (`SMSG_MESSAGECHAT`, opcode `0x0096`).

use super::{ChatError, validate_native_c_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString, WireSizedNul};

const COMMON_PREFIX_LEN: usize = 17;
const GUID_LEN: usize = 8;
const MESSAGE_MIN_LEN: usize = 5;
const CHANNEL_NAME_MAX_WIRE_LEN: usize = 128;
const TAG_LEN: usize = 1;
const U32_LEN: usize = 4;
const GUID_HIGH_NIBBLE_MASK: u64 = 0xF000_0000;
const GUID_NATIVE_NAME_MASK: u64 = 0xF0F0_0000;
const GUID_NATIVE_NO_NAME: u64 = 0xF040_0000;
const GUID_NATIVE_GENERIC_MASK: u64 = 0xF07F_FFFF;
const GUID_LOW_MASK: u64 = 0xFFFF_FFFF;

/// Type-selected fields between common server-chat prefix and message text.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgMessageChatRoute {
    /// Monster-like chat: counted sender name, full target GUID, optional counted target name.
    Monster {
        /// Sender name with u32 byte count including final NUL.
        sender_name: WireSizedNul,
        /// Full target GUID.
        target: Guid,
        /// Counted target name selected by native GUID-mask branch.
        target_name: Option<WireSizedNul>,
    },
    /// Foreign whisper: counted sender name and full target GUID.
    ForeignWhisper {
        /// Sender name with u32 byte count including final NUL.
        sender_name: WireSizedNul,
        /// Full target GUID.
        target: Guid,
    },
    /// Battleground system chat: full target GUID and optional counted target name.
    BattlegroundSystem {
        /// Full target GUID.
        target: Guid,
        /// Counted target name selected by native GUID-mask branch.
        target_name: Option<WireSizedNul>,
    },
    /// Channel chat: native-bounded channel `CString` and full target GUID.
    Channel {
        /// Channel name as raw bytes, excluding wire NUL; maximum 127 content
        /// bytes because native destination capacity is 128 including NUL.
        channel_name: WireCString,
        /// Full target GUID.
        target: Guid,
    },
    /// Achievement chat: full target GUID; achievement identifier follows tag.
    Achievement {
        /// Full target GUID.
        target: Guid,
    },
    /// All other raw chat types: full target GUID.
    Other {
        /// Full target GUID.
        target: Guid,
    },
}

/// Complete server chat-delivery body with raw selectors and type-selected fields.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMessageChat {
    chat_type: u8,
    language: u32,
    sender: Guid,
    flags: u32,
    route: SmsgMessageChatRoute,
    message: WireSizedNul,
    tag: u8,
    achievement_id: Option<u32>,
}

impl SmsgMessageChat {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0096;

    /// Achievement chat type.
    pub const ACHIEVEMENT_CHAT_TYPE: u8 = 0x30;

    /// Guild achievement chat type.
    pub const GUILD_ACHIEVEMENT_CHAT_TYPE: u8 = 0x31;

    /// Creates a body after checking type-selected route and suffix presence.
    ///
    /// Achievement types require a raw achievement ID after the chat tag;
    /// other types forbid it. This matches the pinned `AzerothCore` writer and
    /// wowm declaration. Native reads stop after the tag; its EOF policy is
    /// unproven and is not inferred here.
    ///
    /// # Errors
    /// Returns a typed error when route, native channel-name capacity,
    /// conditional target-name, or achievement-tail presence contradicts the
    /// selected wire layout.
    #[expect(
        clippy::too_many_arguments,
        reason = "chat body has independent common fields, type-selected route, text, tag, and achievement suffix"
    )]
    pub fn try_new(
        chat_type: u8,
        language: u32,
        sender: Guid,
        flags: u32,
        route: SmsgMessageChatRoute,
        message: WireSizedNul,
        tag: u8,
        achievement_id: Option<u32>,
    ) -> Result<Self, ChatError> {
        validate_route(chat_type, &route)?;
        let expected_achievement = is_achievement_type(chat_type);
        let actual_achievement = achievement_id.is_some();
        if expected_achievement != actual_achievement {
            return Err(ChatError::InvalidConditionalPresence {
                field: "achievement ID",
                expected: expected_achievement,
                actual: actual_achievement,
            });
        }
        Ok(Self {
            chat_type,
            language,
            sender,
            flags,
            route,
            message,
            tag,
            achievement_id,
        })
    }

    /// Raw chat-type octet.
    #[must_use]
    pub const fn chat_type(&self) -> u8 {
        self.chat_type
    }

    /// Raw language word.
    #[must_use]
    pub const fn language(&self) -> u32 {
        self.language
    }

    /// Full sender GUID.
    pub const fn sender(&self) -> Guid {
        self.sender
    }

    /// Raw flags word.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }

    /// Type-selected route fields.
    #[must_use]
    pub const fn route(&self) -> &SmsgMessageChatRoute {
        &self.route
    }

    /// Counted message bytes, excluding the final wire NUL.
    #[must_use]
    pub const fn message(&self) -> &WireSizedNul {
        &self.message
    }

    /// Raw chat-tag octet.
    #[must_use]
    pub const fn tag(&self) -> u8 {
        self.tag
    }

    /// Raw achievement identifier, present only for achievement chat types.
    #[must_use]
    pub const fn achievement_id(&self) -> Option<u32> {
        self.achievement_id
    }

    /// Decodes complete body using raw chat type and native conditional route fields.
    ///
    /// Common prefix is `chat_type:u8, language:u32, sender:u64, flags:u32`.
    /// Counted strings use u32 lengths including final NUL. Channel name uses
    /// `CString` bounded to 128 wire bytes including NUL by native
    /// `CDataStore::GetString`. Achievement types include one u32 after tag
    /// per matching `AzerothCore` and wowm layouts. Counted byte spans are checked against
    /// required suffixes before allocation. Complete decoding rejects trailing
    /// bytes; native EOF policy remains unknown.
    ///
    /// # Errors
    /// Returns typed truncation, invalid string/count, conditional-layout,
    /// allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let chat_type = reader.read_u8()?;
        let language = reader.read_u32_le()?;
        let sender = Guid::new(reader.read_u64_le()?);
        let flags = reader.read_u32_le()?;
        let route = decode_route(chat_type, reader)?;
        let achievement_tail_len = if is_achievement_type(chat_type) {
            U32_LEN
        } else {
            0
        };
        let message_minimum = checked_add(TAG_LEN, achievement_tail_len, "chat message suffix")?;
        let message = read_sized_nul(reader, message_minimum)?;
        let tag = reader.read_u8()?;
        let achievement_id = if is_achievement_type(chat_type) {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        Self::try_new(
            chat_type,
            language,
            sender,
            flags,
            route,
            message,
            tag,
            achievement_id,
        )
    }

    /// Returns checked complete body length, including counted string lengths and suffixes.
    ///
    /// # Errors
    /// Returns route/presence errors or checked-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        validate_route(self.chat_type, &self.route)?;
        let expected_achievement = is_achievement_type(self.chat_type);
        let actual_achievement = self.achievement_id.is_some();
        if expected_achievement != actual_achievement {
            return Err(ChatError::InvalidConditionalPresence {
                field: "achievement ID",
                expected: expected_achievement,
                actual: actual_achievement,
            });
        }
        let mut length = COMMON_PREFIX_LEN;
        match &self.route {
            SmsgMessageChatRoute::Monster {
                sender_name,
                target_name,
                ..
            } => {
                length = checked_add(
                    length,
                    sender_name.encoded_u32_nul_len(),
                    "monster sender name",
                )?;
                length = checked_add(length, GUID_LEN, "monster target GUID")?;
                if let Some(name) = target_name {
                    length =
                        checked_add(length, name.encoded_u32_nul_len(), "monster target name")?;
                }
            }
            SmsgMessageChatRoute::ForeignWhisper { sender_name, .. } => {
                length = checked_add(
                    length,
                    sender_name.encoded_u32_nul_len(),
                    "foreign sender name",
                )?;
                length = checked_add(length, GUID_LEN, "foreign target GUID")?;
            }
            SmsgMessageChatRoute::BattlegroundSystem { target_name, .. } => {
                length = checked_add(length, GUID_LEN, "battleground target GUID")?;
                if let Some(name) = target_name {
                    length = checked_add(
                        length,
                        name.encoded_u32_nul_len(),
                        "battleground target name",
                    )?;
                }
            }
            SmsgMessageChatRoute::Channel { channel_name, .. } => {
                length = checked_add(length, channel_name.encoded_nul_len()?, "channel name")?;
                length = checked_add(length, GUID_LEN, "channel target GUID")?;
            }
            SmsgMessageChatRoute::Achievement { .. } | SmsgMessageChatRoute::Other { .. } => {
                length = checked_add(length, GUID_LEN, "chat target GUID")?;
            }
        }
        length = checked_add(length, self.message.encoded_u32_nul_len(), "chat message")?;
        length = checked_add(length, TAG_LEN, "chat tag")?;
        if self.achievement_id.is_some() {
            length = checked_add(length, U32_LEN, "achievement ID")?;
        }
        Ok(length)
    }

    /// Encodes one complete body after validating all conditional fields and lengths.
    ///
    /// # Errors
    /// Returns typed route/presence, string, size, or allocation errors. No
    /// partial output buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u8(self.chat_type)?;
        writer.write_u32_le(self.language)?;
        writer.write_u64_le(self.sender.value())?;
        writer.write_u32_le(self.flags)?;
        match &self.route {
            SmsgMessageChatRoute::Monster {
                sender_name,
                target,
                target_name,
            } => {
                sender_name.write_u32_nul(&mut writer)?;
                writer.write_u64_le(target.value())?;
                if let Some(name) = target_name {
                    name.write_u32_nul(&mut writer)?;
                }
            }
            SmsgMessageChatRoute::ForeignWhisper {
                sender_name,
                target,
            } => {
                sender_name.write_u32_nul(&mut writer)?;
                writer.write_u64_le(target.value())?;
            }
            SmsgMessageChatRoute::BattlegroundSystem {
                target,
                target_name,
            } => {
                writer.write_u64_le(target.value())?;
                if let Some(name) = target_name {
                    name.write_u32_nul(&mut writer)?;
                }
            }
            SmsgMessageChatRoute::Channel {
                channel_name,
                target,
            } => {
                channel_name.write_terminated(&mut writer)?;
                writer.write_u64_le(target.value())?;
            }
            SmsgMessageChatRoute::Achievement { target }
            | SmsgMessageChatRoute::Other { target } => {
                writer.write_u64_le(target.value())?;
            }
        }
        self.message.write_u32_nul(&mut writer)?;
        writer.write_u8(self.tag)?;
        if let Some(achievement_id) = self.achievement_id {
            writer.write_u32_le(achievement_id)?;
        }
        Ok(writer.finish())
    }
}

pub(super) fn decode_route(
    chat_type: u8,
    reader: &mut Reader<'_>,
) -> Result<SmsgMessageChatRoute, ChatError> {
    if is_monster_type(chat_type) {
        let sender_suffix = checked_add(GUID_LEN, MESSAGE_MIN_LEN, "monster chat sender suffix")?;
        let sender_suffix = checked_add(sender_suffix, TAG_LEN, "monster chat sender suffix")?;
        let sender_name = read_sized_nul(reader, sender_suffix)?;
        let target = Guid::new(reader.read_u64_le()?);
        let target_name = if receiver_name_required(chat_type, target) {
            let suffix = checked_add(MESSAGE_MIN_LEN, TAG_LEN, "monster target-name suffix")?;
            Some(read_sized_nul(reader, suffix)?)
        } else {
            None
        };
        Ok(SmsgMessageChatRoute::Monster {
            sender_name,
            target,
            target_name,
        })
    } else if chat_type == 0x08 {
        let sender_suffix =
            checked_add(GUID_LEN, MESSAGE_MIN_LEN, "foreign-whisper sender suffix")?;
        let sender_suffix = checked_add(sender_suffix, TAG_LEN, "foreign-whisper sender suffix")?;
        let sender_name = read_sized_nul(reader, sender_suffix)?;
        let target = Guid::new(reader.read_u64_le()?);
        Ok(SmsgMessageChatRoute::ForeignWhisper {
            sender_name,
            target,
        })
    } else if is_battleground_system_type(chat_type) {
        let target = Guid::new(reader.read_u64_le()?);
        let target_name = if receiver_name_required(chat_type, target) {
            let suffix = checked_add(MESSAGE_MIN_LEN, TAG_LEN, "battleground target-name suffix")?;
            Some(read_sized_nul(reader, suffix)?)
        } else {
            None
        };
        Ok(SmsgMessageChatRoute::BattlegroundSystem {
            target,
            target_name,
        })
    } else if chat_type == 0x11 {
        let channel_name = WireCString::try_from_bytes(
            reader.c_string_with_wire_limit(CHANNEL_NAME_MAX_WIRE_LEN)?,
        )?;
        let target = Guid::new(reader.read_u64_le()?);
        Ok(SmsgMessageChatRoute::Channel {
            channel_name,
            target,
        })
    } else if is_achievement_type(chat_type) {
        Ok(SmsgMessageChatRoute::Achievement {
            target: Guid::new(reader.read_u64_le()?),
        })
    } else {
        Ok(SmsgMessageChatRoute::Other {
            target: Guid::new(reader.read_u64_le()?),
        })
    }
}

pub(super) fn read_sized_nul(
    reader: &mut Reader<'_>,
    minimum_remaining: usize,
) -> Result<WireSizedNul, ChatError> {
    Ok(WireSizedNul::read_u32_nul_with_minimum_remaining(
        reader,
        minimum_remaining,
    )?)
}

pub(super) fn validate_route(chat_type: u8, route: &SmsgMessageChatRoute) -> Result<(), ChatError> {
    let route_matches = match route {
        SmsgMessageChatRoute::Monster { .. } => is_monster_type(chat_type),
        SmsgMessageChatRoute::ForeignWhisper { .. } => chat_type == 0x08,
        SmsgMessageChatRoute::BattlegroundSystem { .. } => is_battleground_system_type(chat_type),
        SmsgMessageChatRoute::Channel { .. } => chat_type == 0x11,
        SmsgMessageChatRoute::Achievement { .. } => is_achievement_type(chat_type),
        SmsgMessageChatRoute::Other { .. } => {
            !is_monster_type(chat_type)
                && chat_type != 0x08
                && !is_battleground_system_type(chat_type)
                && chat_type != 0x11
                && !is_achievement_type(chat_type)
        }
    };
    if !route_matches {
        return Err(ChatError::InvalidMessageRoute { chat_type });
    }
    if let SmsgMessageChatRoute::Channel { channel_name, .. } = route {
        validate_native_c_string(channel_name, "chat channel name", CHANNEL_NAME_MAX_WIRE_LEN)?;
    }
    let expected_name = match route {
        SmsgMessageChatRoute::Monster { target, .. }
        | SmsgMessageChatRoute::BattlegroundSystem { target, .. } => {
            receiver_name_required(chat_type, *target)
        }
        _ => false,
    };
    let actual_name = match route {
        SmsgMessageChatRoute::Monster { target_name, .. }
        | SmsgMessageChatRoute::BattlegroundSystem { target_name, .. } => target_name.is_some(),
        _ => false,
    };
    if expected_name != actual_name {
        return Err(ChatError::InvalidConditionalPresence {
            field: "chat target name",
            expected: expected_name,
            actual: actual_name,
        });
    }
    Ok(())
}

pub(super) const fn is_monster_type(chat_type: u8) -> bool {
    matches!(
        chat_type,
        0x0C | 0x0D | 0x0E | 0x0F | 0x10 | 0x29 | 0x2A | 0x2F
    )
}

pub(super) const fn is_battleground_system_type(chat_type: u8) -> bool {
    matches!(chat_type, 0x24..=0x26)
}

pub(super) const fn is_achievement_type(chat_type: u8) -> bool {
    matches!(
        chat_type,
        SmsgMessageChat::ACHIEVEMENT_CHAT_TYPE | SmsgMessageChat::GUILD_ACHIEVEMENT_CHAT_TYPE
    )
}

const fn receiver_name_required(chat_type: u8, target: Guid) -> bool {
    // Mirrors native GUID-mask branches at 0x0050C210..0x0050C311.
    let value = target.value();
    if value == 0 {
        return false;
    }
    let low_guid = value & GUID_LOW_MASK;
    let high_guid = value >> 32;
    let has_high_nibble = high_guid & GUID_HIGH_NIBBLE_MASK != 0;
    let generic_guid_bits = (high_guid & GUID_NATIVE_GENERIC_MASK) | low_guid;
    let special_no_name_guid = high_guid & GUID_NATIVE_NAME_MASK == GUID_NATIVE_NO_NAME;

    if is_battleground_system_type(chat_type) {
        has_high_nibble || generic_guid_bits == 0
    } else {
        !special_no_name_guid && (has_high_nibble || generic_guid_bits == 0)
    }
}

pub(super) fn checked_add(
    length: usize,
    addition: usize,
    field: &'static str,
) -> Result<usize, ChatError> {
    length
        .checked_add(addition)
        .ok_or(ChatError::LengthOverflow { field })
}

/// Server-to-client GM chat body (`SMSG_GM_MESSAGECHAT`, opcode `0x03B3`).
///
/// Shares the native message-chat route table. The native GM handler passes
/// `isGM = true`; its default branch reads an additional counted sender name
/// before channel name or target GUID. Specialized monster, foreign-whisper,
/// battleground, and achievement branches do not read this extra name.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGmMessageChat {
    chat_type: u8,
    language: u32,
    sender: Guid,
    flags: u32,
    gm_sender_name: Option<WireSizedNul>,
    route: SmsgMessageChatRoute,
    message: WireSizedNul,
    tag: u8,
    achievement_id: Option<u32>,
}

impl SmsgGmMessageChat {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03B3;

    /// Creates body after validating route and GM-name/achievement branches.
    ///
    /// # Errors
    /// Returns an error when route, native channel-name capacity, or
    /// conditional-field presence conflicts with the selected wire layout.
    #[expect(
        clippy::too_many_arguments,
        reason = "GM chat carries common prefix, conditional GM name, route, text, tag, and achievement suffix"
    )]
    pub fn try_new(
        chat_type: u8,
        language: u32,
        sender: Guid,
        flags: u32,
        gm_sender_name: Option<WireSizedNul>,
        route: SmsgMessageChatRoute,
        message: WireSizedNul,
        tag: u8,
        achievement_id: Option<u32>,
    ) -> Result<Self, ChatError> {
        validate_route(chat_type, &route)?;
        let expected_gm_name = gm_sender_name_required(chat_type);
        if expected_gm_name != gm_sender_name.is_some() {
            return Err(ChatError::InvalidConditionalPresence {
                field: "GM sender name",
                expected: expected_gm_name,
                actual: gm_sender_name.is_some(),
            });
        }
        let expected_achievement = is_achievement_type(chat_type);
        if expected_achievement != achievement_id.is_some() {
            return Err(ChatError::InvalidConditionalPresence {
                field: "achievement ID",
                expected: expected_achievement,
                actual: achievement_id.is_some(),
            });
        }
        Ok(Self {
            chat_type,
            language,
            sender,
            flags,
            gm_sender_name,
            route,
            message,
            tag,
            achievement_id,
        })
    }

    /// Raw chat-type octet.
    #[must_use]
    pub const fn chat_type(&self) -> u8 {
        self.chat_type
    }

    /// Raw language word.
    #[must_use]
    pub const fn language(&self) -> u32 {
        self.language
    }

    /// Full sender GUID.
    pub const fn sender(&self) -> Guid {
        self.sender
    }

    /// Raw flags word.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }

    /// GM-only counted sender name in native default route, if selected.
    #[must_use]
    pub const fn gm_sender_name(&self) -> Option<&WireSizedNul> {
        self.gm_sender_name.as_ref()
    }

    /// Type-selected route fields.
    #[must_use]
    pub const fn route(&self) -> &SmsgMessageChatRoute {
        &self.route
    }

    /// Counted message bytes excluding final wire NUL.
    #[must_use]
    pub const fn message(&self) -> &WireSizedNul {
        &self.message
    }

    /// Raw chat-tag octet.
    #[must_use]
    pub const fn tag(&self) -> u8 {
        self.tag
    }

    /// Raw achievement identifier selected for achievement chat types.
    #[must_use]
    pub const fn achievement_id(&self) -> Option<u32> {
        self.achievement_id
    }

    /// Decodes one complete GM chat body.
    ///
    /// Counted strings use u32 lengths including final NUL. Native handler
    /// `CGChat::OnGMMessageChat` delegates to `ChatMessageReceived(msg, true)`;
    /// complete-body suffix rejection remains this codec API's policy.
    ///
    /// # Errors
    /// Returns truncation, invalid count/string, route, conditional-field,
    /// allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let chat_type = reader.read_u8()?;
        let language = reader.read_u32_le()?;
        let sender = Guid::new(reader.read_u64_le()?);
        let flags = reader.read_u32_le()?;
        let gm_sender_name = if gm_sender_name_required(chat_type) {
            let route_suffix = usize::from(chat_type == 0x11);
            let suffix = checked_add(route_suffix, GUID_LEN, "GM sender-name suffix")?;
            let suffix = checked_add(suffix, MESSAGE_MIN_LEN, "GM sender-name suffix")?;
            let suffix = checked_add(suffix, TAG_LEN, "GM sender-name suffix")?;
            Some(WireSizedNul::read_u32_nul_with_minimum_remaining(
                reader, suffix,
            )?)
        } else {
            None
        };
        let route = decode_route(chat_type, reader)?;
        let achievement_tail_len = if is_achievement_type(chat_type) {
            U32_LEN
        } else {
            0
        };
        let message_minimum = checked_add(TAG_LEN, achievement_tail_len, "GM message suffix")?;
        let message = read_sized_nul(reader, message_minimum)?;
        let tag = reader.read_u8()?;
        let achievement_id = if is_achievement_type(chat_type) {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        Self::try_new(
            chat_type,
            language,
            sender,
            flags,
            gm_sender_name,
            route,
            message,
            tag,
            achievement_id,
        )
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns route/presence or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        validate_route(self.chat_type, &self.route)?;
        let expected_gm_name = gm_sender_name_required(self.chat_type);
        if expected_gm_name != self.gm_sender_name.is_some() {
            return Err(ChatError::InvalidConditionalPresence {
                field: "GM sender name",
                expected: expected_gm_name,
                actual: self.gm_sender_name.is_some(),
            });
        }
        let expected_achievement = is_achievement_type(self.chat_type);
        if expected_achievement != self.achievement_id.is_some() {
            return Err(ChatError::InvalidConditionalPresence {
                field: "achievement ID",
                expected: expected_achievement,
                actual: self.achievement_id.is_some(),
            });
        }
        let mut length = COMMON_PREFIX_LEN;
        if let Some(name) = &self.gm_sender_name {
            length = checked_add(length, name.encoded_u32_nul_len(), "GM sender name")?;
        }
        length = match &self.route {
            SmsgMessageChatRoute::Monster {
                sender_name,
                target_name,
                ..
            } => {
                let length = checked_add(
                    length,
                    sender_name.encoded_u32_nul_len(),
                    "monster sender name",
                )?;
                let length = checked_add(length, GUID_LEN, "monster target GUID")?;
                if let Some(name) = target_name {
                    checked_add(length, name.encoded_u32_nul_len(), "monster target name")?
                } else {
                    length
                }
            }
            SmsgMessageChatRoute::ForeignWhisper { sender_name, .. } => {
                let length = checked_add(
                    length,
                    sender_name.encoded_u32_nul_len(),
                    "foreign sender name",
                )?;
                checked_add(length, GUID_LEN, "foreign target GUID")?
            }
            SmsgMessageChatRoute::BattlegroundSystem { target_name, .. } => {
                let length = checked_add(length, GUID_LEN, "battleground target GUID")?;
                if let Some(name) = target_name {
                    checked_add(
                        length,
                        name.encoded_u32_nul_len(),
                        "battleground target name",
                    )?
                } else {
                    length
                }
            }
            SmsgMessageChatRoute::Channel { channel_name, .. } => {
                let length = checked_add(length, channel_name.encoded_nul_len()?, "channel name")?;
                checked_add(length, GUID_LEN, "channel target GUID")?
            }
            SmsgMessageChatRoute::Achievement { .. } | SmsgMessageChatRoute::Other { .. } => {
                checked_add(length, GUID_LEN, "chat target GUID")?
            }
        };
        length = checked_add(
            length,
            self.message.encoded_u32_nul_len(),
            "GM chat message",
        )?;
        length = checked_add(length, TAG_LEN, "GM chat tag")?;
        if self.achievement_id.is_some() {
            length = checked_add(length, U32_LEN, "achievement ID")?;
        }
        Ok(length)
    }

    /// Encodes one complete GM chat body.
    ///
    /// # Errors
    /// Returns route/presence, checked-size, or allocation errors. No partial
    /// output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.chat_type)?;
        writer.write_u32_le(self.language)?;
        writer.write_u64_le(self.sender.value())?;
        writer.write_u32_le(self.flags)?;
        if let Some(name) = &self.gm_sender_name {
            name.write_u32_nul(&mut writer)?;
        }
        match &self.route {
            SmsgMessageChatRoute::Monster {
                sender_name,
                target,
                target_name,
            } => {
                sender_name.write_u32_nul(&mut writer)?;
                writer.write_u64_le(target.value())?;
                if let Some(name) = target_name {
                    name.write_u32_nul(&mut writer)?;
                }
            }
            SmsgMessageChatRoute::ForeignWhisper {
                sender_name,
                target,
            } => {
                sender_name.write_u32_nul(&mut writer)?;
                writer.write_u64_le(target.value())?;
            }
            SmsgMessageChatRoute::BattlegroundSystem {
                target,
                target_name,
            } => {
                writer.write_u64_le(target.value())?;
                if let Some(name) = target_name {
                    name.write_u32_nul(&mut writer)?;
                }
            }
            SmsgMessageChatRoute::Channel {
                channel_name,
                target,
            } => {
                channel_name.write_terminated(&mut writer)?;
                writer.write_u64_le(target.value())?;
            }
            SmsgMessageChatRoute::Achievement { target }
            | SmsgMessageChatRoute::Other { target } => writer.write_u64_le(target.value())?,
        }
        self.message.write_u32_nul(&mut writer)?;
        writer.write_u8(self.tag)?;
        if let Some(achievement_id) = self.achievement_id {
            writer.write_u32_le(achievement_id)?;
        }
        Ok(writer.finish())
    }
}

const fn gm_sender_name_required(chat_type: u8) -> bool {
    !is_monster_type(chat_type)
        && chat_type != 0x08
        && !is_battleground_system_type(chat_type)
        && !is_achievement_type(chat_type)
}
