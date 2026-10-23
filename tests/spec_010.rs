//! Public catalog and direction-resolution contract for SPEC-010.

use std::collections::HashSet;

use wrath_protocol::world::messages::group::{
    CmsgRaidReadyCheckFinished, SmsgRaidReadyCheckFinished,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_catalog, opcode_info, resolve_client_opcode, resolve_server_opcode,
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
        assert!(matches!(
            fields[5],
            "LayoutCandidate"
                | "CatalogOnly"
                | "ReviewedCatalogOnly"
                | "DirectionReviewRequired"
                | "CorrectionRequired"
                | "DirectionDisputed"
                | "NotApplicable"
        ));
        assert_eq!(format!("{:?}", info.codec_status()), fields[6]);
        assert!(seen_values.insert(info.opcode()));
        assert!(seen_names.insert(info.canonical_name()));
        for alias in info.aliases() {
            assert!(seen_names.insert(alias));
        }
        assert_eq!(opcode_info(u32::from(value)), Some(*info));
    }
    assert_eq!(seen_values.len(), 1_310);
    assert_eq!(seen_names.len(), 1_316);
    assert_eq!(fixture_evidence_count("LayoutCandidate"), 846);
    assert_eq!(fixture_evidence_count("CatalogOnly"), 309);
    assert_eq!(fixture_evidence_count("ReviewedCatalogOnly"), 69);
    assert_eq!(fixture_evidence_count("DirectionReviewRequired"), 9);
    assert_eq!(fixture_evidence_count("CorrectionRequired"), 76);
    assert_eq!(fixture_evidence_count("DirectionDisputed"), 1);
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.codec_status() == CodecStatus::Implemented)
            .count(),
        797
    );
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.codec_status() == CodecStatus::Unimplemented)
            .count(),
        513
    );
    assert!(CATALOG_FIXTURE.lines().skip(1).all(|line| {
        let fields: Vec<_> = line.split('|').collect();
        fields[5] != "ReviewedCatalogOnly" || fields[6] == "Unimplemented"
    }));
}

#[test]
fn every_implemented_catalog_codec_resolves_for_its_catalogued_direction() {
    let available: Vec<_> = opcode_catalog()
        .filter(|info| info.codec_status() == CodecStatus::Implemented)
        .collect();
    assert_eq!(available.len(), 797);

    for info in available {
        if info.direction().client_to_server() == DirectionClaim::Catalogued {
            assert_eq!(
                resolve_client_opcode(ClientOpcode::new(u32::from(info.opcode()))).unwrap(),
                info,
                "client opcode {:#06X}",
                info.opcode()
            );
        }
        if info.direction().server_to_client() == DirectionClaim::Catalogued {
            assert_eq!(
                resolve_server_opcode(ServerOpcode::new(info.opcode())).unwrap(),
                info,
                "server opcode {:#06X}",
                info.opcode()
            );
        }
    }
}

#[test]
fn spec_050_xp_toggle_resolves_as_implemented_server_codec() {
    let info = opcode_info(0x04ED).unwrap();
    assert_eq!(info.canonical_name(), "SMSG_TOGGLE_XP_GAIN");
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x04ED)).unwrap(),
        info
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x04ED)),
        Err(OpcodeError::WrongDirection { .. })
    ));
}

#[test]
fn raid_ready_check_finished_has_codecs_for_both_catalogued_directions() {
    let info = opcode_info(0x03C6).unwrap();
    assert_eq!(CmsgRaidReadyCheckFinished::OPCODE, 0x03C6);
    assert_eq!(SmsgRaidReadyCheckFinished::OPCODE, 0x03C6);
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(0x03C6)).unwrap(),
        info
    );
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x03C6)).unwrap(),
        info
    );
}

#[test]
fn spec_048_petition_and_tabard_codec_directions_resolve() {
    let rows: [(u16, PacketDirection); 19] = [
        (0x01BB, PacketDirection::ClientToServer),
        (0x01BC, PacketDirection::ServerToClient),
        (0x01BD, PacketDirection::ClientToServer),
        (0x01BE, PacketDirection::ClientToServer),
        (0x01BF, PacketDirection::ServerToClient),
        (0x01C0, PacketDirection::ClientToServer),
        (0x01C1, PacketDirection::ServerToClient),
        (0x01C2, PacketDirection::ClientToServer),
        (0x01C2, PacketDirection::ServerToClient),
        (0x01C3, PacketDirection::ClientToServer),
        (0x01C4, PacketDirection::ClientToServer),
        (0x01C5, PacketDirection::ServerToClient),
        (0x01C6, PacketDirection::ClientToServer),
        (0x01C7, PacketDirection::ServerToClient),
        (0x01F2, PacketDirection::ClientToServer),
        (0x01F2, PacketDirection::ServerToClient),
        (0x02C1, PacketDirection::ClientToServer),
        (0x02C1, PacketDirection::ServerToClient),
        (0x038F, PacketDirection::ServerToClient),
    ];

    for (opcode, direction) in rows {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        match direction {
            PacketDirection::ClientToServer => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::Catalogued,
                    "client direction for {opcode:#06X}"
                );
                assert_eq!(
                    resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).unwrap(),
                    info,
                    "client resolver for {opcode:#06X}"
                );
            }
            PacketDirection::ServerToClient => {
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::Catalogued,
                    "server direction for {opcode:#06X}"
                );
                assert_eq!(
                    resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
                    info,
                    "server resolver for {opcode:#06X}"
                );
            }
        }
    }
}

#[test]
fn public_codec_availability_does_not_depend_on_fixture_evidence() {
    for opcode in [0x001D, 0x00F9, 0x014F, 0x019C, 0x020D, 0x0313, 0x0475] {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        match info.direction().client_to_server() {
            DirectionClaim::Catalogued => {
                assert_eq!(
                    resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
                    info
                );
            }
            DirectionClaim::NotIndicated => {
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::Catalogued
                );
                assert_eq!(
                    resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap()))
                        .unwrap(),
                    info
                );
            }
            _ => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::Catalogued
                );
                assert_eq!(
                    resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
                    info
                );
            }
        }
        assert_ne!(fixture_evidence_status(opcode), "");
    }
}

#[test]
fn six_aliases_share_single_numeric_records() {
    let cases = [
        (
            0x0180,
            "SMSG_NPC_TEXT_UPDATE",
            "SMSG_QUERY_NPC_TEXT_RESPONSE",
        ),
        (0x01E0, "CMSG_SET_SHEATHED", "CMSG_SETSHEATHED"),
        (0x0225, "CMSG_CHAT_IGNORED", "CMSG_CHAT_REPORT_IGNORED"),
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
    assert_eq!(fixture_evidence_status(0x00C5), "CorrectionRequired");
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
fn one_sided_msg_direction_claims_remain_explicit() {
    let cases = [(0x02E0, PacketDirection::ClientToServer)];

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

    let party_assignment = opcode_info(0x038E).unwrap();
    assert_eq!(
        party_assignment.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        party_assignment.direction().server_to_client(),
        DirectionClaim::NotIndicated
    );
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(0x038E)).unwrap(),
        party_assignment
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x038E)),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ServerToClient,
            ..
        })
    ));

    let ready_check_confirm = opcode_info(0x03AE).unwrap();
    assert_eq!(ready_check_confirm.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        ready_check_confirm.direction().client_to_server(),
        DirectionClaim::Unresolved
    );
    assert_eq!(
        ready_check_confirm.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x03AE)),
        Err(OpcodeError::DirectionUnresolved {
            direction: PacketDirection::ClientToServer,
            ..
        })
    ));
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x03AE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
}

#[test]
fn source_only_values_are_unknown_to_runtime_catalog() {
    for opcode in [0x0000_u16, 0x051F, 0x0520, 0x0521] {
        assert_eq!(opcode_info(u32::from(opcode)), None);
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
            Err(OpcodeError::UnknownOpcode {
                opcode: OpcodeValue::Client(raw),
                direction: PacketDirection::ClientToServer,
            }) if raw.value() == u32::from(opcode)
        ));
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(opcode)),
            Err(OpcodeError::UnknownOpcode {
                opcode: OpcodeValue::Server(raw),
                direction: PacketDirection::ServerToClient,
            }) if raw.value() == opcode
        ));
    }
}

#[test]
fn target_cast_rows_remain_unimplemented_with_reviewed_fixture_dispositions() {
    for (opcode, name) in [
        (0x03D0, "CMSG_TARGET_CAST"),
        (0x03D1, "CMSG_TARGET_SCRIPT_CAST"),
    ] {
        let reviewed = opcode_info(opcode).unwrap();
        assert_eq!(reviewed.canonical_name(), name);
        assert_eq!(fixture_evidence_status(opcode), "ReviewedCatalogOnly");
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
        assert_eq!(fixture_evidence_status(opcode), "ReviewedCatalogOnly");
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(opcode)),
            Err(OpcodeError::KnownUnimplemented { .. })
        ));
    }

    let reset = opcode_info(0x04FA).unwrap();
    assert_eq!(fixture_evidence_status(0x04FA), "ReviewedCatalogOnly");
    assert_eq!(reset.codec_status(), CodecStatus::Unimplemented);
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x04FA)),
        Err(OpcodeError::KnownUnimplemented { .. })
    ));
}

#[test]
fn catalog_boundary_and_fixture_evidence_are_explicit() {
    let mut catalog = opcode_catalog();
    let first = catalog.next().unwrap();
    let last = catalog.last().unwrap();
    assert_eq!(first.opcode(), 0x0001);
    assert_eq!(last.opcode(), 0x051E);
    assert_eq!(last.canonical_name(), "SMSG_MULTIPLE_MOVES");

    let catalog_only = opcode_info(0x0003).unwrap();
    assert_eq!(fixture_evidence_status(0x0003), "CatalogOnly");
    assert_eq!(catalog_only.codec_status(), CodecStatus::Unimplemented);

    let reviewed_ghost = opcode_info(0x01E5).unwrap();
    assert_eq!(reviewed_ghost.canonical_name(), "CMSG_GHOST");
    assert_eq!(fixture_evidence_status(0x01E5), "ReviewedCatalogOnly");
    assert_eq!(reviewed_ghost.codec_status(), CodecStatus::Unimplemented);

    let resurrect_failed = opcode_info(0x0252).unwrap();
    assert_eq!(resurrect_failed.canonical_name(), "SMSG_RESURRECT_FAILED");
    assert_eq!(fixture_evidence_status(0x0252), "LayoutCandidate");
    assert_eq!(resurrect_failed.codec_status(), CodecStatus::Implemented);

    // ORACLE-017: implemented native corrections must remain visible even though
    // pinned wow_messages has declarations for both response opcodes.
    for opcode in [0x005B, 0x0244] {
        let corrected = opcode_info(opcode).unwrap();
        assert_eq!(fixture_evidence_status(opcode), "CorrectionRequired");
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

fn fixture_evidence_count(status: &str) -> usize {
    CATALOG_FIXTURE
        .lines()
        .skip(1)
        .filter(|line| line.split('|').nth(5) == Some(status))
        .count()
}

#[expect(
    clippy::unwrap_used,
    reason = "reviewed catalog fixture contains every catalogued opcode"
)]
fn fixture_evidence_status(opcode: u32) -> &'static str {
    let prefix = format!("{opcode:04X}|");
    CATALOG_FIXTURE
        .lines()
        .skip(1)
        .find(|line| line.starts_with(&prefix))
        .and_then(|line| line.split('|').nth(5))
        .unwrap()
}

fn parse_names(value: &str) -> Vec<&str> {
    if value.is_empty() {
        Vec::new()
    } else {
        value.split(',').collect()
    }
}
