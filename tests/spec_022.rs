//! Independent transfer/teleport bodies, native corrections and public boundaries.

use std::fmt::Debug;
use std::str;

use proptest::{collection, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, Vector3, Vector4, WireCString};
use wrath_protocol::world::framing::{
    PreparedClientFrame, PreparedServerFrame, decode_client_frame, decode_server_frame,
};
use wrath_protocol::world::messages::transfer::{
    CmsgBinderActivate, CmsgLfgTeleport, CmsgTeleportToUnit, CmsgWorldTeleport,
    MsgMoveTeleportAckClient, MsgMoveTeleportAckServer, MsgMoveTeleportCheatClient,
    MsgMoveTeleportServer, MsgMoveWorldportAck, NewWorld, SmsgBinderConfirm, SmsgBindpointupdate,
    SmsgBindzonereply, SmsgLfgTeleportDenied, SmsgPlayerbound, TeleportError, TransferAbortReason,
    TransferAborted, TransferPending, TransferTransport,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoFields,
    TransportMovement,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, EvidenceStatus, OpcodeError, ServerOpcode, opcode_info,
    resolve_client_opcode, resolve_server_opcode,
};

type Decode<T> = fn(&[u8]) -> Result<T, TeleportError>;
type Encode<T> = fn(&T) -> Result<Vec<u8>, TeleportError>;
type Length<T> = fn(&T) -> Result<usize, TeleportError>;
type Codec<T> = (Decode<T>, Encode<T>, Length<T>);

#[expect(clippy::unwrap_used, reason = "trusted independent fixture hex")]
fn hex(text: &str) -> Vec<u8> {
    let compact: String = text.split_whitespace().collect();
    let (pairs, remainder) = compact.as_bytes().as_chunks::<2>();
    assert_eq!(remainder, []);
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
#[expect(clippy::unwrap_used, reason = "known fixture ID in checked-in table")]
fn fixture(id: &str) -> Vec<u8> {
    let text = include_str!("fixtures/spec_022/bodies.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('|'))
        .find(|(name, _)| *name == id)
        .unwrap()
        .1;
    hex(text)
}
fn position() -> Vector4 {
    Vector4::new([0x3fa0_0000, 0xc020_0000, 0x4070_0000, 0x8000_0000].map(F32Bits::from_bits))
}
#[expect(
    clippy::unwrap_used,
    reason = "independently constructed valid base movement"
)]
fn base_info() -> MovementInfo {
    MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x1122_3344,
        position: Vector4::new(
            [0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x4080_0000].map(F32Bits::from_bits),
        ),
        transport: None,
        pitch: None,
        fall_time: 0x0102_0304,
        jump: None,
        spline_elevation: None,
    })
    .unwrap()
}
#[expect(
    clippy::unwrap_used,
    reason = "trusted test values and complete fixture framing"
)]
fn check<T: Debug + Eq>(case: (&str, u16, bool, &[u8]), built: &T, codec: Codec<T>) {
    let (id, opcode, client, bytes) = case;
    let (decode, encode, length) = codec;
    assert_eq!(&decode(bytes).unwrap(), built, "{id} READ");
    assert_eq!(encode(built).unwrap(), bytes, "{id} WRITE");
    assert_eq!(length(built).unwrap(), bytes.len(), "{id} LENGTH");
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        if opcode == 0x3f && end == 4 {
            assert!(decode(prefix).is_ok(), "{id} independent map-only form");
        } else {
            assert!(decode(prefix).is_err(), "{id} PREFIX {end}");
        }
    }
    let mut tail = bytes.to_vec();
    tail.push(0xee);
    assert!(decode(&tail).is_err(), "{id} TRAIL");
    assert_eq!(&decode(bytes).unwrap(), built, "{id} AFTER FAILURE");
    assert_eq!(encode(built).unwrap(), bytes);
    if client {
        assert!(resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_ok());
        let frame = PreparedClientFrame::new(ClientOpcode::new(u32::from(opcode)), bytes).unwrap();
        assert_eq!(frame.as_bytes().len(), bytes.len().checked_add(6).unwrap());
        assert_eq!(decode_client_frame(frame.as_bytes()).unwrap().body(), bytes);
        if opcode != 0xc7 {
            assert!(resolve_server_opcode(ServerOpcode::new(opcode)).is_err());
        }
    } else {
        assert!(resolve_server_opcode(ServerOpcode::new(opcode)).is_ok());
        let frame = PreparedServerFrame::new(ServerOpcode::new(opcode), bytes).unwrap();
        assert_eq!(frame.as_bytes().len(), bytes.len().checked_add(4).unwrap());
        assert_eq!(decode_server_frame(frame.as_bytes()).unwrap().body(), bytes);
        if opcode != 0xc7 {
            assert!(resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_err());
        }
    }
}

#[test]
fn world_teleport_native_32_bytes_not_ac_24_byte_shape_regression() {
    let bytes = hex(include_str!(
        "fixtures/spec_022/world-teleport-native-writer.hex"
    ));
    let built = CmsgWorldTeleport::new(0x1122_3344, 1, 0, base_info().fields().position);
    assert_eq!(CmsgWorldTeleport::OPCODE, 8);
    assert_eq!(built.time(), 0x1122_3344);
    assert_eq!(built.map(), 1);
    assert_eq!(built.unknown(), 0);
    check(
        ("WORLD-TELEPORT-NATIVE-WRITER", 8, true, &bytes),
        &built,
        (
            CmsgWorldTeleport::decode_body,
            CmsgWorldTeleport::encode_body,
            CmsgWorldTeleport::encoded_body_len,
        ),
    );
    assert!(
        CmsgWorldTeleport::decode_body(&hex(include_str!(
            "fixtures/spec_022/unresolved/world-teleport-ac.hex"
        )))
        .is_err()
    );
    let raw = CmsgWorldTeleport::new(u32::MAX, u32::MAX, u64::MAX, position());
    let mut expected = hex("ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff");
    expected.extend(hex(include_str!(
        "fixtures/spec_022/teleport-cheat-client.hex"
    )));
    assert_eq!(raw.encode_body().unwrap(), expected);
    assert_eq!(CmsgWorldTeleport::decode_body(&expected).unwrap(), raw);
}
#[test]
fn unit_teleport_name_is_raw_nul_terminated_without_reference_utf8_or_length_cap() {
    let built = CmsgTeleportToUnit::new(WireCString::try_from_bytes(&[0x58, 0xff]).unwrap());
    assert_eq!(built.name(), [0x58, 0xff]);
    assert_eq!(CmsgTeleportToUnit::OPCODE, 9);
    check(
        ("S022-0009-CS", 9, true, &fixture("S022-0009-CS")),
        &built,
        (
            CmsgTeleportToUnit::decode_body,
            CmsgTeleportToUnit::encode_body,
            CmsgTeleportToUnit::encoded_body_len,
        ),
    );
    for n in [0, 255, 256, 8001, 70000] {
        let name = vec![0xff; n];
        let mut expected = name.clone();
        expected.push(0);
        let built = CmsgTeleportToUnit::new(WireCString::try_from_bytes(&name).unwrap());
        assert_eq!(built.encode_body().unwrap(), expected);
        assert_eq!(built.encoded_body_len().unwrap(), n + 1);
        assert_eq!(
            CmsgTeleportToUnit::decode_body(&expected).unwrap().name(),
            name
        );
        assert!(CmsgTeleportToUnit::decode_body(&name).is_err());
    }
    assert!(WireCString::try_from_bytes(b"A\0B").is_err());
}
#[test]
fn new_world_and_native_computed_client_port_have_distinct_prefixes() {
    let new = NewWorld::new(0x89ab_cdef, position());
    assert_eq!(new.map(), 0x89ab_cdef);
    assert_eq!(new.position(), position());
    assert_eq!(NewWorld::OPCODE, 0x3e);
    check(
        ("S022-003E-SC", 0x3e, false, &fixture("S022-003E-SC")),
        &new,
        (
            NewWorld::decode_body,
            NewWorld::encode_body,
            NewWorld::encoded_body_len,
        ),
    );
    let cheat = MsgMoveTeleportCheatClient::new(position());
    assert_eq!(cheat.position(), position());
    assert_eq!(MsgMoveTeleportCheatClient::OPCODE, 0xc6);
    check(
        (
            "S022-00C6-CS-NATIVE-PORT",
            0xc6,
            true,
            &hex(include_str!("fixtures/spec_022/teleport-cheat-client.hex")),
        ),
        &cheat,
        (
            MsgMoveTeleportCheatClient::decode_body,
            MsgMoveTeleportCheatClient::encode_body,
            MsgMoveTeleportCheatClient::encoded_body_len,
        ),
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0xc6)),
        Err(OpcodeError::WrongDirection { .. })
    ));
}
#[test]
fn transfer_pending_presence_is_remainder_not_a_boolean_or_bitmask() {
    for (id, transport) in [
        ("S022-003F-SC-ABSENT", None),
        (
            "S022-003F-SC-PRESENT",
            Some(TransferTransport::new(0x1122_3344, 0x5566_7788)),
        ),
    ] {
        let built = TransferPending::new(0x89ab_cdef, transport);
        assert_eq!(built.map(), 0x89ab_cdef);
        assert_eq!(built.transport(), transport);
        if let Some(t) = transport {
            assert_eq!(t.entry(), 0x1122_3344);
            assert_eq!(t.map(), 0x5566_7788);
        }
        assert_eq!(TransferPending::OPCODE, 0x3f);
        check(
            (id, 0x3f, false, &fixture(id)),
            &built,
            (
                TransferPending::decode_body,
                TransferPending::encode_body,
                TransferPending::encoded_body_len,
            ),
        );
    }
    for n in 0..=20 {
        let ok = TransferPending::decode_body(&vec![0; n]).is_ok();
        assert_eq!(ok, n == 4 || n == 12, "pending length {n}");
    }
}
#[test]
fn transfer_abort_every_reason_and_raw_selected_argument_not_difficulty_enum() {
    for (id, code, arg) in [
        ("S022-0040-SC-PLAIN", 1, None),
        ("S022-0040-SC-EXPANSION", 7, Some(0xfe)),
        ("S022-0040-SC-DIFFICULTY", 8, Some(0xfd)),
        ("S022-0040-SC-UNIQUE", 9, Some(0xfc)),
    ] {
        let reason = TransferAbortReason::try_new(code, arg).unwrap();
        let built = TransferAborted::new(0x89ab_cdef, reason);
        assert_eq!(built.map(), 0x89ab_cdef);
        assert_eq!(built.reason().code(), code);
        assert_eq!(built.reason().argument(), arg);
        assert_eq!(TransferAborted::OPCODE, 0x40);
        check(
            (id, 0x40, false, &fixture(id)),
            &built,
            (
                TransferAborted::decode_body,
                TransferAborted::encode_body,
                TransferAborted::encoded_body_len,
            ),
        );
    }
    for code in 0..=255 {
        let selected = matches!(code, 7..=9);
        assert_eq!(TransferAbortReason::try_new(code, None).is_err(), selected);
        for arg in 0..=255 {
            let reason = TransferAbortReason::try_new(code, Some(arg));
            assert_eq!(reason.is_ok(), selected, "reason {code} arg {arg}");
            if let Ok(reason) = reason {
                let expected = [0xff, 0xff, 0xff, 0xff, code, arg];
                let built = TransferAborted::new(u32::MAX, reason);
                assert_eq!(built.encode_body().unwrap(), expected);
                assert_eq!(TransferAborted::decode_body(&expected).unwrap(), built);
            }
        }
        if !selected {
            let expected = [0xff, 0xff, 0xff, 0xff, code];
            let built =
                TransferAborted::new(u32::MAX, TransferAbortReason::try_new(code, None).unwrap());
            assert_eq!(built.encode_body().unwrap(), expected);
            assert_eq!(TransferAborted::decode_body(&expected).unwrap(), built);
            let mut tail = expected.to_vec();
            tail.push(0);
            assert!(TransferAborted::decode_body(&tail).is_err());
        }
    }
    assert!(matches!(
        TransferAbortReason::try_new(7, None),
        Err(TeleportError::AbortArgument {
            reason: 7,
            argument_present: false
        })
    ));
    assert!(matches!(
        TransferAbortReason::try_new(0xfe, Some(1)),
        Err(TeleportError::AbortArgument {
            reason: 0xfe,
            argument_present: true
        })
    ));
}
#[test]
fn teleport_ack_directions_keep_counter_timestamp_order_and_worldport_has_no_tail() {
    let client =
        MsgMoveTeleportAckClient::new(Guid::new(0x8800_0000_0033_0011), 0x1122_3344, 0xa1b2_c3d4);
    assert_eq!(client.guid().value(), 0x8800_0000_0033_0011);
    assert_eq!(client.counter(), 0x1122_3344);
    assert_eq!(client.time(), 0xa1b2_c3d4);
    assert_eq!(MsgMoveTeleportAckClient::OPCODE, 0xc7);
    check(
        ("S022-00C7-CS", 0xc7, true, &fixture("S022-00C7-CS")),
        &client,
        (
            MsgMoveTeleportAckClient::decode_body,
            MsgMoveTeleportAckClient::encode_body,
            MsgMoveTeleportAckClient::encoded_body_len,
        ),
    );
    let server =
        MsgMoveTeleportAckServer::new(Guid::new(0x8800_0000_0033_0011), 0xa1b2_c3d4, base_info());
    assert_eq!(server.guid(), client.guid());
    assert_eq!(server.counter(), 0xa1b2_c3d4);
    assert_eq!(*server.info(), base_info());
    assert_eq!(MsgMoveTeleportAckServer::OPCODE, 0xc7);
    check(
        ("S022-00C7-SC", 0xc7, false, &fixture("S022-00C7-SC")),
        &server,
        (
            MsgMoveTeleportAckServer::decode_body,
            MsgMoveTeleportAckServer::encode_body,
            MsgMoveTeleportAckServer::encoded_body_len,
        ),
    );
    assert!(MsgMoveTeleportAckServer::decode_body(&fixture("S022-00C7-CS")).is_err());
    assert!(MsgMoveTeleportAckClient::decode_body(&fixture("S022-00C7-SC")).is_err());
    assert_eq!(MsgMoveWorldportAck::OPCODE, 0xdc);
    check(
        ("S022-00DC-CS", 0xdc, true, &fixture("S022-00DC-CS")),
        &MsgMoveWorldportAck::new(),
        (
            MsgMoveWorldportAck::decode_body,
            MsgMoveWorldportAck::encode_body,
            MsgMoveWorldportAck::encoded_body_len,
        ),
    );
    assert!(matches!(
        MsgMoveWorldportAck::decode_body(&[0]),
        Err(TeleportError::Read(ReadError::TrailingBytes {
            offset: 0,
            remaining: 1
        }))
    ));
}
#[test]
fn native_teleport_server_mask03_means_adjacent_guid_octets_not_sparse_mask05() {
    let built = MsgMoveTeleportServer::new(Guid::new(0x3311), base_info());
    let bytes = hex(include_str!(
        "fixtures/spec_022/msg-move-teleport-server-to-client.hex"
    ));
    assert_eq!(built.guid().value(), 0x3311);
    assert_eq!(*built.info(), base_info());
    assert_eq!(MsgMoveTeleportServer::OPCODE, 0xc5);
    check(
        ("MOVE-TELEPORT-SERVER-TO-CLIENT-BASE", 0xc5, false, &bytes),
        &built,
        (
            MsgMoveTeleportServer::decode_body,
            MsgMoveTeleportServer::encode_body,
            MsgMoveTeleportServer::encoded_body_len,
        ),
    );
}
#[test]
fn bind_metadata_0157_two_words_and_02eb_no_area_native_regressions() {
    let bind = SmsgBindpointupdate::new(
        Vector3::new([0x3fa0_0000, 0xc020_0000, 0x4070_0000].map(F32Bits::from_bits)),
        0x89ab_cdef,
        0x1122_3344,
    );
    assert_eq!(bind.map(), 0x89ab_cdef);
    assert_eq!(bind.area(), 0x1122_3344);
    assert_eq!(bind.position().components().len(), 3);
    assert_eq!(SmsgBindpointupdate::OPCODE, 0x155);
    check(
        ("S022-0155-SC", 0x155, false, &fixture("S022-0155-SC")),
        &bind,
        (
            SmsgBindpointupdate::decode_body,
            SmsgBindpointupdate::encode_body,
            SmsgBindpointupdate::encoded_body_len,
        ),
    );
    let zone = SmsgBindzonereply::new(0x1122_3344, 0x89ab_cdef);
    assert_eq!(zone.first(), 0x1122_3344);
    assert_eq!(zone.second(), 0x89ab_cdef);
    assert_eq!(SmsgBindzonereply::OPCODE, 0x157);
    check(
        (
            "S022-0157-SC-TWO-WORDS",
            0x157,
            false,
            &hex(include_str!("fixtures/spec_022/bind-zone-reply.hex")),
        ),
        &zone,
        (
            SmsgBindzonereply::decode_body,
            SmsgBindzonereply::encode_body,
            SmsgBindzonereply::encoded_body_len,
        ),
    );
    let guid = Guid::new(0x8877_6655_4433_2211);
    let player = SmsgPlayerbound::new(guid, 0x89ab_cdef);
    assert_eq!(player.guid(), guid);
    assert_eq!(player.area(), 0x89ab_cdef);
    assert_eq!(SmsgPlayerbound::OPCODE, 0x158);
    check(
        ("S022-0158-SC", 0x158, false, &fixture("S022-0158-SC")),
        &player,
        (
            SmsgPlayerbound::decode_body,
            SmsgPlayerbound::encode_body,
            SmsgPlayerbound::encoded_body_len,
        ),
    );
    let activate = CmsgBinderActivate::new(guid);
    assert_eq!(activate.guid(), guid);
    assert_eq!(CmsgBinderActivate::OPCODE, 0x1b5);
    check(
        ("S022-01B5-CS", 0x1b5, true, &fixture("S022-01B5-CS")),
        &activate,
        (
            CmsgBinderActivate::decode_body,
            CmsgBinderActivate::encode_body,
            CmsgBinderActivate::encoded_body_len,
        ),
    );
    let confirm = SmsgBinderConfirm::new(guid);
    assert_eq!(confirm.guid(), guid);
    assert_eq!(SmsgBinderConfirm::OPCODE, 0x2eb);
    let bytes = hex(include_str!("fixtures/spec_022/binder-confirm.hex"));
    check(
        ("S022-02EB-SC-NO-AREA", 0x2eb, false, &bytes),
        &confirm,
        (
            SmsgBinderConfirm::decode_body,
            SmsgBinderConfirm::encode_body,
            SmsgBinderConfirm::encoded_body_len,
        ),
    );
    let mut area = bytes;
    area.extend(hex("ef cd ab 89"));
    assert!(matches!(
        SmsgBinderConfirm::decode_body(&area),
        Err(TeleportError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 4
        }))
    ));
}
#[test]
fn lfg_error_is_full_word_and_control_preserves_all_octets() {
    let denied = SmsgLfgTeleportDenied::new(0x89ab_cdef);
    assert_eq!(denied.error(), 0x89ab_cdef);
    assert_eq!(SmsgLfgTeleportDenied::OPCODE, 0x200);
    check(
        ("S022-0200-SC", 0x200, false, &fixture("S022-0200-SC")),
        &denied,
        (
            SmsgLfgTeleportDenied::decode_body,
            SmsgLfgTeleportDenied::encode_body,
            SmsgLfgTeleportDenied::encoded_body_len,
        ),
    );
    let request = CmsgLfgTeleport::new(0xfe);
    assert_eq!(request.control(), 0xfe);
    assert_eq!(CmsgLfgTeleport::OPCODE, 0x370);
    check(
        ("S022-0370-CS", 0x370, true, &fixture("S022-0370-CS")),
        &request,
        (
            CmsgLfgTeleport::decode_body,
            CmsgLfgTeleport::encode_body,
            CmsgLfgTeleport::encoded_body_len,
        ),
    );
    for byte in 0..=255 {
        let request = CmsgLfgTeleport::new(byte);
        assert_eq!(request.encode_body().unwrap(), [byte]);
        assert_eq!(
            CmsgLfgTeleport::decode_body(&[byte]).unwrap().control(),
            byte
        );
    }
}

#[test]
fn both_server_movement_bodies_cover_all_130_literal_shapes_and_guid_boundaries() {
    let mut count = 0;
    for row in include_str!("fixtures/spec_018/shapes.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let c: Vec<_> = row.split('\t').collect();
        let info = MovementInfo::try_from(MovementInfoFields {
            flags: MovementFlags::from_bits(u32::from_str_radix(c[1], 16).unwrap()),
            extra_flags: ExtraMovementFlags::from_bits(u16::from_str_radix(c[2], 16).unwrap()),
            timestamp: 0x1122_3344,
            position: Vector4::new(
                [0x8000_0000, 0x7fc1_2345, 0x7fa5_4321, 0xff80_0000].map(F32Bits::from_bits),
            ),
            transport: (c[4] == "1").then(|| {
                TransportMovement::new(
                    Guid::new(u64::from_str_radix(c[3], 16).unwrap()),
                    Vector4::new(
                        [0x3f80_0000, 0xc000_0000, 0x7fca_bcde, 0x8000_0000]
                            .map(F32Bits::from_bits),
                    ),
                    0x5566_7788,
                    0xff,
                    (c[5] == "1").then_some(0x99aa_bbcc),
                )
            }),
            pitch: (c[6] == "1").then_some(F32Bits::from_bits(0x8000_0000)),
            fall_time: 0x0102_0304,
            jump: (c[7] == "1").then_some(JumpMovement::new(
                F32Bits::from_bits(0x40a0_0000),
                F32Bits::from_bits(0x3e80_0000),
                F32Bits::from_bits(0x3f40_0000),
                F32Bits::from_bits(0x40c0_0000),
            )),
            spline_elevation: (c[8] == "1").then_some(F32Bits::from_bits(0xffc0_1234)),
        })
        .unwrap();
        for (guid, prefix) in [
            (0, "00"),
            (0x8800_0000_0033_0011, "85 11 33 88"),
            (0x8877_6655_4433_2211, "ff 11 22 33 44 55 66 77 88"),
        ] {
            let mut bytes = hex(prefix);
            bytes.extend(hex(c[10]));
            check(
                (c[0], 0xc5, false, &bytes),
                &MsgMoveTeleportServer::new(Guid::new(guid), info),
                (
                    MsgMoveTeleportServer::decode_body,
                    MsgMoveTeleportServer::encode_body,
                    MsgMoveTeleportServer::encoded_body_len,
                ),
            );
            let mut ack = hex(prefix);
            ack.extend(hex("d4 c3 b2 a1"));
            ack.extend(hex(c[10]));
            check(
                (c[0], 0xc7, false, &ack),
                &MsgMoveTeleportAckServer::new(Guid::new(guid), 0xa1b2_c3d4, info),
                (
                    MsgMoveTeleportAckServer::decode_body,
                    MsgMoveTeleportAckServer::encode_body,
                    MsgMoveTeleportAckServer::encoded_body_len,
                ),
            );
        }
        count += 1;
    }
    assert_eq!(count, 130);
    for (guid, prefix) in [(0, "00"), (u64::MAX, "ff ff ff ff ff ff ff ff ff")] {
        let mut bytes = hex(prefix);
        bytes.extend(hex("ff ff ff ff ff ff ff ff"));
        check(
            ("ACK-GUID-BOUNDARY", 0xc7, true, &bytes),
            &MsgMoveTeleportAckClient::new(Guid::new(guid), u32::MAX, u32::MAX),
            (
                MsgMoveTeleportAckClient::decode_body,
                MsgMoveTeleportAckClient::encode_body,
                MsgMoveTeleportAckClient::encoded_body_len,
            ),
        );
    }
}
#[test]
fn noncanonical_packed_guid_zero_octets_canonicalize_in_each_teleport_body() {
    let mut client = hex("01 00 44 33 22 11 d4 c3 b2 a1");
    let parsed = MsgMoveTeleportAckClient::decode_body(&client).unwrap();
    assert_eq!(parsed.guid(), Guid::new(0));
    assert_eq!(parsed.encoded_body_len().unwrap(), 9);
    assert_eq!(
        parsed.encode_body().unwrap(),
        hex("00 44 33 22 11 d4 c3 b2 a1")
    );
    client.push(0);
    assert!(MsgMoveTeleportAckClient::decode_body(&client).is_err());
    let mut server = hex("01 00");
    server.extend(base_info().encode().unwrap());
    let parsed = MsgMoveTeleportServer::decode_body(&server).unwrap();
    assert_eq!(parsed.guid(), Guid::new(0));
    assert_eq!(parsed.encoded_body_len().unwrap(), 31);
    let mut expected = hex("00");
    expected.extend(base_info().encode().unwrap());
    assert_eq!(parsed.encode_body().unwrap(), expected);
    let mut ack = hex("01 00 d4 c3 b2 a1");
    ack.extend(base_info().encode().unwrap());
    let parsed = MsgMoveTeleportAckServer::decode_body(&ack).unwrap();
    assert_eq!(parsed.guid(), Guid::new(0));
    assert_eq!(parsed.encoded_body_len().unwrap(), 35);
    let mut expected = hex("00 d4 c3 b2 a1");
    expected.extend(base_info().encode().unwrap());
    assert_eq!(parsed.encode_body().unwrap(), expected);
}
#[test]
fn reviewed_catalog_only_rows_are_not_codec_coverage_or_guessed_empty_messages() {
    for opcode in [0x154, 0x156, 0x32e] {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.evidence_status(), EvidenceStatus::ReviewedCatalogOnly);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert!(resolve_client_opcode(ClientOpcode::new(opcode)).is_err());
        assert!(resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap())).is_err());
    }
    for opcode in [0xc5, 0xc6, 0xdc, 0x157, 0x2eb, 8, 0x40] {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.evidence_status(), EvidenceStatus::CorrectionRequired);
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
    }
}

#[test]
fn fixed_metadata_zero_maximum_and_nonfinite_float_words_are_lossless() {
    for (id, words) in [
        ("ZERO", [0; 4]),
        ("MAX-BITS", [u32::MAX; 4]),
        (
            "NONFINITE",
            [0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7fa1_2345],
        ),
    ] {
        let position = Vector4::new(words.map(F32Bits::from_bits));
        let floats: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
        check(
            (id, 0xc6, true, &floats),
            &MsgMoveTeleportCheatClient::new(position),
            (
                MsgMoveTeleportCheatClient::decode_body,
                MsgMoveTeleportCheatClient::encode_body,
                MsgMoveTeleportCheatClient::encoded_body_len,
            ),
        );
        for raw in [0, u32::MAX] {
            let mut new = raw.to_le_bytes().to_vec();
            new.extend(&floats);
            check(
                (id, 0x3e, false, &new),
                &NewWorld::new(raw, position),
                (
                    NewWorld::decode_body,
                    NewWorld::encode_body,
                    NewWorld::encoded_body_len,
                ),
            );
            let mut bind: Vec<_> = words[..3]
                .iter()
                .flat_map(|word| word.to_le_bytes())
                .collect();
            bind.extend(raw.to_le_bytes());
            bind.extend(raw.to_le_bytes());
            check(
                (id, 0x155, false, &bind),
                &SmsgBindpointupdate::new(
                    Vector3::new([words[0], words[1], words[2]].map(F32Bits::from_bits)),
                    raw,
                    raw,
                ),
                (
                    SmsgBindpointupdate::decode_body,
                    SmsgBindpointupdate::encode_body,
                    SmsgBindpointupdate::encoded_body_len,
                ),
            );
            check(
                (id, 0x200, false, &raw.to_le_bytes()),
                &SmsgLfgTeleportDenied::new(raw),
                (
                    SmsgLfgTeleportDenied::decode_body,
                    SmsgLfgTeleportDenied::encode_body,
                    SmsgLfgTeleportDenied::encoded_body_len,
                ),
            );
            let mut pair = raw.to_le_bytes().to_vec();
            pair.extend(raw.to_le_bytes());
            check(
                (id, 0x157, false, &pair),
                &SmsgBindzonereply::new(raw, raw),
                (
                    SmsgBindzonereply::decode_body,
                    SmsgBindzonereply::encode_body,
                    SmsgBindzonereply::encoded_body_len,
                ),
            );
            let mut pending = pair.clone();
            pending.extend(raw.to_le_bytes());
            check(
                (id, 0x3f, false, &pending),
                &TransferPending::new(raw, Some(TransferTransport::new(raw, raw))),
                (
                    TransferPending::decode_body,
                    TransferPending::encode_body,
                    TransferPending::encoded_body_len,
                ),
            );
        }
    }
}

#[test]
fn full_guid_bind_metadata_zero_and_maximum_boundaries() {
    for guid in [0, u64::MAX] {
        let bytes = guid.to_le_bytes();
        check(
            ("FULL-GUID-BOUNDARY", 0x1b5, true, &bytes),
            &CmsgBinderActivate::new(Guid::new(guid)),
            (
                CmsgBinderActivate::decode_body,
                CmsgBinderActivate::encode_body,
                CmsgBinderActivate::encoded_body_len,
            ),
        );
        check(
            ("FULL-GUID-BOUNDARY", 0x2eb, false, &bytes),
            &SmsgBinderConfirm::new(Guid::new(guid)),
            (
                SmsgBinderConfirm::decode_body,
                SmsgBinderConfirm::encode_body,
                SmsgBinderConfirm::encoded_body_len,
            ),
        );
        for area in [0, u32::MAX] {
            let mut body = bytes.to_vec();
            body.extend(area.to_le_bytes());
            check(
                ("FULL-GUID-AREA-BOUNDARY", 0x158, false, &body),
                &SmsgPlayerbound::new(Guid::new(guid), area),
                (
                    SmsgPlayerbound::decode_body,
                    SmsgPlayerbound::encode_body,
                    SmsgPlayerbound::encoded_body_len,
                ),
            );
        }
    }
}

#[test]
fn nested_and_primitive_errors_preserve_sources_and_complete_boundary_context() {
    use std::error::Error;
    let movement = MsgMoveTeleportServer::decode_body(&[0]).unwrap_err();
    assert!(matches!(movement, TeleportError::Movement(_)));
    assert!(movement.source().is_some());
    let guid = MsgMoveTeleportAckClient::decode_body(&[0xff]).unwrap_err();
    assert!(matches!(guid, TeleportError::Primitive(_)));
    assert!(guid.source().is_some());
    let mut bytes = fixture("S022-00C7-CS");
    bytes.push(0);
    assert!(matches!(
        MsgMoveTeleportAckClient::decode_body(&bytes),
        Err(TeleportError::Read(ReadError::TrailingBytes {
            offset: 12,
            remaining: 1
        }))
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "successful public decode must produce a valid encodable value"
)]
fn arbitrary<T: Debug + Eq>(bytes: &[u8], codec: Codec<T>) {
    let (decode, encode, length) = codec;
    if let Ok(value) = decode(bytes) {
        let encoded = encode(&value).unwrap();
        assert_eq!(encoded.len(), length(&value).unwrap());
        assert_eq!(decode(&encoded).unwrap(), value);
    }
}
proptest! {
    #[test]
    fn every_decoder_handles_arbitrary_bytes_without_panics(bytes in collection::vec(proptest::num::u8::ANY,0..350)) {
        arbitrary(&bytes,(CmsgWorldTeleport::decode_body,CmsgWorldTeleport::encode_body,CmsgWorldTeleport::encoded_body_len));
        arbitrary(&bytes,(CmsgTeleportToUnit::decode_body,CmsgTeleportToUnit::encode_body,CmsgTeleportToUnit::encoded_body_len));
        arbitrary(&bytes,(NewWorld::decode_body,NewWorld::encode_body,NewWorld::encoded_body_len));
        arbitrary(&bytes,(TransferPending::decode_body,TransferPending::encode_body,TransferPending::encoded_body_len));
        arbitrary(&bytes,(TransferAborted::decode_body,TransferAborted::encode_body,TransferAborted::encoded_body_len));
        arbitrary(&bytes,(MsgMoveTeleportServer::decode_body,MsgMoveTeleportServer::encode_body,MsgMoveTeleportServer::encoded_body_len));
        arbitrary(&bytes,(MsgMoveTeleportCheatClient::decode_body,MsgMoveTeleportCheatClient::encode_body,MsgMoveTeleportCheatClient::encoded_body_len));
        arbitrary(&bytes,(MsgMoveTeleportAckClient::decode_body,MsgMoveTeleportAckClient::encode_body,MsgMoveTeleportAckClient::encoded_body_len));
        arbitrary(&bytes,(MsgMoveTeleportAckServer::decode_body,MsgMoveTeleportAckServer::encode_body,MsgMoveTeleportAckServer::encoded_body_len));
        arbitrary(&bytes,(MsgMoveWorldportAck::decode_body,MsgMoveWorldportAck::encode_body,MsgMoveWorldportAck::encoded_body_len));
        arbitrary(&bytes,(SmsgBindpointupdate::decode_body,SmsgBindpointupdate::encode_body,SmsgBindpointupdate::encoded_body_len));
        arbitrary(&bytes,(SmsgBindzonereply::decode_body,SmsgBindzonereply::encode_body,SmsgBindzonereply::encoded_body_len));
        arbitrary(&bytes,(SmsgPlayerbound::decode_body,SmsgPlayerbound::encode_body,SmsgPlayerbound::encoded_body_len));
        arbitrary(&bytes,(CmsgBinderActivate::decode_body,CmsgBinderActivate::encode_body,CmsgBinderActivate::encoded_body_len));
        arbitrary(&bytes,(SmsgLfgTeleportDenied::decode_body,SmsgLfgTeleportDenied::encode_body,SmsgLfgTeleportDenied::encoded_body_len));
        arbitrary(&bytes,(SmsgBinderConfirm::decode_body,SmsgBinderConfirm::encode_body,SmsgBinderConfirm::encoded_body_len));
        arbitrary(&bytes,(CmsgLfgTeleport::decode_body,CmsgLfgTeleport::encode_body,CmsgLfgTeleport::encoded_body_len));
    }
    #[test]
    fn structured_full_nested_movement_and_raw_scalar_words(guid in proptest::num::u64::ANY, map in proptest::num::u32::ANY, time in proptest::num::u32::ANY, words in proptest::array::uniform4(proptest::num::u32::ANY)) {
        let pos=Vector4::new(words.map(F32Bits::from_bits));
        let info=MovementInfo::try_from(MovementInfoFields {
            flags:MovementFlags::from_bits(0x0620_1200),extra_flags:ExtraMovementFlags::from_bits(0x0420),timestamp:time,position:pos,
            transport:Some(TransportMovement::new(Guid::new(guid),pos,time,0xfe,Some(map))),pitch:Some(F32Bits::from_bits(map)),fall_time:time,
            jump:Some(JumpMovement::new(F32Bits::from_bits(words[0]),F32Bits::from_bits(words[1]),F32Bits::from_bits(words[2]),F32Bits::from_bits(words[3]))),spline_elevation:Some(F32Bits::from_bits(time)),
        }).unwrap();
        let value=MsgMoveTeleportServer::new(Guid::new(guid),info);
        let bytes=value.encode_body().unwrap();assert_eq!(MsgMoveTeleportServer::decode_body(&bytes).unwrap(),value);
        assert_eq!(bytes.len(),value.encoded_body_len().unwrap());
        let value=MsgMoveTeleportAckServer::new(Guid::new(guid),map,info);
        let bytes=value.encode_body().unwrap();assert_eq!(MsgMoveTeleportAckServer::decode_body(&bytes).unwrap(),value);
        assert_eq!(bytes.len(),value.encoded_body_len().unwrap());
        let world=CmsgWorldTeleport::new(time,map,guid,pos);
        let mut expected=time.to_le_bytes().to_vec();expected.extend(map.to_le_bytes());expected.extend(guid.to_le_bytes());
        for word in words {expected.extend(word.to_le_bytes());}
        assert_eq!(world.encode_body().unwrap(),expected);assert_eq!(CmsgWorldTeleport::decode_body(&expected).unwrap(),world);
        let value=TransferPending::new(map,Some(TransferTransport::new(time,map)));
        let bytes=value.encode_body().unwrap();assert_eq!(TransferPending::decode_body(&bytes).unwrap(),value);
        let value=SmsgLfgTeleportDenied::new(map);assert_eq!(value.encode_body().unwrap(),map.to_le_bytes());
        let value=SmsgBindzonereply::new(map,time);let bytes=value.encode_body().unwrap();assert_eq!(SmsgBindzonereply::decode_body(&bytes).unwrap(),value);
    }
}
