//! Bidirectional stable-list message and nested stable-pet records (`0x026F`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::{Guid, WireCString};

const MIN_STABLED_PET_BYTES: usize = 14;
const MAX_NATIVE_STABLED_RECORDS: usize = 5;
const STABLED_PET_STATE_BIT: u8 = 0x02;

/// Client request for stable-master list (`MSG_LIST_STABLED_PETS`, `0x026F`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgListStabledPets {
    npc: Guid,
}

impl CmsgListStabledPets {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x026F;

    /// Creates request with full NPC GUID.
    pub const fn new(npc: Guid) -> Self {
        Self { npc }
    }

    /// Returns NPC GUID.
    pub const fn npc(&self) -> Guid {
        self.npc
    }

    /// Decodes one full little-endian GUID (8 bytes).
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let npc = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { npc })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(8)
    }

    /// Encodes one full little-endian GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.npc.value())?;
        Ok(writer.finish())
    }
}

/// Name in one stable-list record.
///
/// No codec-local byte-length limit is imposed. The native receiver copies at
/// most 80 bytes to its name buffer; when those 80 bytes contain no NUL, it
/// advances over one more input byte without checking it, then reads the state
/// octet. Thus an 80-byte name followed by NUL is still consumed by the native
/// handler, though NUL does not fit in its destination buffer. For longer names,
/// the native helper's cursor behavior is not CString-equivalent; this codec
/// follows the terminated field boundary and makes no native suffix claim.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct StablePetName(WireCString);

impl StablePetName {
    /// Creates a validated stable-list name from raw bytes.
    ///
    /// # Errors
    /// Returns a string primitive error for interior NUL or allocation failure.
    /// The maximum accepted length is bounded by available memory and, when
    /// decoding, the enclosing body and following record fields.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, PetError> {
        Ok(Self::from(WireCString::try_from_bytes(bytes)?))
    }

    /// Borrows raw name bytes, excluding the wire NUL terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    fn read_from_reader_with_minimum_remaining(
        reader: &mut Reader<'_>,
        minimum_remaining: usize,
    ) -> Result<Self, PetError> {
        let name = WireCString::read_from_reader_with_minimum_remaining(reader, minimum_remaining)?;
        Ok(Self::from(name))
    }

    fn encoded_nul_len(&self) -> Result<usize, PetError> {
        Ok(self.0.encoded_nul_len()?)
    }

    fn write_terminated(&self, writer: &mut Writer) -> Result<(), PetError> {
        Ok(self.0.write_terminated(writer)?)
    }
}

impl From<WireCString> for StablePetName {
    fn from(name: WireCString) -> Self {
        Self(name)
    }
}

/// One stable-list entry.
///
/// Independent wire fields are public. `name` uses [`StablePetName`] to retain
/// raw `CString` bytes without a codec-local length restriction.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct StabledPet {
    /// Pet-number word.
    pub pet_number: u32,
    /// Creature-entry word.
    pub entry: u32,
    /// Pet-level word.
    pub level: u32,
    /// Raw-byte name; the codec imposes no length cap beyond the enclosing body.
    pub name: StablePetName,
    /// Raw slot/state octet.
    pub slot: u8,
}

/// Server stable-list message (`MSG_LIST_STABLED_PETS`, `0x026F`).
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgListStabledPets {
    npc: Guid,
    stable_slots: u8,
    pets: Vec<StabledPet>,
}

impl SmsgListStabledPets {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x026F;

    /// Creates a list after validating its u8 count and native storage accesses.
    ///
    /// The native receiver stores each row at its current `m_pets[i + 1]` before
    /// examining state. State bit `0x02` advances that index; a clear bit copies
    /// the row to `m_pets[0]` and leaves the index unchanged. At most five rows
    /// may set bit `0x02`, and no row may follow the fifth.
    ///
    /// # Errors
    /// Returns a count-width error above 255 entries, or
    /// [`PetError::NativeStableListCapacity`] for a state sequence that would
    /// address beyond the native six-entry array.
    pub fn try_new(npc: Guid, stable_slots: u8, pets: Vec<StabledPet>) -> Result<Self, PetError> {
        u8::try_from(pets.len()).map_err(|_| {
            PetError::Write(WriteError::LengthOverflow {
                field: "stable pet count width",
            })
        })?;
        validate_native_stable_list_capacity(&pets)?;
        Ok(Self {
            npc,
            stable_slots,
            pets,
        })
    }

    /// Returns stable-master NPC GUID.
    pub const fn npc(&self) -> Guid {
        self.npc
    }

    /// Returns raw stable-slot-count octet.
    #[must_use]
    pub const fn stable_slots(&self) -> u8 {
        self.stable_slots
    }

    /// Returns stable records in transmitted order.
    #[must_use]
    pub fn pets(&self) -> &[StabledPet] {
        &self.pets
    }

    /// Decodes NPC GUID, two u8 counts, and count-delimited pet records.
    ///
    /// Each record is pet number u32, entry u32, level u32, `CString` name, and
    /// raw slot/state u8. Minimum record width is 14 bytes. Count feasibility
    /// is checked before allocation; strings reserve minimum bytes for following
    /// records and current slot byte. No local string-length cap is applied;
    /// the enclosing body bounds each `CString` and its required suffix. The
    /// native receiver's full 80-byte buffer path advances one more byte without
    /// checking it for NUL before reading state; beyond that destination, native
    /// cursor behavior is not CString-equivalent. Native storage permits at most
    /// five records with state bit `0x02`
    /// set, and the fifth must be final. A row with that bit clear is copied to
    /// `m_pets[0]` and does not advance the native list index; the next row reuses
    /// the same `m_pets[i + 1]` destination. Other state bits remain raw.
    ///
    /// # Errors
    /// Returns typed truncation, malformed string, allocation, count-width,
    /// native-array-capacity, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let npc = Guid::new(reader.read_u64_le()?);
        let count = usize::from(reader.read_u8()?);
        let stable_slots = reader.read_u8()?;
        let minimum_records = count
            .checked_mul(MIN_STABLED_PET_BYTES)
            .ok_or(PetError::Read(ReadError::LengthOverflow {
                field: "stable pet minimum record region",
            }))?;
        reader.require_remaining(minimum_records)?;

        let mut pets = Vec::new();
        pets.try_reserve_exact(count)
            .map_err(|source| PetError::Read(ReadError::Allocation { source }))?;
        let mut stabled_records = 0_usize;
        for index in 0..count {
            if stabled_records == MAX_NATIVE_STABLED_RECORDS {
                return Err(PetError::NativeStableListCapacity {
                    record_index: index,
                    stabled_records,
                });
            }
            let pet_number = reader.read_u32_le()?;
            let entry = reader.read_u32_le()?;
            let level = reader.read_u32_le()?;
            let remaining_records = count
                .checked_sub(index)
                .and_then(|remaining| remaining.checked_sub(1))
                .ok_or(PetError::Read(ReadError::LengthOverflow {
                    field: "stable pet remaining count",
                }))?;
            let following_records =
                remaining_records
                    .checked_mul(MIN_STABLED_PET_BYTES)
                    .ok_or(PetError::Read(ReadError::LengthOverflow {
                        field: "stable pet remaining record region",
                    }))?;
            let minimum_suffix = following_records.checked_add(1).ok_or(PetError::Read(
                ReadError::LengthOverflow {
                    field: "stable pet slot and following records",
                },
            ))?;
            let name =
                StablePetName::read_from_reader_with_minimum_remaining(reader, minimum_suffix)?;
            let slot = reader.read_u8()?;
            if slot & STABLED_PET_STATE_BIT != 0 {
                stabled_records =
                    stabled_records
                        .checked_add(1)
                        .ok_or(PetError::NativeStableListCapacity {
                            record_index: index,
                            stabled_records,
                        })?;
            }
            pets.push(StabledPet {
                pet_number,
                entry,
                level,
                name,
                slot,
            });
        }
        Ok(Self {
            npc,
            stable_slots,
            pets,
        })
    }

    /// Returns exact body length after checking count and all nested sizes.
    ///
    /// # Errors
    /// Returns typed count or size-arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, PetError> {
        let _count = u8::try_from(self.pets.len()).map_err(|_| {
            PetError::Write(WriteError::LengthOverflow {
                field: "stable pet count width",
            })
        })?;
        self.pets.iter().try_fold(10_usize, |length, pet| {
            let name_len = pet.name.encoded_nul_len()?;
            let record_len = 13_usize.checked_add(name_len).ok_or(PetError::Write(
                WriteError::LengthOverflow {
                    field: "stable pet record length",
                },
            ))?;
            length
                .checked_add(record_len)
                .ok_or(PetError::Write(WriteError::LengthOverflow {
                    field: "stable pet list body length",
                }))
        })
    }

    /// Encodes header and every stable record in transmitted order.
    ///
    /// All count and size checks happen before buffer allocation. No partial
    /// output escapes on failure.
    ///
    /// # Errors
    /// Returns typed nested primitive, size, or allocation errors. The
    /// constructor has already established the native-array-capacity invariant.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let count = u8::try_from(self.pets.len()).map_err(|_| {
            PetError::Write(WriteError::LengthOverflow {
                field: "stable pet count width",
            })
        })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.npc.value())?;
        writer.write_u8(count)?;
        writer.write_u8(self.stable_slots)?;
        for pet in &self.pets {
            writer.write_u32_le(pet.pet_number)?;
            writer.write_u32_le(pet.entry)?;
            writer.write_u32_le(pet.level)?;
            pet.name.write_terminated(&mut writer)?;
            writer.write_u8(pet.slot)?;
        }
        Ok(writer.finish())
    }
}

fn validate_native_stable_list_capacity(pets: &[StabledPet]) -> Result<(), PetError> {
    let mut stabled_records = 0_usize;
    for (record_index, pet) in pets.iter().enumerate() {
        if stabled_records == MAX_NATIVE_STABLED_RECORDS {
            return Err(PetError::NativeStableListCapacity {
                record_index,
                stabled_records,
            });
        }
        if pet.slot & STABLED_PET_STATE_BIT != 0 {
            stabled_records =
                stabled_records
                    .checked_add(1)
                    .ok_or(PetError::NativeStableListCapacity {
                        record_index,
                        stabled_records,
                    })?;
        }
    }
    Ok(())
}
