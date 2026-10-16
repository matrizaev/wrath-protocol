//! Static build-12340 world opcode catalog tables.

use super::{CodecStatus, DirectionClaim, DirectionEvidence, EvidenceStatus, OpcodeInfo};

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
const C2S_UNREVIEWED: DirectionEvidence = DirectionEvidence::CLIENT_TO_SERVER_UNREVIEWED;
const S2C_UNREVIEWED: DirectionEvidence = DirectionEvidence::SERVER_TO_CLIENT_UNREVIEWED;
const UNRESOLVED: DirectionEvidence = DirectionEvidence::UNRESOLVED;
const C2S_CANDIDATE_S2C_CATALOGUED: DirectionEvidence = DirectionEvidence {
    client_to_server: DirectionClaim::CandidateUnreviewed,
    server_to_client: DirectionClaim::Catalogued,
};
const CALENDAR: DirectionEvidence = DirectionEvidence::CLIENT_TO_SERVER_SERVER_DISPUTED;
const LAYOUT: EvidenceStatus = EvidenceStatus::LayoutCandidate;
const CATALOG_ONLY: EvidenceStatus = EvidenceStatus::CatalogOnly;
const REVIEWED_CATALOG_ONLY: EvidenceStatus = EvidenceStatus::ReviewedCatalogOnly;
const DIRECTION_REVIEW: EvidenceStatus = EvidenceStatus::DirectionReviewRequired;
const CORRECTION: EvidenceStatus = EvidenceStatus::CorrectionRequired;
const DIRECTION_DISPUTED: EvidenceStatus = EvidenceStatus::DirectionDisputed;

pub(super) fn iter() -> impl Iterator<Item = &'static OpcodeInfo> {
    low::ENTRIES
        .iter()
        .chain(middle::ENTRIES.iter())
        .chain(high::ENTRIES.iter())
}

pub(super) fn get(mut index: usize) -> Option<&'static OpcodeInfo> {
    if let Some(info) = low::ENTRIES.get(index) {
        return Some(info);
    }
    index = index.checked_sub(low::ENTRIES.len())?;
    if let Some(info) = middle::ENTRIES.get(index) {
        return Some(info);
    }
    index = index.checked_sub(middle::ENTRIES.len())?;
    high::ENTRIES.get(index)
}

pub(super) const NULL_OPCODE_INFO: OpcodeInfo = OpcodeInfo {
    opcode: 0x0000,
    canonical_name: "NULL_OPCODE",
    aliases: &[],
    direction: DirectionEvidence::NONE,
    codec_status: CodecStatus::Sentinel,
    evidence_status: EvidenceStatus::NotApplicable,
};

pub(super) const TC9_CMSG_INFO: OpcodeInfo = OpcodeInfo {
    opcode: 0x051F,
    canonical_name: "TC9_CMSG_PREPARE_FOR_REDIRECT",
    aliases: &[],
    direction: DirectionEvidence::NONE,
    codec_status: CodecStatus::ExcludedExtension,
    evidence_status: EvidenceStatus::NotApplicable,
};

pub(super) const TC9_SMSG_INFO: OpcodeInfo = OpcodeInfo {
    opcode: 0x0520,
    canonical_name: "TC9_SMSG_READY_FOR_REDIRECT",
    aliases: &[],
    direction: DirectionEvidence::NONE,
    codec_status: CodecStatus::ExcludedExtension,
    evidence_status: EvidenceStatus::NotApplicable,
};

pub(super) const NUM_MSG_TYPES_INFO: OpcodeInfo = OpcodeInfo {
    opcode: 0x0521,
    canonical_name: "NUM_MSG_TYPES",
    aliases: &[],
    direction: DirectionEvidence::NONE,
    codec_status: CodecStatus::Sentinel,
    evidence_status: EvidenceStatus::NotApplicable,
};
