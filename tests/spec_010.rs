//! Public catalog and direction-resolution contract for SPEC-010.

use std::collections::HashSet;

use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, EvidenceStatus, OpcodeError, OpcodeValue,
    PacketDirection, ServerOpcode, opcode_catalog, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

const CATALOG_FIXTURE: &str = include_str!("fixtures/spec_010/catalog.tsv");

#[test]
fn complete_catalog_matches_independent_metadata_fixture() {
    let catalog: Vec<_> = opcode_catalog().collect();
    assert_eq!(
        CATALOG_FIXTURE.lines().next(),
        Some(
            "# value|canonical name|aliases|C-to-S claim|S-to-C claim|evidence status|codec status"
        )
    );
    assert_eq!(catalog.len(), 1_310);

    let mut seen_values = HashSet::new();
    let mut seen_names = HashSet::new();
    for (index, line) in CATALOG_FIXTURE.lines().skip(1).enumerate() {
        let fields: Vec<_> = line.split('|').collect();
        let value = u16::from_str_radix(fields[0], 16).unwrap();
        let info = catalog.get(index).unwrap();

        assert_eq!(usize::from(info.opcode()), index + 1);
        assert_eq!(info.opcode(), value);
        assert_eq!(info.canonical_name(), fields[1]);
        assert_eq!(info.aliases(), &parse_names(fields[2]));
        assert_eq!(
            format!("{:?}", info.direction().client_to_server()),
            fields[3]
        );
        assert_eq!(
            format!("{:?}", info.direction().server_to_client()),
            fields[4]
        );
        assert_eq!(format!("{:?}", info.evidence_status()), fields[5]);
        assert_eq!(format!("{:?}", info.codec_status()), fields[6]);
        assert!(seen_values.insert(info.opcode()));
        assert!(seen_names.insert(info.canonical_name()));
        for alias in info.aliases() {
            assert!(seen_names.insert(alias));
        }
        assert_eq!(opcode_info(u32::from(value)), Some(*info));
    }
    assert_eq!(seen_values.len(), 1_310);
    assert_eq!(seen_names.len(), 1_314);
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.evidence_status() == EvidenceStatus::LayoutCandidate)
            .count(),
        827
    );
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.evidence_status() == EvidenceStatus::CatalogOnly)
            .count(),
        334
    );
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.evidence_status() == EvidenceStatus::ReviewedCatalogOnly)
            .count(),
        52
    );
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.evidence_status() == EvidenceStatus::DirectionReviewRequired)
            .count(),
        26
    );
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.evidence_status() == EvidenceStatus::CorrectionRequired)
            .count(),
        70
    );
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.evidence_status() == EvidenceStatus::DirectionDisputed)
            .count(),
        1
    );
}

#[test]
fn four_aliases_share_single_numeric_records() {
    let cases = [
        (0x01E0, "CMSG_SET_SHEATHED", "CMSG_SETSHEATHED"),
        (0x0291, "SMSG_CHAT_SERVER_MESSAGE", "SMSG_SERVER_MESSAGE"),
        (0x02B9, "CMSG_SHOWING_HELM", "CMSG_TOGGLE_HELM"),
        (0x02BA, "CMSG_SHOWING_CLOAK", "CMSG_TOGGLE_CLOAK"),
    ];

    for (opcode, canonical, alias) in cases {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.canonical_name(), canonical);
        assert_eq!(info.aliases(), &[alias]);
    }
}

#[test]
fn client_and_server_opcodes_keep_distinct_wire_widths() {
    let client = ClientOpcode::new(u32::MAX);
    assert_eq!(client.value(), u32::MAX);
    assert_eq!(opcode_info(client.value()), None);
    assert!(matches!(
        resolve_client_opcode(client),
        Err(OpcodeError::UnknownOpcode {
            opcode: OpcodeValue::Client(raw),
            direction: PacketDirection::ClientToServer,
        }) if raw.value() == u32::MAX
    ));

    let server = ServerOpcode::new(u16::MAX);
    assert_eq!(server.value(), u16::MAX);
    assert!(matches!(
        resolve_server_opcode(server),
        Err(OpcodeError::UnknownOpcode {
            opcode: OpcodeValue::Server(raw),
            direction: PacketDirection::ServerToClient,
        }) if raw.value() == u16::MAX
    ));

    let high_client = ClientOpcode::new(0x0001_0000);
    assert_eq!(high_client.value(), 0x0001_0000);
    assert!(matches!(
        resolve_client_opcode(high_client),
        Err(OpcodeError::UnknownOpcode {
            opcode: OpcodeValue::Client(raw),
            direction: PacketDirection::ClientToServer,
        }) if raw.value() == 0x0001_0000
    ));
}

#[test]
fn asymmetric_direction_lookups_preserve_known_unimplemented_and_wrong_direction() {
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x000A)),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Client(raw),
            direction: PacketDirection::ClientToServer,
            ..
        }) if raw.value() == 0x000A
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x0008)),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ServerToClient,
            ..
        })
    ));

    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x0005)),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Server(raw),
            direction: PacketDirection::ServerToClient,
            ..
        }) if raw.value() == 0x0005
    ));
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x0005)),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ClientToServer,
            ..
        })
    ));
}

#[test]
fn unresolved_and_disputed_message_directions_remain_distinct() {
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x00C4)),
        Err(OpcodeError::DirectionUnresolved {
            direction: PacketDirection::ClientToServer,
            ..
        })
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x00C4)),
        Err(OpcodeError::DirectionUnresolved {
            direction: PacketDirection::ServerToClient,
            ..
        })
    ));

    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x0447)),
        Err(OpcodeError::KnownUnimplemented {
            direction: PacketDirection::ClientToServer,
            ..
        })
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x0447)),
        Err(OpcodeError::DirectionDisputed {
            direction: PacketDirection::ServerToClient,
            ..
        })
    ));
}

#[test]
fn native_teleport_server_direction_closes_reviewed_client_candidate() {
    let info = opcode_info(0x00C5).unwrap();
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::NotIndicated
    );
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(info.evidence_status(), EvidenceStatus::CorrectionRequired);
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x00C5)),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ClientToServer,
            ..
        })
    ));
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x00C5)).unwrap(),
        info
    );
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
}

#[test]
fn one_sided_msg_candidates_keep_opposite_direction_unresolved() {
    let cases = [
        (0x02E0, PacketDirection::ClientToServer),
        (0x038E, PacketDirection::ClientToServer),
        (0x03C6, PacketDirection::ClientToServer),
    ];

    for (opcode, candidate_direction) in cases {
        let info = opcode_info(u32::from(opcode)).unwrap();
        let (client_claim, server_claim) = (
            info.direction().client_to_server(),
            info.direction().server_to_client(),
        );
        match candidate_direction {
            PacketDirection::ClientToServer => {
                assert_eq!(client_claim, DirectionClaim::CandidateUnreviewed);
                assert_eq!(server_claim, DirectionClaim::Unresolved);
            }
            PacketDirection::ServerToClient => {
                assert_eq!(client_claim, DirectionClaim::Unresolved);
                assert_eq!(server_claim, DirectionClaim::CandidateUnreviewed);
            }
        }

        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
            Err(OpcodeError::DirectionUnresolved {
                direction: PacketDirection::ClientToServer,
                ..
            })
        ));
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(opcode)),
            Err(OpcodeError::DirectionUnresolved {
                direction: PacketDirection::ServerToClient,
                ..
            })
        ));
    }
}

#[test]
fn sentinels_and_custom_extensions_are_not_native_packets() {
    let null = opcode_info(0).unwrap();
    assert_eq!(null.canonical_name(), "NULL_OPCODE");
    assert_eq!(null.codec_status(), CodecStatus::Sentinel);
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0)),
        Err(OpcodeError::Sentinel { .. })
    ));

    let client_extension = opcode_info(0x051F).unwrap();
    assert_eq!(
        client_extension.canonical_name(),
        "TC9_CMSG_PREPARE_FOR_REDIRECT"
    );
    assert_eq!(
        client_extension.codec_status(),
        CodecStatus::ExcludedExtension
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x051F)),
        Err(OpcodeError::ExcludedExtension { .. })
    ));

    let server_extension = opcode_info(0x0520).unwrap();
    assert_eq!(
        server_extension.canonical_name(),
        "TC9_SMSG_READY_FOR_REDIRECT"
    );
    assert_eq!(
        server_extension.codec_status(),
        CodecStatus::ExcludedExtension
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x0520)),
        Err(OpcodeError::ExcludedExtension { .. })
    ));

    let bound = opcode_info(0x0521).unwrap();
    assert_eq!(bound.canonical_name(), "NUM_MSG_TYPES");
    assert_eq!(bound.codec_status(), CodecStatus::Sentinel);
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x0521)),
        Err(OpcodeError::Sentinel { .. })
    ));
}

#[test]
fn target_cast_rows_are_reviewed_catalog_only_without_codecs() {
    for (opcode, name) in [
        (0x03D0, "CMSG_TARGET_CAST"),
        (0x03D1, "CMSG_TARGET_SCRIPT_CAST"),
    ] {
        let reviewed = opcode_info(opcode).unwrap();
        assert_eq!(reviewed.canonical_name(), name);
        assert_eq!(
            reviewed.evidence_status(),
            EvidenceStatus::ReviewedCatalogOnly
        );
        assert_eq!(reviewed.codec_status(), CodecStatus::Unimplemented);
    }
}

#[test]
fn spell_cast_catalog_rows_match_implemented_codec_directions() {
    let rows: [(u16, PacketDirection); 20] = [
        (0x012E, PacketDirection::ClientToServer),
        (0x012F, PacketDirection::ClientToServer),
        (0x0130, PacketDirection::ServerToClient),
        (0x0131, PacketDirection::ServerToClient),
        (0x0132, PacketDirection::ServerToClient),
        (0x0133, PacketDirection::ServerToClient),
        (0x0138, PacketDirection::ServerToClient),
        (0x0139, PacketDirection::ServerToClient),
        (0x013A, PacketDirection::ServerToClient),
        (0x013B, PacketDirection::ClientToServer),
        (0x014D, PacketDirection::ServerToClient),
        (0x01E2, PacketDirection::ServerToClient),
        (0x01F0, PacketDirection::ClientToServer),
        (0x02A6, PacketDirection::ServerToClient),
        (0x0330, PacketDirection::ServerToClient),
        (0x03F8, PacketDirection::ClientToServer),
        (0x0462, PacketDirection::ClientToServer),
        (0x048E, PacketDirection::ServerToClient),
        (0x04BE, PacketDirection::ClientToServer),
        (0x04BF, PacketDirection::ServerToClient),
    ];

    for (opcode, direction) in rows {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        match direction {
            PacketDirection::ClientToServer => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::Catalogued
                );
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::NotIndicated
                );
                assert_eq!(
                    resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).unwrap(),
                    info
                );
            }
            PacketDirection::ServerToClient => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::NotIndicated
                );
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::Catalogued
                );
                assert_eq!(
                    resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
                    info
                );
            }
        }
    }
}

#[test]
fn spec_033_admitted_opcodes_resolve_and_exclusions_are_reviewed() {
    let client_codecs = [0x0202, 0x021F, 0x0220, 0x0251, 0x02AA, 0x04C1, 0x04C2];
    for opcode in client_codecs {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued,
            "{opcode:#06X}"
        );
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
            info,
            "{opcode:#06X}"
        );
    }

    let server_codecs = [
        0x0127, 0x012A, 0x012B, 0x012C, 0x0203, 0x02AA, 0x03F4, 0x041E, 0x04C0,
    ];
    for opcode in server_codecs {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued,
            "{opcode:#06X}"
        );
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
            info
        );
    }

    for opcode in [0x0201, 0x0213, 0x0466, 0x0467, 0x04C3] {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.evidence_status(), EvidenceStatus::ReviewedCatalogOnly);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(opcode)),
            Err(OpcodeError::KnownUnimplemented { .. })
        ));
    }

    let reset = opcode_info(0x04FA).unwrap();
    assert_eq!(reset.evidence_status(), EvidenceStatus::ReviewedCatalogOnly);
    assert_eq!(reset.codec_status(), CodecStatus::Unimplemented);
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x04FA)),
        Err(OpcodeError::KnownUnimplemented { .. })
    ));
}

#[test]
fn catalog_boundary_and_candidate_statuses_are_explicit() {
    let mut catalog = opcode_catalog();
    let first = catalog.next().unwrap();
    let last = catalog.last().unwrap();
    assert_eq!(first.opcode(), 0x0001);
    assert_eq!(last.opcode(), 0x051E);
    assert_eq!(last.canonical_name(), "SMSG_MULTIPLE_MOVES");

    let catalog_only = opcode_info(0x0003).unwrap();
    assert_eq!(catalog_only.evidence_status(), EvidenceStatus::CatalogOnly);
    assert_eq!(catalog_only.codec_status(), CodecStatus::Unimplemented);

    let reviewed_ghost = opcode_info(0x01E5).unwrap();
    assert_eq!(reviewed_ghost.canonical_name(), "CMSG_GHOST");
    assert_eq!(
        reviewed_ghost.evidence_status(),
        EvidenceStatus::ReviewedCatalogOnly
    );
    assert_eq!(reviewed_ghost.codec_status(), CodecStatus::Unimplemented);

    let reviewed_resurrect_failed = opcode_info(0x0252).unwrap();
    assert_eq!(
        reviewed_resurrect_failed.canonical_name(),
        "SMSG_RESURRECT_FAILED"
    );
    assert_eq!(
        reviewed_resurrect_failed.evidence_status(),
        EvidenceStatus::ReviewedCatalogOnly
    );
    assert_eq!(
        reviewed_resurrect_failed.codec_status(),
        CodecStatus::Unimplemented
    );

    // ORACLE-017: implemented native corrections must remain visible even though
    // pinned wow_messages has declarations for both response opcodes.
    for opcode in [0x005B, 0x0244] {
        let corrected = opcode_info(opcode).unwrap();
        assert_eq!(
            corrected.evidence_status(),
            EvidenceStatus::CorrectionRequired
        );
        assert_eq!(corrected.codec_status(), CodecStatus::Implemented);
    }

    // SPEC-022 admits both ACK directions with different body layouts.
    let ack = opcode_info(0x00C7).unwrap();
    assert_eq!(
        ack.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        ack.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(ack.codec_status(), CodecStatus::Implemented);
}

fn parse_names(value: &str) -> Vec<&str> {
    if value.is_empty() {
        Vec::new()
    } else {
        value.split(',').collect()
    }
}
