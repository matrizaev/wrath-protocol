pub use self::active_voice::CmsgSetActiveVoiceChannel;
pub use self::add_voice_ignore::CmsgAddVoiceIgnore;
pub use self::announcements::CmsgChannelAnnouncements;
pub use self::available_voice::SmsgAvailableVoiceChannel;
pub use self::ban::CmsgChannelBan;
pub use self::clear_watch::CmsgClearChannelWatch;
pub use self::connect_fail::SmsgComsatConnectFail;
pub use self::decline_invite::CmsgDeclineChannelInvite;
pub use self::del_voice_ignore::CmsgDelVoiceIgnore;
pub use self::disconnect::SmsgComsatDisconnect;
pub use self::display_list::CmsgChannelDisplayList;
pub use self::error::ChannelError;
pub use self::invite::CmsgChannelInvite;
pub use self::kick::CmsgChannelKick;
pub use self::list_request::CmsgChannelList;
pub use self::list_response::{ChannelMember, SmsgChannelList};
pub use self::member_count::SmsgChannelMemberCount;
pub use self::moderator::CmsgChannelModerator;
pub use self::mute::CmsgChannelMute;
pub use self::notification::{ChannelNotification, SmsgChannelNotify};
pub use self::owner::CmsgChannelOwner;
pub use self::parental_controls::SmsgVoiceParentalControls;
pub use self::password::CmsgChannelPassword;
pub use self::reconnect_try::SmsgComsatReconnectTry;
pub use self::session_full::SmsgVoicesessionFull;
pub use self::session_leave::SmsgVoiceSessionLeave;
pub use self::session_roster::{SmsgVoiceSessionRosterUpdate, VoiceRosterMember};
pub use self::set_owner::CmsgChannelSetOwner;
pub use self::silence_all::CmsgChannelSilenceAll;
pub use self::silence_voice::CmsgChannelSilenceVoice;
pub use self::talker_muted::SmsgVoiceSetTalkerMuted;
pub use self::unban::CmsgChannelUnban;
pub use self::unmoderator::CmsgChannelUnmoderator;
pub use self::unmute::CmsgChannelUnmute;
pub use self::unsilence_all::CmsgChannelUnsilenceAll;
pub use self::unsilence_voice::CmsgChannelUnsilenceVoice;
pub use self::voice_chat_status::SmsgVoiceChatStatus;
pub use self::voice_control::VoiceControl;
pub use self::voice_off::CmsgChannelVoiceOff;
pub use self::voice_on::CmsgChannelVoiceOn;
pub use self::voice_session_enable::CmsgVoiceSessionEnable;
pub use self::watch::CmsgSetChannelWatch;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

mod active_voice;
mod add_voice_ignore;
mod announcements;
mod available_voice;
mod ban;
mod clear_watch;
mod connect_fail;
mod decline_invite;
mod del_voice_ignore;
mod disconnect;
mod display_list;
mod error;
mod invite;
mod kick;
mod list_request;
mod list_response;
mod member_count;
mod moderator;
mod mute;
mod notification;
mod owner;
mod parental_controls;
mod password;
mod reconnect_try;
mod session_full;
mod session_leave;
mod session_roster;
mod set_owner;
mod silence_all;
mod silence_voice;
mod talker_muted;
mod unban;
mod unmoderator;
mod unmute;
mod unsilence_all;
mod unsilence_voice;
mod voice_chat_status;
mod voice_control;
mod voice_off;
mod voice_on;
mod voice_session_enable;
mod watch;

pub(super) const CHANNEL_NAME_MAX_WIRE_LEN: usize = 128;
pub(super) const NOTIFY_EXTRA_MAX_WIRE_LEN: usize = 516;

pub(super) fn read_cstring(reader: &mut Reader<'_>) -> Result<WireCString, ChannelError> {
    Ok(WireCString::try_from_bytes(reader.c_string()?)?)
}

pub(super) fn read_native_cstring(
    reader: &mut Reader<'_>,
    maximum_wire_len: usize,
) -> Result<WireCString, ChannelError> {
    Ok(WireCString::try_from_bytes(
        reader.c_string_with_wire_limit(maximum_wire_len)?,
    )?)
}

pub(super) fn cstring_wire_len(
    value: &WireCString,
    field: &'static str,
    maximum_wire_len: Option<usize>,
) -> Result<usize, ChannelError> {
    let actual = value.encoded_nul_len()?;
    if let Some(maximum) = maximum_wire_len
        && actual > maximum
    {
        return Err(ChannelError::NativeCStringTooLong {
            field,
            actual,
            maximum,
        });
    }
    Ok(actual)
}

pub(super) fn write_cstring(value: &WireCString, writer: &mut Writer) -> Result<(), ChannelError> {
    value.write_terminated(writer)?;
    Ok(())
}

pub(super) fn checked_add_len(
    current: usize,
    additional: usize,
    field: &'static str,
) -> Result<usize, ChannelError> {
    current
        .checked_add(additional)
        .ok_or(ChannelError::LengthOverflow { field })
}
