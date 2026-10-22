use super::support::{
    ClientOpcode, CmsgRaidReadyCheck, CmsgRaidReadyCheckFinished, CmsgRaidTargetUpdate,
    CmsgSetRaidDifficulty, CmsgSetSavedInstanceExtend, CodecStatus, GroupError, Guid,
    RaidTargetEntry, RaidTargetIndex, ReadError, ServerOpcode, SmsgRaidGroupOnly,
    SmsgRaidReadyCheck, SmsgRaidReadyCheckConfirm, SmsgRaidReadyCheckFinished,
    SmsgRaidTargetUpdate, SmsgSetRaidDifficulty, fixture, resolve_client_opcode,
    resolve_server_opcode,
};

#[test]
fn raid_ready_check_finished_has_native_empty_client_body() {
    let client = fixture(include_str!(
        "../fixtures/spec_042/ready-check-finished-client-empty.hex"
    ));

    assert_eq!(CmsgRaidReadyCheckFinished::OPCODE, 0x03C6);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgRaidReadyCheckFinished::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        CmsgRaidReadyCheckFinished::decode_body(&client).unwrap(),
        CmsgRaidReadyCheckFinished
    );
    assert_eq!(CmsgRaidReadyCheckFinished.encoded_body_len(), client.len());
    assert_eq!(CmsgRaidReadyCheckFinished.encode_body().unwrap(), client);
    assert!(CmsgRaidReadyCheckFinished::decode_body(&[0]).is_err());
}

#[test]
fn raid_ready_check_finished_uses_approved_azerothcore_empty_server_body() {
    let server = fixture(include_str!(
        "../fixtures/spec_042/ready-check-finished-server-empty.hex"
    ));

    assert_eq!(SmsgRaidReadyCheckFinished::OPCODE, 0x03C6);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRaidReadyCheckFinished::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        SmsgRaidReadyCheckFinished::decode_body(&server).unwrap(),
        SmsgRaidReadyCheckFinished
    );
    assert_eq!(SmsgRaidReadyCheckFinished.encoded_body_len(), server.len());
    assert_eq!(SmsgRaidReadyCheckFinished.encode_body().unwrap(), server);
    assert!(SmsgRaidReadyCheckFinished::decode_body(&[0]).is_err());
}

#[test]
fn raid_ready_check_confirm_preserves_optional_raw_server_state() {
    let guid = fixture(include_str!(
        "../fixtures/spec_042/ready-check-confirm-guid.hex"
    ));
    let state = fixture(include_str!(
        "../fixtures/spec_042/ready-check-confirm-state-raw.hex"
    ));

    assert_eq!(SmsgRaidReadyCheckConfirm::OPCODE, 0x03AE);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRaidReadyCheckConfirm::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let without_state = SmsgRaidReadyCheckConfirm {
        player: Guid::new(0x1122_3344_5566_7788),
        state: None,
    };
    let with_state = SmsgRaidReadyCheckConfirm {
        state: Some(0xFF),
        ..without_state
    };
    assert_eq!(
        SmsgRaidReadyCheckConfirm::decode_body(&guid).unwrap(),
        without_state
    );
    assert_eq!(without_state.encoded_body_len(), guid.len());
    assert_eq!(without_state.encode_body().unwrap(), guid);
    assert_eq!(
        SmsgRaidReadyCheckConfirm::decode_body(&state).unwrap(),
        with_state
    );
    assert_eq!(with_state.encoded_body_len(), state.len());
    assert_eq!(with_state.encode_body().unwrap(), state);
    for end in 0..guid.len() {
        assert!(SmsgRaidReadyCheckConfirm::decode_body(&guid[..end]).is_err());
    }
    for end in 0..guid.len() {
        assert!(SmsgRaidReadyCheckConfirm::decode_body(&state[..end]).is_err());
    }
    let mut trailing = state;
    trailing.push(0xEE);
    assert!(SmsgRaidReadyCheckConfirm::decode_body(&trailing).is_err());
}

#[test]
fn raid_ready_check_has_empty_client_request_and_full_guid_server_body() {
    let request = fixture(include_str!(
        "../fixtures/spec_042/raid-ready-check-request-empty.hex"
    ));
    let answer = fixture(include_str!(
        "../fixtures/spec_042/raid-ready-check-answer-raw.hex"
    ));
    let initiator = fixture(include_str!(
        "../fixtures/spec_042/raid-ready-check-initiator.hex"
    ));
    let initiator_state = fixture(include_str!(
        "../fixtures/spec_042/raid-ready-check-initiator-state.hex"
    ));
    assert_eq!(CmsgRaidReadyCheck::OPCODE, 0x0322);
    assert_eq!(SmsgRaidReadyCheck::OPCODE, 0x0322);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgRaidReadyCheck::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRaidReadyCheck::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        CmsgRaidReadyCheck::decode_body(&request).unwrap(),
        CmsgRaidReadyCheck::Request
    );
    assert_eq!(
        CmsgRaidReadyCheck::Request.encoded_body_len(),
        request.len()
    );
    assert_eq!(CmsgRaidReadyCheck::Request.encode_body().unwrap(), request);
    let answer_message = CmsgRaidReadyCheck::Answer { state: 0xFF };
    assert_eq!(
        CmsgRaidReadyCheck::decode_body(&answer).unwrap(),
        answer_message
    );
    assert_eq!(answer_message.encoded_body_len(), answer.len());
    assert_eq!(answer_message.encode_body().unwrap(), answer);
    assert!(CmsgRaidReadyCheck::decode_body(&[0, 1]).is_err());

    let message = SmsgRaidReadyCheck {
        initiator: Guid::new(0x1122_3344_5566_7788),
    };
    assert_eq!(
        SmsgRaidReadyCheck::decode_body(&initiator).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len(), initiator.len());
    assert_eq!(message.encode_body().unwrap(), initiator);
    assert!(matches!(
        SmsgRaidReadyCheck::decode_body(&initiator_state),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
    for end in 0..initiator.len() {
        assert!(SmsgRaidReadyCheck::decode_body(&initiator[..end]).is_err());
    }
    for end in 0..initiator_state.len() {
        if end == initiator.len() {
            assert_eq!(
                SmsgRaidReadyCheck::decode_body(&initiator_state[..end]).unwrap(),
                message
            );
        } else {
            assert!(SmsgRaidReadyCheck::decode_body(&initiator_state[..end]).is_err());
        }
    }
}

#[test]
fn raid_target_set_excludes_request_sentinel_and_matches_native_bytes() {
    let request = fixture(include_str!(
        "../fixtures/spec_042/raid-target-request-icons.hex"
    ));
    let set = fixture(include_str!("../fixtures/spec_042/raid-target-set.hex"));
    let raw_index = fixture(include_str!(
        "../fixtures/spec_042/raid-target-set-raw-index.hex"
    ));

    assert_eq!(CmsgRaidTargetUpdate::OPCODE, 0x0321);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgRaidTargetUpdate::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        CmsgRaidTargetUpdate::decode_body(&request).unwrap(),
        CmsgRaidTargetUpdate::RequestIcons
    );
    assert_eq!(CmsgRaidTargetUpdate::RequestIcons.encoded_body_len(), 1);
    assert_eq!(
        CmsgRaidTargetUpdate::RequestIcons.encode_body().unwrap(),
        request
    );

    for (bytes, target_index, target) in [
        (&set, 3, Guid::new(0x1122_3344_5566_7788)),
        (&raw_index, 0xFE, Guid::new(0x0102_0304_0506_0708)),
    ] {
        let message = CmsgRaidTargetUpdate::Set {
            target_index: RaidTargetIndex::try_from(target_index).unwrap(),
            target,
        };
        assert_eq!(CmsgRaidTargetUpdate::decode_body(bytes).unwrap(), message);
        assert_eq!(message.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), *bytes);
        for end in 0..bytes.len() {
            assert!(CmsgRaidTargetUpdate::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(CmsgRaidTargetUpdate::decode_body(&trailing).is_err());
    }
    assert_eq!(RaidTargetIndex::try_from(0).unwrap().get(), 0);
    assert_eq!(RaidTargetIndex::try_from(0xFE).unwrap().get(), 0xFE);
    assert!(matches!(
        RaidTargetIndex::try_from(u8::MAX),
        Err(GroupError::InvalidRaidTargetIndex { value: u8::MAX })
    ));
    let mut trailing_request = request;
    trailing_request.push(0);
    assert!(CmsgRaidTargetUpdate::decode_body(&trailing_request).is_err());
}

#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test helper validates checked-in fixtures and their complete prefixes"
)]
fn assert_raid_target_server_body(bytes: &[u8], message: &SmsgRaidTargetUpdate) {
    assert_eq!(SmsgRaidTargetUpdate::decode_body(bytes).unwrap(), *message);
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    let entry_start = match message {
        SmsgRaidTargetUpdate::Full { .. } => 1_usize,
        SmsgRaidTargetUpdate::Partial { .. } => 9_usize,
    };
    for end in 0..bytes.len() {
        let complete_boundary = end
            .checked_sub(entry_start)
            .is_some_and(|prefix_len| prefix_len.is_multiple_of(9));
        assert_eq!(
            SmsgRaidTargetUpdate::decode_body(&bytes[..end]).is_ok(),
            complete_boundary,
            "prefix length {end}"
        );
    }
}

#[test]
fn raid_target_server_full_bodies_preserve_repeated_entries() {
    let full_empty = fixture(include_str!(
        "../fixtures/spec_042/raid-target-server-full-empty.hex"
    ));
    let full_multiple = fixture(include_str!(
        "../fixtures/spec_042/raid-target-server-full-multiple.hex"
    ));
    let full_eight = fixture(include_str!(
        "../fixtures/spec_042/raid-target-server-full-eight.hex"
    ));
    let multiple_entries = vec![
        RaidTargetEntry {
            index: 0xFE,
            target: Guid::new(0x0102_0304_0506_0708),
        },
        RaidTargetEntry {
            index: 0xFF,
            target: Guid::new(0x1122_3344_5566_7788),
        },
    ];
    let eight_entries = (0_u8..8)
        .zip(1_u64..=8)
        .map(|(index, target)| RaidTargetEntry {
            index,
            target: Guid::new(target),
        })
        .collect::<Vec<_>>();

    assert_eq!(SmsgRaidTargetUpdate::OPCODE, 0x0321);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRaidTargetUpdate::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_raid_target_server_body(
        &full_empty,
        &SmsgRaidTargetUpdate::Full {
            marker: std::num::NonZeroU8::new(1).unwrap(),
            entries: Vec::new(),
        },
    );
    assert_raid_target_server_body(
        &full_multiple,
        &SmsgRaidTargetUpdate::Full {
            marker: std::num::NonZeroU8::new(0xFE).unwrap(),
            entries: multiple_entries,
        },
    );
    assert_raid_target_server_body(
        &full_eight,
        &SmsgRaidTargetUpdate::Full {
            marker: std::num::NonZeroU8::new(1).unwrap(),
            entries: eight_entries,
        },
    );
}

#[test]
fn raid_target_server_partial_bodies_preserve_repeated_entries() {
    let partial = fixture(include_str!(
        "../fixtures/spec_042/raid-target-server-partial.hex"
    ));
    let partial_multiple = fixture(include_str!(
        "../fixtures/spec_042/raid-target-server-partial-multiple.hex"
    ));

    assert_raid_target_server_body(
        &partial,
        &SmsgRaidTargetUpdate::Partial {
            setter: Guid::new(0x0102_0304_0506_0708),
            entries: vec![RaidTargetEntry {
                index: 2,
                target: Guid::new(0x1122_3344_5566_7788),
            }],
        },
    );
    assert_raid_target_server_body(
        &partial_multiple,
        &SmsgRaidTargetUpdate::Partial {
            setter: Guid::new(0x0102_0304_0506_0708),
            entries: vec![
                RaidTargetEntry {
                    index: 0,
                    target: Guid::new(1),
                },
                RaidTargetEntry {
                    index: 1,
                    target: Guid::new(2),
                },
            ],
        },
    );
    assert!(matches!(
        SmsgRaidTargetUpdate::decode_body(&[1, 0xAA]),
        Err(GroupError::Read(ReadError::Truncated {
            offset: 1,
            needed: 9,
            remaining: 1,
        }))
    ));
}

#[test]
fn raid_target_server_partial_setter_only_is_valid_zero_entry_boundary() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/raid-target-server-partial-empty.hex"
    ));
    let message = SmsgRaidTargetUpdate::Partial {
        setter: Guid::new(0x0102_0304_0506_0708),
        entries: Vec::new(),
    };

    assert_raid_target_server_body(&bytes, &message);
}

#[test]
fn raid_group_only_preserves_raw_words_and_native_reason_four() {
    let no_homebind = fixture(include_str!(
        "../fixtures/spec_042/raid-group-only-no-homebind.hex"
    ));
    let homebind = fixture(include_str!(
        "../fixtures/spec_042/raid-group-only-homebind-reason-1.hex"
    ));
    let reason_four = fixture(include_str!(
        "../fixtures/spec_042/raid-group-only-reason-4.hex"
    ));

    assert_eq!(SmsgRaidGroupOnly::OPCODE, 0x0286);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRaidGroupOnly::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, message) in [
        (
            &no_homebind,
            SmsgRaidGroupOnly {
                homebind_timer: 0,
                reason: 0,
            },
        ),
        (
            &homebind,
            SmsgRaidGroupOnly {
                homebind_timer: 60_000,
                reason: 1,
            },
        ),
        (
            &reason_four,
            SmsgRaidGroupOnly {
                homebind_timer: 0,
                reason: 4,
            },
        ),
    ] {
        assert_eq!(SmsgRaidGroupOnly::decode_body(bytes).unwrap(), message);
        assert_eq!(message.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), *bytes);
        for end in 0..bytes.len() {
            assert!(SmsgRaidGroupOnly::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(SmsgRaidGroupOnly::decode_body(&trailing).is_err());
    }
}

#[test]
fn saved_instance_extend_preserves_raw_words_and_toggle_byte() {
    let true_bytes = fixture(include_str!(
        "../fixtures/spec_042/saved-instance-extend-true.hex"
    ));
    let false_bytes = fixture(include_str!(
        "../fixtures/spec_042/saved-instance-extend-false.hex"
    ));
    let unknown_bytes = fixture(include_str!(
        "../fixtures/spec_042/saved-instance-extend-raw-ff.hex"
    ));

    assert_eq!(CmsgSetSavedInstanceExtend::OPCODE, 0x0292);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgSetSavedInstanceExtend::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, toggle_extend) in [(&true_bytes, 1), (&false_bytes, 0), (&unknown_bytes, 0xFF)] {
        let message = CmsgSetSavedInstanceExtend {
            map_id: 0x1122_3344,
            difficulty: 0x5566_7788,
            toggle_extend,
        };
        assert_eq!(
            CmsgSetSavedInstanceExtend::decode_body(bytes).unwrap(),
            message
        );
        assert_eq!(message.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), *bytes);
        for end in 0..bytes.len() {
            assert!(CmsgSetSavedInstanceExtend::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(CmsgSetSavedInstanceExtend::decode_body(&trailing).is_err());
    }
}

#[test]
fn raid_difficulty_preserves_raw_words_in_both_directions() {
    let client_bytes = fixture(include_str!(
        "../fixtures/spec_042/raid-difficulty-client-raw.hex"
    ));
    let client = CmsgSetRaidDifficulty {
        difficulty: 0xA1B2_C3D4,
    };
    assert_eq!(CmsgSetRaidDifficulty::OPCODE, 0x04EB);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgSetRaidDifficulty::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let client_decoded = CmsgSetRaidDifficulty::decode_body(&client_bytes).unwrap();
    assert_eq!(client_decoded, client);
    assert_eq!(client_decoded.encoded_body_len(), client_bytes.len());
    assert_eq!(client.encode_body().unwrap(), client_bytes);
    for end in 0..client_bytes.len() {
        assert!(CmsgSetRaidDifficulty::decode_body(&client_bytes[..end]).is_err());
    }
    let mut client_trailing = client_bytes;
    client_trailing.push(0xEE);
    assert!(CmsgSetRaidDifficulty::decode_body(&client_trailing).is_err());

    let server_bytes = fixture(include_str!(
        "../fixtures/spec_042/raid-difficulty-server-raw-words.hex"
    ));
    let server = SmsgSetRaidDifficulty {
        difficulty: 4,
        unknown: 1,
        in_group: u32::MAX,
    };
    assert_eq!(SmsgSetRaidDifficulty::OPCODE, 0x04EB);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgSetRaidDifficulty::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let server_decoded = SmsgSetRaidDifficulty::decode_body(&server_bytes).unwrap();
    assert_eq!(server_decoded, server);
    assert_eq!(server_decoded.encoded_body_len(), server_bytes.len());
    assert_eq!(server.encode_body().unwrap(), server_bytes);
    for end in 0..server_bytes.len() {
        assert!(SmsgSetRaidDifficulty::decode_body(&server_bytes[..end]).is_err());
    }
    let mut server_trailing = server_bytes;
    server_trailing.push(0xEE);
    assert!(SmsgSetRaidDifficulty::decode_body(&server_trailing).is_err());
}
