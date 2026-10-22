use super::support::{
    ClientOpcode, CmsgMinimapPing, CmsgPartyAssignment, CmsgPartySilence, CmsgPartyUnsilence,
    CodecStatus, F32Bits, Guid, ServerOpcode, SmsgEchoPartySquelch, SmsgGroupJoinedBattleground,
    SmsgMinimapPing, SmsgNotifyPartySquelch, SmsgPartyCommandResult, SmsgRaidInstanceMessage,
    SmsgUpdateLastInstance, WireCString, fixture, resolve_client_opcode, resolve_server_opcode,
};

#[test]
fn party_silence_body_matches_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/party-silence-target-value.hex"
    ));
    let message = CmsgPartySilence {
        target: Guid::new(0x0102_0304_0506_0708),
        value: 0xA5,
    };
    assert_eq!(CmsgPartySilence::OPCODE, 0x03DD);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgPartySilence::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgPartySilence::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgPartySilence::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgPartySilence::decode_body(&trailing).is_err());
}

#[test]
fn party_unsilence_body_matches_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/party-unsilence-target-value.hex"
    ));
    let message = CmsgPartyUnsilence {
        target: Guid::new(0x0123_4567_89AB_CDEF),
        value: 0,
    };
    assert_eq!(CmsgPartyUnsilence::OPCODE, 0x03DE);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgPartyUnsilence::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(CmsgPartyUnsilence::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgPartyUnsilence::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgPartyUnsilence::decode_body(&trailing).is_err());
}

#[test]
fn reviewed_msg_reverse_candidates_have_no_client_codec_resolution() {
    for opcode in [0x03AE_u16, 0x03DF_u16] {
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
            Err(
                wrath_protocol::world::opcode::OpcodeError::DirectionUnresolved {
                    direction: wrath_protocol::world::opcode::PacketDirection::ClientToServer,
                    ..
                }
            )
        ));
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode))
                .unwrap()
                .codec_status(),
            CodecStatus::Implemented
        );
    }
}

#[test]
fn party_squelch_notification_body_matches_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/notify-party-squelch-value.hex"
    ));
    let message = SmsgNotifyPartySquelch { value: 0xA1B2_C3D4 };
    assert_eq!(SmsgNotifyPartySquelch::OPCODE, 0x03DF);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgNotifyPartySquelch::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        SmsgNotifyPartySquelch::decode_body(&bytes).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgNotifyPartySquelch::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgNotifyPartySquelch::decode_body(&trailing).is_err());
}

#[test]
fn echo_party_squelch_body_matches_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/echo-party-squelch-guid-state.hex"
    ));
    let message = SmsgEchoPartySquelch {
        target: Guid::new(0x0102_0304_0506_0708),
        state: 0xA1B2_C3D4,
    };
    assert_eq!(SmsgEchoPartySquelch::OPCODE, 0x03F6);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgEchoPartySquelch::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(SmsgEchoPartySquelch::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encoded_body_len(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgEchoPartySquelch::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgEchoPartySquelch::decode_body(&trailing).is_err());
}

#[test]
fn party_command_result_preserves_native_fourth_word() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/party-command-result-value-word.hex"
    ));
    let message = SmsgPartyCommandResult {
        operation: 0xA1B2_C3D4,
        member: WireCString::try_from_bytes(&[0x80]).unwrap(),
        result: 0x0102_0304,
        value: 0x5566_7788,
    };

    assert_eq!(SmsgPartyCommandResult::OPCODE, 0x007F);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgPartyCommandResult::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert_eq!(
        SmsgPartyCommandResult::decode_body(&bytes).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgPartyCommandResult::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgPartyCommandResult::decode_body(&trailing).is_err());
}

#[test]
fn minimap_ping_client_coordinates_match_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/minimap-ping-client-coordinates.hex"
    ));
    let expected = CmsgMinimapPing {
        position_x: F32Bits::from_bits(0x3FC0_0000),
        position_y: F32Bits::from_bits(0xC010_0000),
    };

    assert_eq!(CmsgMinimapPing::OPCODE, 0x01D5);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgMinimapPing::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = CmsgMinimapPing::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgMinimapPing::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgMinimapPing::decode_body(&trailing).is_err());
}

#[test]
fn minimap_ping_server_guid_and_coordinates_match_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/minimap-ping-server-guid-coordinates.hex"
    ));
    let message = SmsgMinimapPing {
        sender: Guid::new(0xA1B2_C3D4_E5F6_0718),
        position_x: F32Bits::from_bits(0x3FC0_0000),
        position_y: F32Bits::from_bits(0xC010_0000),
    };

    assert_eq!(SmsgMinimapPing::OPCODE, 0x01D5);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgMinimapPing::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgMinimapPing::decode_body(&bytes).unwrap();
    assert_eq!(decoded, message);
    assert_eq!(decoded.encoded_body_len(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgMinimapPing::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgMinimapPing::decode_body(&trailing).is_err());
}

#[test]
fn minimap_ping_preserves_signed_zero_and_nan_payload_bits() {
    let client_bytes = fixture(include_str!(
        "../fixtures/spec_042/minimap-ping-client-raw-f32-bits.hex"
    ));
    let client_expected = CmsgMinimapPing {
        position_x: F32Bits::from_bits(0x8000_0000),
        position_y: F32Bits::from_bits(0x7FC1_2345),
    };
    let client_decoded = CmsgMinimapPing::decode_body(&client_bytes).unwrap();
    assert_eq!(client_decoded, client_expected);
    assert_eq!(client_decoded.position_x.bits(), 0x8000_0000);
    assert_eq!(client_decoded.position_y.bits(), 0x7FC1_2345);
    assert_eq!(client_decoded.encoded_body_len(), client_bytes.len());
    assert_eq!(client_expected.encode_body().unwrap(), client_bytes);
    for end in 0..client_bytes.len() {
        assert!(CmsgMinimapPing::decode_body(&client_bytes[..end]).is_err());
    }

    let server_bytes = fixture(include_str!(
        "../fixtures/spec_042/minimap-ping-server-raw-f32-bits.hex"
    ));
    let server_expected = SmsgMinimapPing {
        sender: Guid::new(0xA1B2_C3D4_E5F6_0718),
        position_x: F32Bits::from_bits(0x0000_0000),
        position_y: F32Bits::from_bits(0xFFC5_4321),
    };
    let server_decoded = SmsgMinimapPing::decode_body(&server_bytes).unwrap();
    assert_eq!(server_decoded, server_expected);
    assert_eq!(server_decoded.position_x.bits(), 0x0000_0000);
    assert_eq!(server_decoded.position_y.bits(), 0xFFC5_4321);
    assert_eq!(server_decoded.encoded_body_len(), server_bytes.len());
    assert_eq!(server_expected.encode_body().unwrap(), server_bytes);
    for end in 0..server_bytes.len() {
        assert!(SmsgMinimapPing::decode_body(&server_bytes[..end]).is_err());
    }
}

#[test]
fn party_assignment_raw_role_and_apply_match_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/party-assignment-raw-values.hex"
    ));
    let expected = CmsgPartyAssignment {
        role: 0xFE,
        apply: 0xA5,
        player: Guid::new(0x1122_3344_5566_7788),
    };

    assert_eq!(CmsgPartyAssignment::OPCODE, 0x038E);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgPartyAssignment::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = CmsgPartyAssignment::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgPartyAssignment::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(CmsgPartyAssignment::decode_body(&trailing).is_err());
}

#[test]
fn group_joined_battleground_preserves_result_and_conditional_guid() {
    let timed_out = fixture(include_str!(
        "../fixtures/spec_042/group-joined-battleground-result-raw.hex"
    ));
    let failed = fixture(include_str!(
        "../fixtures/spec_042/group-joined-battleground-result-second-guid.hex"
    ));
    let ordinary = fixture(include_str!(
        "../fixtures/spec_042/group-joined-battleground-result-no-guid.hex"
    ));

    assert_eq!(SmsgGroupJoinedBattleground::OPCODE, 0x02E8);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgGroupJoinedBattleground::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, result, guid) in [
        (&timed_out, -11, Some(Guid::new(0x1122_3344_5566_7788))),
        (&failed, -12, Some(Guid::new(0xEFCD_AB89_6745_2301))),
        (&ordinary, -1, None),
    ] {
        let decoded = SmsgGroupJoinedBattleground::decode_body(bytes).unwrap();
        assert_eq!(decoded.result(), result);
        assert_eq!(decoded.player(), guid);
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), *bytes);
        for end in 0..bytes.len() {
            assert!(SmsgGroupJoinedBattleground::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(SmsgGroupJoinedBattleground::decode_body(&trailing).is_err());
    }
    assert!(SmsgGroupJoinedBattleground::try_new(-11, None).is_err());
    assert!(SmsgGroupJoinedBattleground::try_new(0, Some(Guid::new(0))).is_err());
}

#[test]
fn raid_instance_message_matches_raw_and_welcome_literals() {
    let ordinary = fixture(include_str!(
        "../fixtures/spec_042/raid-instance-message-raw-words.hex"
    ));
    let welcome = fixture(include_str!(
        "../fixtures/spec_042/raid-instance-message-welcome-raw-flags.hex"
    ));

    assert_eq!(SmsgRaidInstanceMessage::OPCODE, 0x02FA);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRaidInstanceMessage::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (bytes, message_type, locked, extended) in [
        (&ordinary, 0xAABB_CCDD, None, None),
        (&welcome, 4, Some(0xFF), Some(0x7E)),
    ] {
        let decoded = SmsgRaidInstanceMessage::decode_body(bytes).unwrap();
        assert_eq!(decoded.message_type(), message_type);
        assert_eq!(decoded.locked(), locked);
        assert_eq!(decoded.extended(), extended);
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), *bytes);
        for end in 0..bytes.len() {
            assert!(SmsgRaidInstanceMessage::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(SmsgRaidInstanceMessage::decode_body(&trailing).is_err());
    }
    assert!(SmsgRaidInstanceMessage::try_new(4, 0, 0, 0, None, None).is_err());
    assert!(SmsgRaidInstanceMessage::try_new(1, 0, 0, 0, Some(0), Some(0)).is_err());
}

#[test]
fn update_last_instance_preserves_raw_map_identifier() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/update-last-instance-map-max.hex"
    ));
    let expected = SmsgUpdateLastInstance { map_id: u32::MAX };

    assert_eq!(SmsgUpdateLastInstance::OPCODE, 0x0320);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgUpdateLastInstance::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgUpdateLastInstance::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgUpdateLastInstance::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgUpdateLastInstance::decode_body(&trailing).is_err());
}
