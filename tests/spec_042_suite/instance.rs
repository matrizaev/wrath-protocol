use super::support::{
    ClientOpcode, CmsgLfdPartyLockInfoRequest, CmsgRequestRaidInfo, CmsgResetInstances,
    CodecStatus, GroupError, Guid, ReadError, ServerOpcode, SmsgInstanceDifficulty,
    SmsgInstanceReset, SmsgInstanceResetFailed, SmsgInstanceSaveCreated, SmsgSetPhaseShift,
    SmsgUpdateInstanceEncounterUnit, SmsgUpdateInstanceOwnership, fixture, resolve_client_opcode,
    resolve_server_opcode,
};

#[test]
fn reset_instances_is_native_empty_client_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/reset-instances-empty.hex"
    ));
    let message = CmsgResetInstances;

    assert_eq!(CmsgResetInstances::OPCODE, 0x031D);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgResetInstances::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgResetInstances::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgResetInstances::decode_body(&[0x00]),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn lfd_party_lock_info_request_is_native_empty_client_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/lfd-party-lock-info-request-empty.hex"
    ));
    let message = CmsgLfdPartyLockInfoRequest;

    assert_eq!(CmsgLfdPartyLockInfoRequest::OPCODE, 0x0371);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgLfdPartyLockInfoRequest::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        CmsgLfdPartyLockInfoRequest::decode_body(&bytes).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgLfdPartyLockInfoRequest::decode_body(&[0x00]),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn request_raid_info_is_native_empty_client_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/request-raid-info-empty.hex"
    ));
    let message = CmsgRequestRaidInfo;

    assert_eq!(CmsgRequestRaidInfo::OPCODE, 0x02CD);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgRequestRaidInfo::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgRequestRaidInfo::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgRequestRaidInfo::decode_body(&[0x00]),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn instance_reset_failed_preserves_raw_reason_and_map_words() {
    let cases = [
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-reset-failed-zero-words.hex"
            )),
            SmsgInstanceResetFailed {
                reason: 0,
                map_id: 0,
            },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-reset-failed-raw-max.hex"
            )),
            SmsgInstanceResetFailed {
                reason: u32::MAX,
                map_id: u32::MAX,
            },
        ),
    ];

    assert_eq!(SmsgInstanceResetFailed::OPCODE, 0x031F);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgInstanceResetFailed::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, message) in cases {
        let decoded = SmsgInstanceResetFailed::decode_body(&bytes).unwrap();
        assert_eq!(decoded, message);
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), bytes);
        for end in 0..bytes.len() {
            assert!(SmsgInstanceResetFailed::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0xEE);
        assert!(SmsgInstanceResetFailed::decode_body(&trailing).is_err());
    }
}

#[test]
fn instance_reset_preserves_raw_map_word() {
    let cases = [
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-reset-map-zero.hex"
            )),
            0,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-reset-map-max.hex"
            )),
            u32::MAX,
        ),
    ];

    assert_eq!(SmsgInstanceReset::OPCODE, 0x031E);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgInstanceReset::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, map_id) in cases {
        let message = SmsgInstanceReset { map_id };
        let decoded = SmsgInstanceReset::decode_body(&bytes).unwrap();
        assert_eq!(decoded, message);
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), bytes);
        for end in 0..bytes.len() {
            assert!(SmsgInstanceReset::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0xEE);
        assert!(SmsgInstanceReset::decode_body(&trailing).is_err());
    }
}

#[test]
fn instance_encounter_frames_match_native_conditional_reads() {
    let cases = [
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-0-engage.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::Engage {
                guid: Guid::new(0x0102_0304_0506_0708),
                parameter: 0xA0,
            },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-1-disengage-native.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::Disengage { parameter: 0xA1 },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-2-priority-native.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::UpdatePriority {
                first: 0xA2,
                second: 0xB2,
            },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-3-add-timer.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::AddTimer { parameter: 0xA3 },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-4-enable-objective.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::EnableObjective { parameter: 0xA4 },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-5-update-objective.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::UpdateObjective {
                first: 0xA5,
                second: 0xB5,
            },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-6-disable-objective.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::DisableObjective { parameter: 0xA6 },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/encounter-frame-7-refresh-empty.hex"
            )),
            SmsgUpdateInstanceEncounterUnit::RefreshFrames,
        ),
    ];

    assert_eq!(SmsgUpdateInstanceEncounterUnit::OPCODE, 0x0214);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgUpdateInstanceEncounterUnit::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, expected) in cases {
        assert_eq!(
            SmsgUpdateInstanceEncounterUnit::decode_body(&bytes).unwrap(),
            expected
        );
        assert_eq!(
            expected.frame(),
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        );
        assert_eq!(expected.encoded_body_len(), bytes.len());
        assert_eq!(expected.encode_body().unwrap(), bytes);
        for end in 0..bytes.len() {
            assert!(SmsgUpdateInstanceEncounterUnit::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0xEE);
        assert!(matches!(
            SmsgUpdateInstanceEncounterUnit::decode_body(&trailing),
            Err(GroupError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn instance_encounter_preserves_guid_and_rejects_unknown_selector() {
    let noncanonical_guid = fixture("00 00 00 00 01 00 A0");
    let expected = SmsgUpdateInstanceEncounterUnit::Engage {
        guid: Guid::new(0),
        parameter: 0xA0,
    };
    assert_eq!(
        SmsgUpdateInstanceEncounterUnit::decode_body(&noncanonical_guid).unwrap(),
        expected
    );
    assert_eq!(
        expected.encode_body().unwrap(),
        fixture("00 00 00 00 00 A0")
    );
    assert!(matches!(
        SmsgUpdateInstanceEncounterUnit::decode_body(&fixture("08 00 00 00")),
        Err(GroupError::UnsupportedEncounterFrame { value: 8 })
    ));
}

#[test]
fn instance_save_created_preserves_native_raw_u32() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/instance-save-created-raw-u32.hex"
    ));
    let message = SmsgInstanceSaveCreated { value: 0xA1B2_C3D4 };

    assert_eq!(SmsgInstanceSaveCreated::OPCODE, 0x02CB);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgInstanceSaveCreated::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgInstanceSaveCreated::decode_body(&bytes).unwrap();
    assert_eq!(decoded, message);
    assert_eq!(decoded.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgInstanceSaveCreated::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgInstanceSaveCreated::decode_body(&trailing).is_err());
}

#[test]
fn set_phase_shift_preserves_native_raw_u32() {
    let bytes = fixture(include_str!("../fixtures/spec_042/phase-shift-raw-u32.hex"));
    let message = SmsgSetPhaseShift {
        new_phase: 0xA1B2_C3D4,
    };

    assert_eq!(SmsgSetPhaseShift::OPCODE, 0x047C);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgSetPhaseShift::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgSetPhaseShift::decode_body(&bytes).unwrap();
    assert_eq!(decoded, message);
    assert_eq!(decoded.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgSetPhaseShift::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgSetPhaseShift::decode_body(&trailing).is_err());
}

#[test]
fn instance_difficulty_preserves_raw_u32_words() {
    let cases = [
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-difficulty-native-words.hex"
            )),
            SmsgInstanceDifficulty {
                difficulty: 4,
                dynamic_difficulty: 1,
            },
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-difficulty-raw-max.hex"
            )),
            SmsgInstanceDifficulty {
                difficulty: u32::MAX,
                dynamic_difficulty: u32::MAX,
            },
        ),
    ];

    assert_eq!(SmsgInstanceDifficulty::OPCODE, 0x033B);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgInstanceDifficulty::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, message) in cases {
        let decoded = SmsgInstanceDifficulty::decode_body(&bytes).unwrap();
        assert_eq!(decoded, message);
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), bytes);
        for end in 0..bytes.len() {
            assert!(SmsgInstanceDifficulty::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0xEE);
        assert!(SmsgInstanceDifficulty::decode_body(&trailing).is_err());
    }
}

#[test]
fn instance_ownership_preserves_raw_bool32_word() {
    let cases = [
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-ownership-false.hex"
            )),
            0,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-ownership-true.hex"
            )),
            1,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-ownership-raw-u32.hex"
            )),
            0x98BA_DCFE,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_042/instance-ownership-raw-max.hex"
            )),
            u32::MAX,
        ),
    ];

    assert_eq!(SmsgUpdateInstanceOwnership::OPCODE, 0x032B);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgUpdateInstanceOwnership::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, raw_state) in cases {
        let message = SmsgUpdateInstanceOwnership {
            player_is_saved_to_a_raid: raw_state,
        };
        let decoded = SmsgUpdateInstanceOwnership::decode_body(&bytes).unwrap();
        assert_eq!(decoded, message);
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), bytes);
        for end in 0..bytes.len() {
            assert!(SmsgUpdateInstanceOwnership::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0xEE);
        assert!(SmsgUpdateInstanceOwnership::decode_body(&trailing).is_err());
    }
}
