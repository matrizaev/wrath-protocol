use super::GuildError;
use crate::types::{F32Bits, Guid, PackedCalendarTime, WireCString};

/// Maximum number of guild rank permission records held by native client.
pub const GUILD_MAX_RANKS: usize = 10;
/// Number of bank-tab permission pairs in each Wrath guild rank record.
pub const GUILD_BANK_TAB_COUNT: usize = 6;
/// Maximum guild event descriptions held by native `SMSG_GUILD_EVENT` handler.
pub const GUILD_EVENT_STRING_COUNT_MAX: usize = 3;

/// Raw permission and per-day slot limit for one guild bank tab.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildBankRights {
    /// Raw permission bitmask, including unknown bits.
    pub rights: u32,
    /// Raw per-day slot limit word.
    pub slots_per_day: u32,
}

/// One rank's lossless permission and bank-limit record from guild roster.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildRankPermissions {
    /// Raw guild permission bitmask, including unknown bits.
    pub rights: u32,
    /// Raw daily guild-bank money limit.
    pub money_per_day: u32,
    /// Six ordered bank-tab permission records.
    pub bank_tabs: [GuildBankRights; GUILD_BANK_TAB_COUNT],
}

/// Complete guild-rank edit payload used by `CMSG_GUILD_RANK`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildRank {
    rank_id: u32,
    rights: u32,
    name: WireCString,
    money_per_day: u32,
    bank_tabs: [GuildBankRights; GUILD_BANK_TAB_COUNT],
}

impl GuildRank {
    /// Constructs a rank edit while retaining raw permission bits and values.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when name exceeds native 63-byte capacity.
    pub fn try_new(
        rank_id: u32,
        rights: u32,
        name: WireCString,
        money_per_day: u32,
        bank_tabs: [GuildBankRights; GUILD_BANK_TAB_COUNT],
    ) -> Result<Self, GuildError> {
        ensure_string_limit("rank name", &name, 63)?;
        Ok(Self {
            rank_id,
            rights,
            name,
            money_per_day,
            bank_tabs,
        })
    }

    /// Raw rank index.
    #[must_use]
    pub const fn rank_id(&self) -> u32 {
        self.rank_id
    }

    /// Raw permission bitmask, including unknown bits.
    #[must_use]
    pub const fn rights(&self) -> u32 {
        self.rights
    }

    /// Rank name as uninterpreted wire bytes.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Raw daily guild-bank money limit.
    #[must_use]
    pub const fn money_per_day(&self) -> u32 {
        self.money_per_day
    }

    /// Six ordered bank-tab permission records.
    #[must_use]
    pub const fn bank_tabs(&self) -> &[GuildBankRights; GUILD_BANK_TAB_COUNT] {
        &self.bank_tabs
    }
}

/// Roster member's raw status and selector-dependent offline activity time.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildMemberActivity {
    raw_status: u8,
    time_offline: Option<F32Bits>,
}

impl GuildMemberActivity {
    /// Constructs status data; native status zero requires offline-time bits,
    /// while every nonzero raw status omits them.
    ///
    /// # Errors
    /// Returns [`GuildError::ConditionalField`] when offline-time presence does
    /// not match the native zero/nonzero status branch.
    pub fn try_new(raw_status: u8, time_offline: Option<F32Bits>) -> Result<Self, GuildError> {
        if (raw_status == 0) != time_offline.is_some() {
            return Err(GuildError::ConditionalField {
                field: "member offline time",
                selector: raw_status,
            });
        }
        Ok(Self {
            raw_status,
            time_offline,
        })
    }

    /// Exact status octet. Zero means offline; every nonzero value follows the
    /// native online branch and is retained unchanged.
    #[must_use]
    pub const fn raw_status(self) -> u8 {
        self.raw_status
    }

    /// Raw offline-time float bits, present only when status is zero.
    #[must_use]
    pub const fn time_offline(self) -> Option<F32Bits> {
        self.time_offline
    }
}

/// One full-GUID member record in `SMSG_GUILD_ROSTER`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildRosterMember {
    guid: Guid,
    activity: GuildMemberActivity,
    name: WireCString,
    rank: u32,
    level: u8,
    class: u8,
    gender: u8,
    area: u32,
    public_note: WireCString,
    officer_note: WireCString,
}

impl GuildRosterMember {
    /// Constructs a member record after native buffer-width validation.
    ///
    /// Name allows at most 47 content bytes; public and officer notes allow at
    /// most 127 each. Native status zero requires offline-time bits.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for an overlong string and
    /// [`GuildError::ConditionalField`] for inconsistent activity data.
    #[expect(
        clippy::too_many_arguments,
        reason = "constructor preserves distinct native roster fields and validates their coupled activity/string invariants"
    )]
    pub fn try_new(
        guid: Guid,
        activity: GuildMemberActivity,
        name: WireCString,
        rank: u32,
        level: u8,
        class: u8,
        gender: u8,
        area: u32,
        public_note: WireCString,
        officer_note: WireCString,
    ) -> Result<Self, GuildError> {
        ensure_string_limit("member name", &name, 47)?;
        ensure_string_limit("member public note", &public_note, 127)?;
        ensure_string_limit("member officer note", &officer_note, 127)?;
        Ok(Self {
            guid,
            activity,
            name,
            rank,
            level,
            class,
            gender,
            area,
            public_note,
            officer_note,
        })
    }

    /// Full 64-bit member GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Raw status and conditional offline-time data.
    pub const fn activity(&self) -> GuildMemberActivity {
        self.activity
    }

    /// Member name as raw bytes.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Raw rank index.
    #[must_use]
    pub const fn rank(&self) -> u32 {
        self.rank
    }

    /// Raw level octet.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Raw class octet.
    #[must_use]
    pub const fn class(&self) -> u8 {
        self.class
    }

    /// Raw gender octet.
    #[must_use]
    pub const fn gender(&self) -> u8 {
        self.gender
    }

    /// Raw area identifier.
    #[must_use]
    pub const fn area(&self) -> u32 {
        self.area
    }

    /// Public note as raw bytes.
    #[must_use]
    pub const fn public_note(&self) -> &WireCString {
        &self.public_note
    }

    /// Officer note as raw bytes.
    #[must_use]
    pub const fn officer_note(&self) -> &WireCString {
        &self.officer_note
    }
}

/// Validated guild roster payload with ordered ranks and members.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildRoster {
    motd: WireCString,
    info: WireCString,
    ranks: Vec<GuildRankPermissions>,
    members: Vec<GuildRosterMember>,
}

impl GuildRoster {
    /// Constructs roster content after native string and rank-array bounds.
    ///
    /// Native client buffers allow at most 515 MOTD bytes and 2,003 guild-info
    /// bytes. Rank permissions are stored in a fixed ten-entry native array.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when a bounded string or rank count is
    /// exceeded.
    pub fn try_new(
        motd: WireCString,
        info: WireCString,
        ranks: Vec<GuildRankPermissions>,
        members: Vec<GuildRosterMember>,
    ) -> Result<Self, GuildError> {
        ensure_string_limit("roster MOTD", &motd, 515)?;
        ensure_string_limit("roster guild info", &info, 2_003)?;
        if ranks.len() > GUILD_MAX_RANKS {
            return Err(GuildError::OutOfRange {
                field: "roster rank count",
                actual: ranks.len(),
                maximum: GUILD_MAX_RANKS,
            });
        }
        Ok(Self {
            motd,
            info,
            ranks,
            members,
        })
    }

    /// Raw MOTD bytes.
    #[must_use]
    pub const fn motd(&self) -> &WireCString {
        &self.motd
    }

    /// Raw guild-info bytes.
    #[must_use]
    pub const fn info(&self) -> &WireCString {
        &self.info
    }

    /// Ordered rank permission records.
    #[must_use]
    pub fn ranks(&self) -> &[GuildRankPermissions] {
        &self.ranks
    }

    /// Ordered roster members as transmitted.
    #[must_use]
    pub fn members(&self) -> &[GuildRosterMember] {
        &self.members
    }
}

/// Guild event notification with validated selector-dependent GUID tail.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildEvent {
    event: u8,
    descriptions: Vec<WireCString>,
    guid: Option<Guid>,
}

impl GuildEvent {
    /// Constructs an event, retaining unknown selector values and descriptions.
    /// A GUID follows selectors 3, 4, 12, and 13 only. At most three strings,
    /// each at most 1,023 content bytes, fit native handler storage.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for native count/string bounds or
    /// [`GuildError::ConditionalField`] for an inconsistent GUID tail.
    pub fn try_new(
        event: u8,
        descriptions: Vec<WireCString>,
        guid: Option<Guid>,
    ) -> Result<Self, GuildError> {
        if descriptions.len() > GUILD_EVENT_STRING_COUNT_MAX {
            return Err(GuildError::OutOfRange {
                field: "event description count",
                actual: descriptions.len(),
                maximum: GUILD_EVENT_STRING_COUNT_MAX,
            });
        }
        for description in &descriptions {
            ensure_string_limit("event description", description, 1_023)?;
        }
        let guid_is_present = matches!(event, 3 | 4 | 12 | 13);
        if guid_is_present != guid.is_some() {
            return Err(GuildError::ConditionalField {
                field: "guild event GUID",
                selector: event,
            });
        }
        Ok(Self {
            event,
            descriptions,
            guid,
        })
    }

    /// Raw event selector, including unnamed values.
    #[must_use]
    pub const fn event(&self) -> u8 {
        self.event
    }

    /// Ordered event description strings.
    #[must_use]
    pub fn descriptions(&self) -> &[WireCString] {
        &self.descriptions
    }

    /// Full GUID present for native event selectors 3, 4, 12, and 13.
    #[must_use]
    pub const fn guid(&self) -> Option<Guid> {
        self.guid
    }
}

/// Lossless guild command-result words and name field.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildCommandResult {
    command: u32,
    name: WireCString,
    result: u32,
}

impl GuildCommandResult {
    /// Constructs a result without narrowing either numeric selector.
    ///
    /// Name permits at most 95 content bytes in the native 96-byte buffer.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] if name exceeds native capacity.
    pub fn try_new(command: u32, name: WireCString, result: u32) -> Result<Self, GuildError> {
        ensure_string_limit("command-result name", &name, 95)?;
        Ok(Self {
            command,
            name,
            result,
        })
    }

    /// Raw command selector.
    #[must_use]
    pub const fn command(&self) -> u32 {
        self.command
    }

    /// Command-result name as raw bytes.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Raw result selector.
    #[must_use]
    pub const fn result(&self) -> u32 {
        self.result
    }
}

/// One guild event-log record with native selector-dependent fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildLogEvent {
    event: u8,
    player: Guid,
    other_player: Option<Guid>,
    new_rank: Option<u8>,
    timestamp: u32,
}

impl GuildLogEvent {
    /// Constructs one event-log entry. Types 2 and 6 omit the second GUID;
    /// types 3 and 4 include a rank octet. Unknown types use the default
    /// second-GUID layout and retain raw selector values.
    ///
    /// # Errors
    /// Returns [`GuildError::ConditionalField`] for mismatched conditional data.
    pub fn try_new(
        event: u8,
        player: Guid,
        other_player: Option<Guid>,
        new_rank: Option<u8>,
        timestamp: u32,
    ) -> Result<Self, GuildError> {
        let needs_other_player = !matches!(event, 2 | 6);
        let needs_rank = matches!(event, 3 | 4);
        if needs_other_player != other_player.is_some() {
            return Err(GuildError::ConditionalField {
                field: "event-log second player GUID",
                selector: event,
            });
        }
        if needs_rank != new_rank.is_some() {
            return Err(GuildError::ConditionalField {
                field: "event-log new rank",
                selector: event,
            });
        }
        Ok(Self {
            event,
            player,
            other_player,
            new_rank,
            timestamp,
        })
    }

    /// Raw event-log transaction selector.
    #[must_use]
    pub const fn event(&self) -> u8 {
        self.event
    }

    /// Full GUID of primary player.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Optional second full GUID, absent only for join (2) and leave (6).
    #[must_use]
    pub const fn other_player(&self) -> Option<Guid> {
        self.other_player
    }

    /// Optional changed rank, present only for promotion (3) and demotion (4).
    #[must_use]
    pub const fn new_rank(&self) -> Option<u8> {
        self.new_rank
    }

    /// Raw transaction age/time word.
    #[must_use]
    pub const fn timestamp(&self) -> u32 {
        self.timestamp
    }
}

/// Roster-free guild info notice's raw packed creation calendar and counters.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildInfoRecord {
    /// Raw packed calendar word.
    pub created: PackedCalendarTime,
    /// Raw member count.
    pub members: u32,
    /// Raw account count.
    pub accounts: u32,
}

pub(super) fn ensure_string_limit(
    field: &'static str,
    value: &WireCString,
    maximum: usize,
) -> Result<(), GuildError> {
    let actual = value.as_bytes().len();
    if actual > maximum {
        return Err(GuildError::OutOfRange {
            field,
            actual,
            maximum,
        });
    }
    Ok(())
}
