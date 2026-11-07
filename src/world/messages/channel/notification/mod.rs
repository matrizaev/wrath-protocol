use super::{
    CHANNEL_NAME_MAX_WIRE_LEN, ChannelError, NOTIFY_EXTRA_MAX_WIRE_LEN, checked_add_len,
    cstring_wire_len, read_native_cstring, write_cstring,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const FIXED_BODY_PREFIX_LEN: usize = 1;

/// One native channel-notification reason and its reason-selected tail.
///
/// Numeric selectors `0x00..=0x24` follow the build-12340 handler. Unknown
/// selectors retain all bytes after common selector/name fields.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ChannelNotification {
    /// Another member joined; carries member GUID.
    Joined {
        /// Joining member GUID.
        player: Guid,
    },
    /// Another member left; carries member GUID.
    Left {
        /// Leaving member GUID.
        player: Guid,
    },
    /// Local player joined; carries raw flags, zone-channel ID, channel flags,
    /// then optional native extra text.
    YouJoined {
        /// Raw member flags.
        flags: u8,
        /// Native zone-channel identifier.
        zone_channel_id: u32,
        /// Raw channel flags.
        channel_flags: u32,
        /// Optional NUL-terminated extra text following fixed fields.
        extra_text: Option<WireCString>,
    },
    /// Local player left; carries zone-channel ID and suspension byte.
    YouLeft {
        /// Native zone-channel identifier.
        zone_channel_id: u32,
        /// Raw suspended byte.
        suspended: u8,
    },
    /// Channel password was incorrect; no reason-specific tail.
    WrongPassword,
    /// Local player is not a member; no reason-specific tail.
    NotMember,
    /// Local player is not a moderator; no reason-specific tail.
    NotModerator,
    /// Password changed; carries acting player GUID.
    PasswordChanged {
        /// Acting player GUID.
        player: Guid,
    },
    /// Owner changed; carries new-owner GUID.
    OwnerChanged {
        /// New-owner GUID.
        player: Guid,
    },
    /// Requested player was not found; carries a `CString` name.
    PlayerNotFound {
        /// Name bytes, excluding wire NUL.
        player_name: WireCString,
    },
    /// Local player is not channel owner; no reason-specific tail.
    NotOwner,
    /// Channel-owner query result; carries owner-name `CString`.
    ChannelOwner {
        /// Owner-name bytes, excluding wire NUL.
        owner_name: WireCString,
    },
    /// Member flags changed; carries GUID and old/new raw flag octets.
    ModeChange {
        /// Affected player GUID.
        player: Guid,
        /// Previous raw player flags.
        old_flags: u8,
        /// New raw player flags.
        new_flags: u8,
    },
    /// Announcements enabled; carries acting player GUID.
    AnnouncementsOn {
        /// Acting player GUID.
        player: Guid,
    },
    /// Announcements disabled; carries acting player GUID.
    AnnouncementsOff {
        /// Acting player GUID.
        player: Guid,
    },
    /// Moderation enabled; carries acting player GUID.
    ModerationOn {
        /// Acting player GUID.
        player: Guid,
    },
    /// Moderation disabled; carries acting player GUID.
    ModerationOff {
        /// Acting player GUID.
        player: Guid,
    },
    /// Local player may not speak; no reason-specific tail.
    Muted,
    /// Member was kicked; carries affected then acting player GUID.
    PlayerKicked {
        /// Kicked player GUID.
        affected: Guid,
        /// Acting player GUID.
        actor: Guid,
    },
    /// Local player is banned; no reason-specific tail.
    Banned,
    /// Member was banned; carries affected then acting player GUID.
    PlayerBanned {
        /// Banned player GUID.
        affected: Guid,
        /// Acting player GUID.
        actor: Guid,
    },
    /// Member was unbanned; carries affected then acting player GUID.
    PlayerUnbanned {
        /// Unbanned player GUID.
        affected: Guid,
        /// Acting player GUID.
        actor: Guid,
    },
    /// Requested player is not banned; carries a `CString` name.
    PlayerNotBanned {
        /// Name bytes, excluding wire NUL.
        player_name: WireCString,
    },
    /// Player is already a member; carries player GUID.
    PlayerAlreadyMember {
        /// Existing member GUID.
        player: Guid,
    },
    /// Channel invitation; carries inviter GUID.
    Invite {
        /// Inviting player GUID.
        inviter: Guid,
    },
    /// Invite target is in the wrong faction; no reason-specific tail.
    InviteWrongFaction,
    /// Local player is in the wrong faction; no reason-specific tail.
    WrongFaction,
    /// Channel name is invalid; no reason-specific tail.
    InvalidName,
    /// Channel is not moderated; no reason-specific tail.
    NotModerated,
    /// Invitation was sent; carries player-name `CString`.
    PlayerInvited {
        /// Name bytes, excluding wire NUL.
        player_name: WireCString,
    },
    /// Invitee is banned; carries player-name `CString`.
    PlayerInviteBanned {
        /// Name bytes, excluding wire NUL.
        player_name: WireCString,
    },
    /// Channel throttled the message; no reason-specific tail.
    Throttled,
    /// Local player is outside the channel area; no reason-specific tail.
    NotInArea,
    /// Local player is not queued for LFG; no reason-specific tail.
    NotInLfg,
    /// Channel voice enabled; carries acting player GUID.
    VoiceOn {
        /// Acting player GUID.
        player: Guid,
    },
    /// Channel voice disabled; carries acting player GUID.
    VoiceOff {
        /// Acting player GUID.
        player: Guid,
    },
    /// Native selector `0x24`; handler reads one GUID and updates voice flag.
    /// Its semantic label is not present in pinned wowm or `AzerothCore` catalogs.
    NativeCase36 {
        /// Player GUID read by native handler.
        player: Guid,
    },
    /// Unrecognized selector; preserves selector and opaque remaining body bytes.
    Unknown {
        /// Unrecognized raw selector, necessarily greater than `0x24`.
        selector: u8,
        /// Opaque bytes following common selector and channel-name fields.
        payload: Vec<u8>,
    },
}

impl ChannelNotification {
    /// Returns native reason selector.
    #[must_use]
    pub const fn selector(&self) -> u8 {
        match self {
            Self::Joined { .. } => 0,
            Self::Left { .. } => 1,
            Self::YouJoined { .. } => 2,
            Self::YouLeft { .. } => 3,
            Self::WrongPassword => 4,
            Self::NotMember => 5,
            Self::NotModerator => 6,
            Self::PasswordChanged { .. } => 7,
            Self::OwnerChanged { .. } => 8,
            Self::PlayerNotFound { .. } => 9,
            Self::NotOwner => 10,
            Self::ChannelOwner { .. } => 11,
            Self::ModeChange { .. } => 12,
            Self::AnnouncementsOn { .. } => 13,
            Self::AnnouncementsOff { .. } => 14,
            Self::ModerationOn { .. } => 15,
            Self::ModerationOff { .. } => 16,
            Self::Muted => 17,
            Self::PlayerKicked { .. } => 18,
            Self::Banned => 19,
            Self::PlayerBanned { .. } => 20,
            Self::PlayerUnbanned { .. } => 21,
            Self::PlayerNotBanned { .. } => 22,
            Self::PlayerAlreadyMember { .. } => 23,
            Self::Invite { .. } => 24,
            Self::InviteWrongFaction => 25,
            Self::WrongFaction => 26,
            Self::InvalidName => 27,
            Self::NotModerated => 28,
            Self::PlayerInvited { .. } => 29,
            Self::PlayerInviteBanned { .. } => 30,
            Self::Throttled => 31,
            Self::NotInArea => 32,
            Self::NotInLfg => 33,
            Self::VoiceOn { .. } => 34,
            Self::VoiceOff { .. } => 35,
            Self::NativeCase36 { .. } => 36,
            Self::Unknown { selector, .. } => *selector,
        }
    }

    fn tail_len(&self) -> Result<usize, ChannelError> {
        match self {
            Self::Joined { .. }
            | Self::Left { .. }
            | Self::PasswordChanged { .. }
            | Self::OwnerChanged { .. }
            | Self::AnnouncementsOn { .. }
            | Self::AnnouncementsOff { .. }
            | Self::ModerationOn { .. }
            | Self::ModerationOff { .. }
            | Self::PlayerAlreadyMember { .. }
            | Self::Invite { .. }
            | Self::VoiceOn { .. }
            | Self::VoiceOff { .. }
            | Self::NativeCase36 { .. } => Ok(8),
            Self::YouJoined { extra_text, .. } => {
                let fixed = 9_usize;
                if let Some(value) = extra_text {
                    checked_add_len(
                        fixed,
                        cstring_wire_len(
                            value,
                            "channel-notify extra text",
                            Some(NOTIFY_EXTRA_MAX_WIRE_LEN),
                        )?,
                        "channel-notify YouJoined tail",
                    )
                } else {
                    Ok(fixed)
                }
            }
            Self::YouLeft { .. } => Ok(5),
            Self::PlayerNotFound { player_name }
            | Self::PlayerNotBanned { player_name }
            | Self::PlayerInvited { player_name }
            | Self::PlayerInviteBanned { player_name } => cstring_wire_len(
                player_name,
                "channel-notify player name",
                Some(NOTIFY_EXTRA_MAX_WIRE_LEN),
            ),
            Self::ChannelOwner { owner_name } => cstring_wire_len(
                owner_name,
                "channel-notify owner name",
                Some(NOTIFY_EXTRA_MAX_WIRE_LEN),
            ),
            Self::ModeChange { .. } => Ok(10),
            Self::PlayerKicked { .. } | Self::PlayerBanned { .. } | Self::PlayerUnbanned { .. } => {
                Ok(16)
            }
            Self::Unknown {
                selector, payload, ..
            } => {
                if *selector <= 36 {
                    return Err(ChannelError::InvalidNotificationVariant {
                        selector: *selector,
                    });
                }
                Ok(payload.len())
            }
            Self::WrongPassword
            | Self::NotMember
            | Self::NotModerator
            | Self::NotOwner
            | Self::Muted
            | Self::Banned
            | Self::InviteWrongFaction
            | Self::WrongFaction
            | Self::InvalidName
            | Self::NotModerated
            | Self::Throttled
            | Self::NotInArea
            | Self::NotInLfg => Ok(0),
        }
    }

    fn write_tail(&self, writer: &mut Writer) -> Result<(), ChannelError> {
        match self {
            Self::Joined { player }
            | Self::Left { player }
            | Self::PasswordChanged { player }
            | Self::OwnerChanged { player }
            | Self::AnnouncementsOn { player }
            | Self::AnnouncementsOff { player }
            | Self::ModerationOn { player }
            | Self::ModerationOff { player }
            | Self::PlayerAlreadyMember { player }
            | Self::VoiceOn { player }
            | Self::VoiceOff { player }
            | Self::NativeCase36 { player } => writer.write_u64_le(player.value())?,
            Self::YouJoined {
                flags,
                zone_channel_id,
                channel_flags,
                extra_text,
            } => {
                writer.write_u8(*flags)?;
                writer.write_u32_le(*zone_channel_id)?;
                writer.write_u32_le(*channel_flags)?;
                if let Some(value) = extra_text {
                    write_cstring(value, writer)?;
                }
            }
            Self::YouLeft {
                zone_channel_id,
                suspended,
            } => {
                writer.write_u32_le(*zone_channel_id)?;
                writer.write_u8(*suspended)?;
            }
            Self::PlayerNotFound { player_name }
            | Self::PlayerNotBanned { player_name }
            | Self::PlayerInvited { player_name }
            | Self::PlayerInviteBanned { player_name } => write_cstring(player_name, writer)?,
            Self::ChannelOwner { owner_name } => write_cstring(owner_name, writer)?,
            Self::ModeChange {
                player,
                old_flags,
                new_flags,
            } => {
                writer.write_u64_le(player.value())?;
                writer.write_u8(*old_flags)?;
                writer.write_u8(*new_flags)?;
            }
            Self::PlayerKicked { affected, actor }
            | Self::PlayerBanned { affected, actor }
            | Self::PlayerUnbanned { affected, actor } => {
                writer.write_u64_le(affected.value())?;
                writer.write_u64_le(actor.value())?;
            }
            Self::Invite { inviter } => writer.write_u64_le(inviter.value())?,
            Self::Unknown {
                selector, payload, ..
            } => {
                if *selector <= 36 {
                    return Err(ChannelError::InvalidNotificationVariant {
                        selector: *selector,
                    });
                }
                writer.write_bytes(payload)?;
            }
            Self::WrongPassword
            | Self::NotMember
            | Self::NotModerator
            | Self::NotOwner
            | Self::Muted
            | Self::Banned
            | Self::InviteWrongFaction
            | Self::WrongFaction
            | Self::InvalidName
            | Self::NotModerated
            | Self::Throttled
            | Self::NotInArea
            | Self::NotInLfg => {}
        }
        Ok(())
    }
}

/// Channel notification (`SMSG_CHANNEL_NOTIFY`, opcode `0x0099`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChannelNotify {
    channel_name: WireCString,
    notification: ChannelNotification,
}

impl SmsgChannelNotify {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0099;

    /// Constructs notification and validates selector/variant and native string capacities.
    ///
    /// # Errors
    /// Returns variant mismatch, native CString-capacity, or checked-size errors.
    pub fn try_new(
        channel_name: WireCString,
        notification: ChannelNotification,
    ) -> Result<Self, ChannelError> {
        cstring_wire_len(
            &channel_name,
            "channel-notify channel name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        notification.tail_len()?;
        Ok(Self {
            channel_name,
            notification,
        })
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Reason-specific notification data.
    #[must_use]
    pub const fn notification(&self) -> &ChannelNotification {
        &self.notification
    }

    /// Decodes common selector/name followed by its native reason-selected tail.
    ///
    /// Selector 2 carries three scalars and may carry one extra `CString`. Unknown
    /// selectors retain opaque tail bytes; known layouts reject trailing bytes.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, native-string, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChannelError> {
        let selector = reader.read_u8()?;
        let channel_name = read_native_cstring(reader, CHANNEL_NAME_MAX_WIRE_LEN)?;
        let notification = read_notification(reader, selector)?;
        Ok(Self {
            channel_name,
            notification,
        })
    }

    pub(crate) const fn selector_uses_remaining_boundary(selector: u8) -> bool {
        selector == 2 || selector > 36
    }

    pub(crate) const fn uses_remaining_boundary(&self) -> bool {
        matches!(
            self.notification,
            ChannelNotification::YouJoined { .. } | ChannelNotification::Unknown { .. }
        )
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns selector mismatch, native CString-capacity, or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        let name_len = cstring_wire_len(
            &self.channel_name,
            "channel-notify channel name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        let base_len = checked_add_len(FIXED_BODY_PREFIX_LEN, name_len, "channel-notify body")?;
        checked_add_len(
            base_len,
            self.notification.tail_len()?,
            "channel-notify body",
        )
    }

    /// Encodes selector, channel name, and reason-selected tail.
    ///
    /// # Errors
    /// Returns selector mismatch, native CString-capacity, allocation, or checked-size
    /// errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.notification.selector())?;
        write_cstring(&self.channel_name, &mut writer)?;
        self.notification.write_tail(&mut writer)?;
        Ok(writer.finish())
    }
}

fn read_notification(
    reader: &mut Reader<'_>,
    selector: u8,
) -> Result<ChannelNotification, ChannelError> {
    match selector {
        0..=18 => read_notification_first_group(reader, selector),
        19..=36 => read_notification_second_group(reader, selector),
        _ => Ok(ChannelNotification::Unknown {
            selector,
            payload: reader.take_owned(reader.remaining()?)?,
        }),
    }
}

fn read_notification_first_group(
    reader: &mut Reader<'_>,
    selector: u8,
) -> Result<ChannelNotification, ChannelError> {
    let notification = match selector {
        0 => ChannelNotification::Joined {
            player: Guid::new(reader.read_u64_le()?),
        },
        1 => ChannelNotification::Left {
            player: Guid::new(reader.read_u64_le()?),
        },
        2 => {
            let flags = reader.read_u8()?;
            let zone_channel_id = reader.read_u32_le()?;
            let channel_flags = reader.read_u32_le()?;
            let extra_text = if reader.remaining()? == 0 {
                None
            } else {
                Some(read_native_cstring(reader, NOTIFY_EXTRA_MAX_WIRE_LEN)?)
            };
            ChannelNotification::YouJoined {
                flags,
                zone_channel_id,
                channel_flags,
                extra_text,
            }
        }
        3 => ChannelNotification::YouLeft {
            zone_channel_id: reader.read_u32_le()?,
            suspended: reader.read_u8()?,
        },
        4 => ChannelNotification::WrongPassword,
        5 => ChannelNotification::NotMember,
        6 => ChannelNotification::NotModerator,
        7 => ChannelNotification::PasswordChanged {
            player: Guid::new(reader.read_u64_le()?),
        },
        8 => ChannelNotification::OwnerChanged {
            player: Guid::new(reader.read_u64_le()?),
        },
        9 => ChannelNotification::PlayerNotFound {
            player_name: read_native_cstring(reader, NOTIFY_EXTRA_MAX_WIRE_LEN)?,
        },
        10 => ChannelNotification::NotOwner,
        11 => ChannelNotification::ChannelOwner {
            owner_name: read_native_cstring(reader, NOTIFY_EXTRA_MAX_WIRE_LEN)?,
        },
        12 => ChannelNotification::ModeChange {
            player: Guid::new(reader.read_u64_le()?),
            old_flags: reader.read_u8()?,
            new_flags: reader.read_u8()?,
        },
        13 => ChannelNotification::AnnouncementsOn {
            player: Guid::new(reader.read_u64_le()?),
        },
        14 => ChannelNotification::AnnouncementsOff {
            player: Guid::new(reader.read_u64_le()?),
        },
        15 => ChannelNotification::ModerationOn {
            player: Guid::new(reader.read_u64_le()?),
        },
        16 => ChannelNotification::ModerationOff {
            player: Guid::new(reader.read_u64_le()?),
        },
        17 => ChannelNotification::Muted,
        18 => ChannelNotification::PlayerKicked {
            affected: Guid::new(reader.read_u64_le()?),
            actor: Guid::new(reader.read_u64_le()?),
        },
        _ => return Err(ChannelError::InvalidNotificationVariant { selector }),
    };
    Ok(notification)
}

fn read_notification_second_group(
    reader: &mut Reader<'_>,
    selector: u8,
) -> Result<ChannelNotification, ChannelError> {
    let notification = match selector {
        19 => ChannelNotification::Banned,
        20 => ChannelNotification::PlayerBanned {
            affected: Guid::new(reader.read_u64_le()?),
            actor: Guid::new(reader.read_u64_le()?),
        },
        21 => ChannelNotification::PlayerUnbanned {
            affected: Guid::new(reader.read_u64_le()?),
            actor: Guid::new(reader.read_u64_le()?),
        },
        22 => ChannelNotification::PlayerNotBanned {
            player_name: read_native_cstring(reader, NOTIFY_EXTRA_MAX_WIRE_LEN)?,
        },
        23 => ChannelNotification::PlayerAlreadyMember {
            player: Guid::new(reader.read_u64_le()?),
        },
        24 => ChannelNotification::Invite {
            inviter: Guid::new(reader.read_u64_le()?),
        },
        25 => ChannelNotification::InviteWrongFaction,
        26 => ChannelNotification::WrongFaction,
        27 => ChannelNotification::InvalidName,
        28 => ChannelNotification::NotModerated,
        29 => ChannelNotification::PlayerInvited {
            player_name: read_native_cstring(reader, NOTIFY_EXTRA_MAX_WIRE_LEN)?,
        },
        30 => ChannelNotification::PlayerInviteBanned {
            player_name: read_native_cstring(reader, NOTIFY_EXTRA_MAX_WIRE_LEN)?,
        },
        31 => ChannelNotification::Throttled,
        32 => ChannelNotification::NotInArea,
        33 => ChannelNotification::NotInLfg,
        34 => ChannelNotification::VoiceOn {
            player: Guid::new(reader.read_u64_le()?),
        },
        35 => ChannelNotification::VoiceOff {
            player: Guid::new(reader.read_u64_le()?),
        },
        36 => ChannelNotification::NativeCase36 {
            player: Guid::new(reader.read_u64_le()?),
        },
        _ => return Err(ChannelError::InvalidNotificationVariant { selector }),
    };
    Ok(notification)
}
