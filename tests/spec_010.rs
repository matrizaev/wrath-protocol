//! Public catalog and direction-resolution contract for SPEC-010.

use std::collections::HashSet;

use wrath_protocol::world::messages::client_settings::SmsgClientcacheVersion;
use wrath_protocol::world::messages::group::{
    CmsgRaidReadyCheckFinished, SmsgRaidReadyCheckFinished,
};
use wrath_protocol::world::messages::warden::{CmsgWardenData, SmsgWardenData};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, NATIVE_OPCODE_COUNT, OpcodeError, OpcodeInfo,
    OpcodeValue, PacketDirection, ServerOpcode, opcode_catalog, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

const CATALOG_FIXTURE: &str = include_str!("fixtures/spec_010/catalog.tsv");

#[test]
fn complete_catalog_matches_independent_metadata_fixture() {
    let catalog: Vec<_> = opcode_catalog().collect();
    assert_eq!(
        CATALOG_FIXTURE.lines().next(),
        Some("# value|canonical name|C-to-S claim|S-to-C claim|evidence status|codec status")
    );
    assert_eq!(catalog.len(), NATIVE_OPCODE_COUNT);
    assert_eq!(CATALOG_FIXTURE.lines().skip(1).count(), 1_310);

    let mut runtime_entries = catalog.iter();
    let mut previous_opcode = None;
    let mut seen_values = HashSet::new();
    let mut seen_canonical_names = HashSet::new();
    for line in CATALOG_FIXTURE.lines().skip(1) {
        let fields: Vec<_> = line.split('|').collect();
        let value = u16::from_str_radix(fields[0], 16).unwrap();
        assert!(
            seen_values.insert(value),
            "duplicate fixture opcode {value:#06X}"
        );
        assert!(
            seen_canonical_names.insert(fields[1]),
            "duplicate fixture name {}",
            fields[1]
        );
        assert!(matches!(
            fields[4],
            "LayoutCandidate"
                | "CatalogOnly"
                | "ReviewedCatalogOnly"
                | "DirectionReviewRequired"
                | "CorrectionRequired"
                | "DirectionDisputed"
                | "NotApplicable"
        ));

        if matches!(value, 0x040C | 0x040E) {
            assert_eq!(fields[2], "Catalogued");
            assert_eq!(fields[3], "NotIndicated");
            assert_eq!(fields[4], "ReviewedCatalogOnly");
            assert_eq!(fields[5], "Unimplemented");
            assert_eq!(opcode_info(u32::from(value)), None);
            assert!(matches!(
                resolve_client_opcode(ClientOpcode::new(u32::from(value))),
                Err(OpcodeError::UnknownOpcode { .. })
            ));
            assert!(matches!(
                resolve_server_opcode(ServerOpcode::new(value)),
                Err(OpcodeError::UnknownOpcode { .. })
            ));
            continue;
        }

        let info = runtime_entries.next().unwrap();
        assert_eq!(info.opcode(), value);
        if let Some(previous) = previous_opcode {
            assert!(info.opcode() > previous, "runtime catalog is not sorted");
        }
        previous_opcode = Some(info.opcode());
        assert_eq!(info.canonical_name(), fields[1]);
        assert_eq!(
            format!("{:?}", info.direction().client_to_server()),
            fields[2]
        );
        assert_eq!(
            format!("{:?}", info.direction().server_to_client()),
            fields[3]
        );
        assert_eq!(format!("{:?}", info.codec_status()), fields[5]);
        assert_eq!(opcode_info(u32::from(value)), Some(*info));
    }
    assert!(runtime_entries.next().is_none());
    assert_eq!(seen_values.len(), 1_310);
    assert_eq!(seen_canonical_names.len(), 1_310);
    assert_catalog_metadata_counts(&catalog);
}

fn assert_catalog_metadata_counts(catalog: &[&OpcodeInfo]) {
    assert_eq!(fixture_evidence_count("LayoutCandidate"), 858);
    assert_eq!(fixture_evidence_count("CatalogOnly"), 83);
    assert_eq!(fixture_evidence_count("ReviewedCatalogOnly"), 290);
    assert_eq!(fixture_evidence_count("DirectionReviewRequired"), 0);
    assert_eq!(fixture_evidence_count("CorrectionRequired"), 79);
    assert_eq!(fixture_evidence_count("DirectionDisputed"), 0);
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.codec_status() == CodecStatus::Implemented)
            .count(),
        1_023
    );
    assert_eq!(
        catalog
            .iter()
            .filter(|info| info.codec_status() == CodecStatus::Unimplemented)
            .count(),
        285
    );
    for opcode in [0x040C, 0x040E] {
        assert_eq!(opcode_info(opcode), None);
    }
    for opcode in [0x040B_u16, 0x040D, 0x040F, 0x041F, 0x0421] {
        assert_eq!(
            opcode_info(u32::from(opcode)).map(OpcodeInfo::opcode),
            Some(opcode)
        );
    }
    assert!(CATALOG_FIXTURE.lines().skip(1).all(|line| {
        let fields: Vec<_> = line.split('|').collect();
        let reviewed_direction_only =
            matches!(fields.first().copied(), Some("038E" | "03AE" | "03DF"));
        fields.get(4).copied() != Some("ReviewedCatalogOnly")
            || fields.get(5).copied() == Some("Unimplemented")
            || (reviewed_direction_only && fields.get(5).copied() == Some("Implemented"))
    }));
}

#[test]
fn every_implemented_catalog_codec_resolves_for_its_catalogued_direction() {
    let available: Vec<_> = opcode_catalog()
        .filter(|info| info.codec_status() == CodecStatus::Implemented)
        .collect();
    assert_eq!(available.len(), 1_023);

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
fn spec_057_codec_directions_match_catalog_and_resolvers() {
    let rows: [(u16, PacketDirection); 22] = [
        (0x0043, PacketDirection::ServerToClient),
        (0x0045, PacketDirection::ServerToClient),
        (0x0047, PacketDirection::ServerToClient),
        (0x0049, PacketDirection::ServerToClient),
        (0x00F9, PacketDirection::ClientToServer),
        (0x00FA, PacketDirection::ServerToClient),
        (0x00FB, PacketDirection::ClientToServer),
        (0x00FC, PacketDirection::ClientToServer),
        (0x01FD, PacketDirection::ClientToServer),
        (0x020E, PacketDirection::ServerToClient),
        (0x0277, PacketDirection::ServerToClient),
        (0x02C2, PacketDirection::ServerToClient),
        (0x02C3, PacketDirection::ServerToClient),
        (0x02D2, PacketDirection::ServerToClient),
        (0x02F4, PacketDirection::ServerToClient),
        (0x02F5, PacketDirection::ServerToClient),
        (0x0329, PacketDirection::ClientToServer),
        (0x0329, PacketDirection::ServerToClient),
        (0x0403, PacketDirection::ServerToClient),
        (0x0412, PacketDirection::ServerToClient),
        (0x0424, PacketDirection::ServerToClient),
        (0x050A, PacketDirection::ServerToClient),
    ];

    for (opcode, direction) in rows {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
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
                if opcode != 0x0329 {
                    assert_eq!(
                        info.direction().server_to_client(),
                        DirectionClaim::NotIndicated,
                        "no server direction for {opcode:#06X}"
                    );
                    assert!(matches!(
                        resolve_server_opcode(ServerOpcode::new(opcode)),
                        Err(OpcodeError::WrongDirection {
                            direction: PacketDirection::ServerToClient,
                            ..
                        })
                    ));
                }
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
                if opcode != 0x0329 {
                    assert_eq!(
                        info.direction().client_to_server(),
                        DirectionClaim::NotIndicated,
                        "no client direction for {opcode:#06X}"
                    );
                    assert!(matches!(
                        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
                        Err(OpcodeError::WrongDirection {
                            direction: PacketDirection::ClientToServer,
                            ..
                        })
                    ));
                }
            }
        }
    }
}

#[test]
fn warden_message_codecs_resolve_only_for_their_catalogued_directions() {
    let client_opcode: u32 = CmsgWardenData::OPCODE;
    let server_opcode: u16 = SmsgWardenData::OPCODE;
    assert_eq!(client_opcode, 0x02E7);
    assert_eq!(server_opcode, 0x02E6);

    let client_info = opcode_info(client_opcode).unwrap();
    assert_eq!(client_info.canonical_name(), "CMSG_WARDEN_DATA");
    assert_eq!(client_info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        client_info.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(client_opcode)).unwrap(),
        client_info
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x02E7)),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ServerToClient,
            ..
        })
    ));

    let server_info = opcode_info(u32::from(server_opcode)).unwrap();
    assert_eq!(server_info.canonical_name(), "SMSG_WARDEN_DATA");
    assert_eq!(server_info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        server_info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(server_opcode)).unwrap(),
        server_info
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(server_opcode))),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ClientToServer,
            ..
        })
    ));
}

#[test]
fn spec_051_046f_resolves_as_source_backed_three_word_codec() {
    let info = opcode_info(0x046F).unwrap();
    assert_eq!(info.canonical_name(), "SMSG_QUESTUPDATE_ADD_PVP_KILL");
    assert_eq!(fixture_evidence_status(0x046F), "LayoutCandidate");
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x046F)).unwrap(),
        info
    );
}

#[test]
fn spec_053_036b_remains_catalogued_without_an_admitted_codec() {
    let info = opcode_info(0x036B).unwrap();
    assert_eq!(info.canonical_name(), "CMSG_LFG_SET_NEEDS");
    assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x036B)),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Client(raw),
            direction: PacketDirection::ClientToServer,
            ..
        }) if raw.value() == 0x036B
    ));
}

#[test]
fn spec_056_clientcache_version_resolves_as_implemented_server_codec() {
    let info = opcode_info(u32::from(SmsgClientcacheVersion::OPCODE)).unwrap();
    assert_eq!(SmsgClientcacheVersion::OPCODE, 0x04AB);
    assert_eq!(info.canonical_name(), "SMSG_CLIENTCACHE_VERSION");
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x04AB)).unwrap(),
        info
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x04AB)),
        Err(OpcodeError::WrongDirection { .. })
    ));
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
fn unresolved_message_directions_remain_distinct() {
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

    let pending_request = resolve_client_opcode(ClientOpcode::new(0x0447))
        .expect("native evidence admits the empty client request");
    assert_eq!(pending_request.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        pending_request.direction().server_to_client(),
        DirectionClaim::NotIndicated
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x0447)),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ServerToClient,
            ..
        })
    ));

    let notes_claim = opcode_info(0x045F).unwrap();
    assert_eq!(
        notes_claim.direction().client_to_server(),
        DirectionClaim::Unresolved
    );
    assert_eq!(
        notes_claim.direction().server_to_client(),
        DirectionClaim::Unresolved
    );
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
fn msg_directions_and_one_sided_claims_remain_explicit() {
    for opcode in [0x02D6_u16, 0x02E0, 0x02E9] {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued
        );
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).unwrap(),
            info
        );
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
            info
        );
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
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
fn spec_067_umsg_rows_have_reviewed_catalog_only_fixture_status() {
    for (opcode, canonical_name) in [
        (0x0080, "UMSG_UPDATE_GROUP_MEMBERS"),
        (0x0094, "UMSG_UPDATE_GUILD"),
        (0x02C0, "UMSG_DELETE_GUILD_CHARTER"),
        (0x04FE, "UMSG_UPDATE_GROUP_INFO"),
    ] {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.canonical_name(), canonical_name);
        assert_eq!(fixture_evidence_status(opcode), "ReviewedCatalogOnly");
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Unresolved
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Unresolved
        );
    }
}

#[test]
fn spec_063_gm_administration_rows_have_reviewed_catalog_only_fixture_status() {
    let rows = [
        (0x01E6, "CMSG_GM_INVIS"),
        (0x01E8, "MSG_GM_BIND_OTHER"),
        (0x01E9, "MSG_GM_SUMMON"),
        (0x01EF, "MSG_GM_SHOWLABEL"),
        (0x01F9, "CMSG_GM_SET_SECURITY_GROUP"),
        (0x01FA, "CMSG_GM_NUKE"),
        (0x020F, "CMSG_GM_TEACH"),
        (0x0210, "CMSG_GM_CREATE_ITEM_TARGET"),
        (0x0226, "CMSG_GM_VISION"),
        (0x0228, "CMSG_GM_SILENCE"),
        (0x0229, "CMSG_GM_REVEALTO"),
        (0x022A, "CMSG_GM_RESURRECT"),
        (0x022B, "CMSG_GM_SUMMONMOB"),
        (0x022C, "CMSG_GM_MOVECORPSE"),
        (0x022D, "CMSG_GM_FREEZE"),
        (0x022E, "CMSG_GM_UBERINVIS"),
        (0x022F, "CMSG_GM_REQUEST_PLAYER_INFO"),
        (0x0230, "SMSG_GM_PLAYER_INFO"),
        (0x026E, "MSG_GM_ACCOUNT_ONLINE"),
        (0x02AD, "MSG_DEV_SHOWLABEL"),
        (0x02E5, "CMSG_GM_UNTEACH"),
        (0x030F, "CMSG_GM_NUKE_ACCOUNT"),
        (0x0310, "MSG_GM_DESTROY_CORPSE"),
        (0x0311, "CMSG_GM_DESTROY_ONLINE_CORPSE"),
        (0x033C, "MSG_GM_RESETINSTANCELIMIT"),
        (0x03B4, "MSG_GM_GEARRATING"),
        (0x03CB, "CMSG_GM_UNSQUELCH"),
        (0x03FA, "CMSG_GM_CHARACTER_RESTORE"),
        (0x03FB, "CMSG_GM_CHARACTER_SAVE"),
        (0x040F, "MSG_GM_CHANGE_ARENA_RATING"),
        (0x04C4, "CMSG_GM_GRANT_ACHIEVEMENT"),
        (0x04C6, "CMSG_GM_SET_CRITERIA_FOR_PLAYER"),
        (0x0507, "CMSG_GM_NUKE_CHARACTER"),
    ];

    for (opcode, canonical_name) in rows {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.canonical_name(), canonical_name, "{opcode:#06X}");
        assert_eq!(fixture_evidence_status(opcode), "ReviewedCatalogOnly");
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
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

    let reviewed_catalog_only = opcode_info(0x0003).unwrap();
    assert_eq!(fixture_evidence_status(0x0003), "ReviewedCatalogOnly");
    assert_eq!(
        reviewed_catalog_only.codec_status(),
        CodecStatus::Unimplemented
    );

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
        .filter(|line| line.split('|').nth(4) == Some(status))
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
        .and_then(|line| line.split('|').nth(4))
        .unwrap()
}
