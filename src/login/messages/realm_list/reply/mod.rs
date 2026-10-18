//! `CMD_REALM_LIST_Server` (S→C, opcode `0x10`).

use super::{
    MAX_U16_LENGTH, MINIMUM_BODY_LENGTH, MINIMUM_REALM_RECORD_LENGTH, REALM_LIST_OPCODE, Realm,
    RealmListError,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client realm list with retained raw header and footer words.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRealmListReply {
    header: u32,
    realms: Vec<Realm>,
    realm_count: u16,
    footer: u16,
    body_length: u16,
    encoded_packet_length: usize,
}

impl SmsgRealmListReply {
    /// Constructs a reply and derives its checked count and body length.
    ///
    /// The body comprises a u32 header, u16 count, realm records, and u16
    /// footer. Its u16 wire length includes the footer and excludes opcode and
    /// length field. No build, realm ID, population, or endpoint policy applies.
    ///
    /// # Errors
    ///
    /// Returns [`RealmListError::TooManyRealms`] if the count exceeds `u16`,
    /// [`RealmListError::BodyTooLong`] if the aggregate body exceeds `u16`, or
    /// [`RealmListError::LengthOverflow`] if checked size arithmetic fails.
    pub fn try_new(header: u32, realms: Vec<Realm>, footer: u16) -> Result<Self, RealmListError> {
        let realm_count =
            u16::try_from(realms.len()).map_err(|_| RealmListError::TooManyRealms {
                actual: realms.len(),
                maximum: MAX_U16_LENGTH,
            })?;
        let body_length = realms
            .iter()
            .try_fold(MINIMUM_BODY_LENGTH, |length, realm| {
                length
                    .checked_add(realm.encoded_length)
                    .ok_or(RealmListError::LengthOverflow {
                        field: "realm-list body",
                    })
            })?;
        if body_length > MAX_U16_LENGTH {
            return Err(RealmListError::BodyTooLong {
                actual: body_length,
                maximum: MAX_U16_LENGTH,
            });
        }
        let body_length = u16::try_from(body_length).map_err(|_| RealmListError::BodyTooLong {
            actual: body_length,
            maximum: MAX_U16_LENGTH,
        })?;
        let encoded_packet_length =
            usize::from(body_length)
                .checked_add(3)
                .ok_or(RealmListError::LengthOverflow {
                    field: "complete realm-list packet",
                })?;
        Ok(Self {
            header,
            realms,
            realm_count,
            footer,
            body_length,
            encoded_packet_length,
        })
    }

    /// Decodes exactly one complete server realm-list reply packet.
    ///
    /// Packet layout: opcode `0x10`, body length u16, raw header u32, count u16,
    /// variable realm records, and raw footer u16. Length includes body header,
    /// records, and footer. Every nested read stays within its declared body;
    /// the record region excludes the protected two-byte footer.
    ///
    /// # Errors
    ///
    /// Returns typed errors for wrong opcode, body length below eight, truncated
    /// or trailing bytes, infeasible counts, unterminated/overlong strings,
    /// truncated selected build fields, or allocation failure.
    pub fn decode_packet(input: &[u8]) -> Result<Self, RealmListError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != REALM_LIST_OPCODE {
            return Err(RealmListError::UnexpectedOpcode { actual: opcode });
        }
        let body_length = packet.read_u16_le()?;
        let body_length_usize = usize::from(body_length);
        if body_length_usize < MINIMUM_BODY_LENGTH {
            return Err(RealmListError::InvalidBodyLength {
                actual: body_length_usize,
                minimum: MINIMUM_BODY_LENGTH,
            });
        }

        let mut body = packet.subreader(body_length_usize)?;
        let records_length =
            body_length_usize
                .checked_sub(2)
                .ok_or(RealmListError::LengthOverflow {
                    field: "realm-list record region",
                })?;
        let mut records = body.subreader(records_length)?;
        let header = records.read_u32_le()?;
        let count = records.read_u16_le()?;
        let remaining = records.remaining()?;
        Self::validate_count_feasibility(count, remaining)?;
        let count_usize = usize::from(count);

        let mut realms = Vec::new();
        realms
            .try_reserve_exact(count_usize)
            .map_err(|source| RealmListError::Allocation { source })?;
        for _ in 0..count_usize {
            realms.push(Realm::read_from(&mut records)?);
        }
        records.finish()?;
        let footer = body.read_u16_le()?;
        body.finish()?;
        packet.finish()?;

        let encoded_packet_length =
            body_length_usize
                .checked_add(3)
                .ok_or(RealmListError::LengthOverflow {
                    field: "complete realm-list packet",
                })?;
        Ok(Self {
            header,
            realms,
            realm_count: count,
            footer,
            body_length,
            encoded_packet_length,
        })
    }

    /// Rejects counts whose minimum-size records exceed available record bytes.
    pub(crate) fn validate_count_feasibility(
        count: u16,
        remaining: usize,
    ) -> Result<(), RealmListError> {
        let count_usize = usize::from(count);
        let minimum_bytes = count_usize.checked_mul(MINIMUM_REALM_RECORD_LENGTH).ok_or(
            RealmListError::LengthOverflow {
                field: "minimum realm record bytes",
            },
        )?;
        if minimum_bytes > remaining {
            return Err(RealmListError::InfeasibleCount {
                count: count_usize,
                minimum_bytes,
                remaining,
            });
        }
        Ok(())
    }

    /// Encodes this reply as a newly allocated complete packet.
    ///
    /// The exact output capacity is reserved before any bytes are written.
    ///
    /// # Errors
    ///
    /// Returns typed errors if capacity reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, RealmListError> {
        let mut packet = Writer::with_capacity(self.encoded_packet_length)?;
        packet.write_u8(REALM_LIST_OPCODE)?;
        packet.write_u16_le(self.body_length)?;
        packet.write_u32_le(self.header)?;
        packet.write_u16_le(self.realm_count)?;
        for realm in &self.realms {
            realm.write_to(&mut packet)?;
        }
        packet.write_u16_le(self.footer)?;
        Ok(packet.finish())
    }

    /// Returns the exact complete packet length, including opcode and size.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.encoded_packet_length
    }

    /// Returns the server realm-list opcode `0x10`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        REALM_LIST_OPCODE
    }

    /// Returns the preserved raw header word.
    #[must_use]
    pub const fn header(&self) -> u32 {
        self.header
    }

    /// Borrows the realm records in wire order.
    #[must_use]
    pub fn realms(&self) -> &[Realm] {
        &self.realms
    }

    /// Returns the preserved raw footer word.
    #[must_use]
    pub const fn footer(&self) -> u16 {
        self.footer
    }

    /// Returns the exact body length stored in the packet's u16 field.
    #[must_use]
    pub const fn body_length(&self) -> u16 {
        self.body_length
    }
}
