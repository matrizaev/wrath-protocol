use super::support::{
    ClientOpcode, CmsgGroupAccept, CmsgGroupAssistantLeader, CmsgGroupChangeSubGroup,
    CmsgGroupDecline, CmsgGroupDisband, CmsgGroupInvite, CmsgGroupRaidConvert, CmsgGroupSetLeader,
    CmsgGroupSwapSubGroup, CmsgGroupUninviteGuid, CmsgInstanceLockResponse, CmsgLootMethod,
    CmsgRequestPartyMemberStats, CodecStatus, GroupError, Guid, OpcodeError, ReadError,
    ServerOpcode, SmsgGroupCancel, SmsgGroupDecline, SmsgGroupInvite, SmsgGroupSetLeader,
    SmsgRealGroupUpdate, WireCString, fixture, resolve_client_opcode, resolve_server_opcode,
};

#[test]
fn group_accept_roles_literal_matches_native_u32_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-accept-roles-u32.hex"
    ));
    let expected = CmsgGroupAccept { roles: 0xA1B2_C3D4 };

    assert_eq!(CmsgGroupAccept::OPCODE, 0x0072);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupAccept::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgGroupAccept::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(matches!(
            CmsgGroupAccept::decode_body(&bytes[..end]),
            Err(GroupError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        CmsgGroupAccept::decode_body(&trailing),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn group_invite_name_and_raw_word_match_native_body_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-invite-name-flags.hex"
    ));
    let expected = CmsgGroupInvite {
        name: WireCString::try_from_bytes(b"Aerin").unwrap(),
        unknown1: 0xA1B2_C3D4,
    };

    assert_eq!(CmsgGroupInvite::OPCODE, 0x006E);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupInvite::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = CmsgGroupInvite::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgGroupInvite::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgGroupInvite::decode_body(&trailing).is_err());
}

#[test]
fn server_group_invite_counted_layout_matches_zero_and_multiple_fixtures() {
    let zero_bytes = fixture(include_str!(
        "../fixtures/spec_042/group-invite-response-zero.hex"
    ));
    let zero = SmsgGroupInvite::try_new(
        0,
        WireCString::try_from_bytes(b"Lys").unwrap(),
        0x1122_3344,
        Vec::new(),
        0x5566_7788,
    )
    .unwrap();
    assert_eq!(SmsgGroupInvite::OPCODE, 0x006F);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgGroupInvite::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let zero_decoded = SmsgGroupInvite::decode_body(&zero_bytes).unwrap();
    assert_eq!(zero_decoded, zero);
    for end in 0..zero_bytes.len() {
        assert!(SmsgGroupInvite::decode_body(&zero_bytes[..end]).is_err());
    }
    assert_eq!(zero_decoded.encoded_body_len().unwrap(), zero_bytes.len());
    assert_eq!(zero.encode_body().unwrap(), zero_bytes);
    let mut zero_trailing = zero_bytes;
    zero_trailing.push(0xEE);
    assert!(SmsgGroupInvite::decode_body(&zero_trailing).is_err());

    let multiple_bytes = fixture(include_str!(
        "../fixtures/spec_042/group-invite-response-multiple.hex"
    ));
    let multiple = SmsgGroupInvite::try_new(
        0xA5,
        WireCString::try_from_bytes(&[0x80]).unwrap(),
        0x1234_5678,
        vec![0xDEAD_BEEF, 0xA1B2_C3D4],
        0x0403_0201,
    )
    .unwrap();
    let multiple_decoded = SmsgGroupInvite::decode_body(&multiple_bytes).unwrap();
    assert_eq!(multiple_decoded, multiple);
    assert_eq!(multiple_decoded.dungeons(), &[0xDEAD_BEEF, 0xA1B2_C3D4]);
    assert_eq!(
        multiple_decoded.encoded_body_len().unwrap(),
        multiple_bytes.len()
    );
    assert_eq!(multiple.encode_body().unwrap(), multiple_bytes);
    for end in 0..multiple_bytes.len() {
        assert!(SmsgGroupInvite::decode_body(&multiple_bytes[..end]).is_err());
    }
    let mut trailing = multiple_bytes;
    trailing.push(0xEE);
    assert!(SmsgGroupInvite::decode_body(&trailing).is_err());
}

#[test]
fn server_group_invite_count_checks_wire_max_before_list_read() {
    let maximum = SmsgGroupInvite::try_new(
        1,
        WireCString::try_from_bytes(b"X").unwrap(),
        0,
        vec![0xA1B2_C3D4; usize::from(u8::MAX)],
        0,
    )
    .unwrap();
    let encoded = maximum.encode_body().unwrap();
    let decoded = SmsgGroupInvite::decode_body(&encoded).unwrap();
    assert_eq!(decoded.dungeons().len(), usize::from(u8::MAX));
    assert_eq!(decoded, maximum);

    assert!(matches!(
        SmsgGroupInvite::try_new(
            1,
            WireCString::try_from_bytes(b"X").unwrap(),
            0,
            vec![0; 256],
            0,
        ),
        Err(GroupError::InvalidDungeonCount {
            actual: 256,
            maximum: u8::MAX
        })
    ));
    assert!(matches!(
        SmsgGroupInvite::decode_body(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF]),
        Err(GroupError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn group_decline_request_is_empty_and_rejects_suffix() {
    let bytes = fixture(include_str!("../fixtures/spec_042/group-decline-empty.hex"));
    let message = CmsgGroupDecline;

    assert_eq!(CmsgGroupDecline::OPCODE, 0x0073);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupDecline::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgGroupDecline::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), 0);
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgGroupDecline::decode_body(&[0x00]),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn group_cancel_raw_name_literal_preserves_bytes_and_exact_boundary() {
    let bytes = fixture(include_str!("../fixtures/spec_042/group-cancel-name.hex"));
    let expected = SmsgGroupCancel {
        name: WireCString::try_from_bytes(&[0x80, 0x42]).unwrap(),
    };

    assert_eq!(SmsgGroupCancel::OPCODE, 0x0071);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgGroupCancel::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgGroupCancel::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGroupCancel::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgGroupCancel::decode_body(&trailing).is_err());
}

#[test]
fn group_decline_server_name_literal_matches_native_c_string_body() {
    let bytes = fixture(include_str!("../fixtures/spec_042/group-decline-name.hex"));
    let expected = SmsgGroupDecline {
        name: WireCString::try_from_bytes(b"Lys").unwrap(),
    };

    assert_eq!(SmsgGroupDecline::OPCODE, 0x0074);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgGroupDecline::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgGroupDecline::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGroupDecline::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgGroupDecline::decode_body(&trailing).is_err());
}

#[test]
fn group_uninvite_guid_uses_full_guid_and_raw_name() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-uninvite-guid-name.hex"
    ));
    let message = CmsgGroupUninviteGuid {
        target: Guid::new(0x0102_0304_0506_0708),
        name: WireCString::try_from_bytes(b"Alice").unwrap(),
    };

    assert_eq!(CmsgGroupUninviteGuid::OPCODE, 0x0076);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupUninviteGuid::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgGroupUninviteGuid::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgGroupUninviteGuid::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgGroupUninviteGuid::decode_body(&trailing).is_err());
    assert!(CmsgGroupUninviteGuid::decode_body(&[8, 7, 6, 5, 4, 3, 2, 1, 0,]).is_ok());
}

#[test]
fn group_cancel_and_legacy_uninvite_remain_catalog_only() {
    for opcode in [0x0070, 0x0075] {
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(opcode)),
            Err(OpcodeError::KnownUnimplemented { .. })
        ));
    }
}

#[test]
fn instance_lock_response_preserves_raw_accept_byte() {
    let accept = fixture(include_str!(
        "../fixtures/spec_042/instance-lock-accept.hex"
    ));
    let decline = fixture(include_str!(
        "../fixtures/spec_042/instance-lock-decline.hex"
    ));
    let unknown = fixture(include_str!(
        "../fixtures/spec_042/instance-lock-raw-ff.hex"
    ));

    assert_eq!(CmsgInstanceLockResponse::OPCODE, 0x013F);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgInstanceLockResponse::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, accept) in [(&accept, 1), (&decline, 0), (&unknown, 0xFF)] {
        let message = CmsgInstanceLockResponse { accept };
        assert_eq!(
            CmsgInstanceLockResponse::decode_body(bytes).unwrap(),
            message
        );
        assert_eq!(message.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), *bytes);
        assert!(CmsgInstanceLockResponse::decode_body(&[]).is_err());
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(CmsgInstanceLockResponse::decode_body(&trailing).is_err());
    }
}

#[test]
fn real_group_update_uses_native_u8_u32_full_guid_order() {
    let raid = fixture(include_str!(
        "../fixtures/spec_042/real-group-update-raid.hex"
    ));
    let party = fixture(include_str!(
        "../fixtures/spec_042/real-group-update-party.hex"
    ));
    let raw_flags = fixture(include_str!(
        "../fixtures/spec_042/real-group-update-raw-flags.hex"
    ));

    assert_eq!(SmsgRealGroupUpdate::OPCODE, 0x0397);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRealGroupUpdate::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let expected = SmsgRealGroupUpdate {
        flags: 0x02,
        count: 4,
        leader: Guid::new(0x1122_3344_5566_7788),
    };
    assert_eq!(SmsgRealGroupUpdate::decode_body(&raid).unwrap(), expected);
    assert_eq!(expected.encoded_body_len(), raid.len());
    assert_eq!(expected.encode_body().unwrap(), raid);

    let party_message = SmsgRealGroupUpdate {
        flags: 0,
        count: 5,
        leader: Guid::new(0x8877_6655_4433_2211),
    };
    assert_eq!(
        SmsgRealGroupUpdate::decode_body(&party).unwrap(),
        party_message
    );
    assert_eq!(party_message.encode_body().unwrap(), party);

    let raw = SmsgRealGroupUpdate {
        flags: 0xFF,
        count: 0,
        leader: Guid::new(0),
    };
    assert_eq!(SmsgRealGroupUpdate::decode_body(&raw_flags).unwrap(), raw);
    assert_eq!(raw.encode_body().unwrap(), raw_flags);
    for bytes in [&raid, &party, &raw_flags] {
        for end in 0..bytes.len() {
            assert!(SmsgRealGroupUpdate::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(SmsgRealGroupUpdate::decode_body(&trailing).is_err());
    }
}

#[test]
fn group_assistant_flag_preserves_all_octet_values() {
    let true_bytes = fixture(include_str!(
        "../fixtures/spec_042/group-assistant-true.hex"
    ));
    let false_bytes = fixture(include_str!(
        "../fixtures/spec_042/group-assistant-false.hex"
    ));
    let unknown_bytes = fixture(include_str!(
        "../fixtures/spec_042/group-assistant-raw-ff.hex"
    ));
    let target = Guid::new(0x0102_0304_0506_0708);

    assert_eq!(CmsgGroupAssistantLeader::OPCODE, 0x028F);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupAssistantLeader::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, flag) in [(&true_bytes, 1), (&false_bytes, 0), (&unknown_bytes, 0xFF)] {
        let message = CmsgGroupAssistantLeader {
            target,
            set_assistant: flag,
        };
        assert_eq!(
            CmsgGroupAssistantLeader::decode_body(bytes).unwrap(),
            message
        );
        assert_eq!(message.encoded_body_len(), bytes.len());
        assert_eq!(message.encode_body().unwrap(), *bytes);
        for end in 0..bytes.len() {
            assert!(CmsgGroupAssistantLeader::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(CmsgGroupAssistantLeader::decode_body(&trailing).is_err());
    }
}

#[test]
fn group_swap_subgroup_uses_two_raw_cstrings() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-swap-subgroup-two-names.hex"
    ));
    let message = CmsgGroupSwapSubGroup {
        name: WireCString::try_from_bytes(b"Ada").unwrap(),
        swap_with_name: WireCString::try_from_bytes(b"Bo").unwrap(),
    };

    assert_eq!(CmsgGroupSwapSubGroup::OPCODE, 0x0280);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupSwapSubGroup::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgGroupSwapSubGroup::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgGroupSwapSubGroup::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgGroupSwapSubGroup::decode_body(&trailing).is_err());
}

#[test]
fn group_change_subgroup_preserves_raw_group_byte() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-change-subgroup-raw-byte.hex"
    ));
    let message = CmsgGroupChangeSubGroup {
        name: WireCString::try_from_bytes(b"Alice").unwrap(),
        subgroup: 0xFE,
    };

    assert_eq!(CmsgGroupChangeSubGroup::OPCODE, 0x027E);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupChangeSubGroup::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        CmsgGroupChangeSubGroup::decode_body(&bytes).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgGroupChangeSubGroup::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgGroupChangeSubGroup::decode_body(&trailing).is_err());
}

#[test]
fn group_raid_convert_is_native_empty_client_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-raid-convert-empty.hex"
    ));
    let message = CmsgGroupRaidConvert;

    assert_eq!(CmsgGroupRaidConvert::OPCODE, 0x028E);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupRaidConvert::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgGroupRaidConvert::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgGroupRaidConvert::decode_body(&[0x00]),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn request_party_member_stats_uses_full_guid_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/request-party-member-stats-full-guid.hex"
    ));
    let message = CmsgRequestPartyMemberStats {
        target: Guid::new(0x8877_6655_4433_2211),
    };

    assert_eq!(CmsgRequestPartyMemberStats::OPCODE, 0x027F);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgRequestPartyMemberStats::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        CmsgRequestPartyMemberStats::decode_body(&bytes).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgRequestPartyMemberStats::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgRequestPartyMemberStats::decode_body(&trailing).is_err());
}

#[test]
fn group_loot_method_preserves_raw_u32_fields_and_full_guid() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-loot-method-raw-values.hex"
    ));
    let message = CmsgLootMethod {
        method: 0xF0E1_D2C3,
        loot_master: Guid::new(0x0102_0304_0506_0708),
        threshold: u32::MAX,
    };

    assert_eq!(CmsgLootMethod::OPCODE, 0x007A);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgLootMethod::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgLootMethod::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgLootMethod::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgLootMethod::decode_body(&trailing).is_err());
}

#[test]
fn server_group_set_leader_uses_native_cstring_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/server-group-set-leader-name.hex"
    ));
    let message = SmsgGroupSetLeader {
        name: WireCString::try_from_bytes(b"Alice").unwrap(),
    };

    assert_eq!(SmsgGroupSetLeader::OPCODE, 0x0079);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgGroupSetLeader::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(SmsgGroupSetLeader::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGroupSetLeader::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgGroupSetLeader::decode_body(&trailing).is_err());
}

#[test]
fn group_set_leader_uses_native_full_guid_body() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-set-leader-full-guid.hex"
    ));
    let message = CmsgGroupSetLeader {
        leader: Guid::new(0x0102_0304_0506_0708),
    };

    assert_eq!(CmsgGroupSetLeader::OPCODE, 0x0078);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupSetLeader::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgGroupSetLeader::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgGroupSetLeader::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgGroupSetLeader::decode_body(&trailing).is_err());
}

#[test]
fn group_disband_is_native_empty_client_body() {
    let bytes = fixture(include_str!("../fixtures/spec_042/group-disband-empty.hex"));
    let message = CmsgGroupDisband;

    assert_eq!(CmsgGroupDisband::OPCODE, 0x007B);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgGroupDisband::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgGroupDisband::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgGroupDisband::decode_body(&[0x00]),
        Err(GroupError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn uninvite_notifications_resolve_as_implemented_server_bodies() {
    for opcode in [0x0077, 0x007C] {
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode))
                .unwrap()
                .codec_status(),
            CodecStatus::Implemented
        );
    }
}
