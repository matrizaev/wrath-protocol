//! Static build-12340 world opcode catalog tables.

use super::{DirectionClaim, DirectionEvidence, OpcodeInfo};

mod high;
mod low;
mod middle;

const C2S: DirectionEvidence = DirectionEvidence::CLIENT_TO_SERVER;
const S2C: DirectionEvidence = DirectionEvidence::SERVER_TO_CLIENT;
const BOTH: DirectionEvidence = DirectionEvidence {
    client_to_server: DirectionClaim::Catalogued,
    server_to_client: DirectionClaim::Catalogued,
};
const BOTH_UNREVIEWED: DirectionEvidence = DirectionEvidence::BOTH_UNREVIEWED;
const S2C_CLIENT_UNRESOLVED: DirectionEvidence =
    DirectionEvidence::SERVER_TO_CLIENT_CLIENT_UNRESOLVED;
const UNRESOLVED: DirectionEvidence = DirectionEvidence::UNRESOLVED;
pub(super) fn iter() -> impl Iterator<Item = &'static OpcodeInfo> {
    low::ENTRIES
        .iter()
        .chain(middle::ENTRIES.iter())
        .chain(high::ENTRIES.iter())
}

pub(super) fn get(opcode: u16) -> Option<&'static OpcodeInfo> {
    find(low::ENTRIES, opcode)
        .or_else(|| find(middle::ENTRIES, opcode))
        .or_else(|| find(high::ENTRIES, opcode))
}

fn find(entries: &'static [OpcodeInfo], opcode: u16) -> Option<&'static OpcodeInfo> {
    entries
        .binary_search_by_key(&opcode, OpcodeInfo::opcode)
        .ok()
        .and_then(|index| entries.get(index))
}
