//! Public catalog behavior for SPEC-063 GM-administration rows.

use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
};

const GM_ADMIN_ROWS: [(u16, &str, DirectionClaim); 33] = [
    (0x01E6, "CMSG_GM_INVIS", DirectionClaim::Catalogued),
    (0x01E8, "MSG_GM_BIND_OTHER", DirectionClaim::Unresolved),
    (0x01E9, "MSG_GM_SUMMON", DirectionClaim::Unresolved),
    (0x01EF, "MSG_GM_SHOWLABEL", DirectionClaim::Unresolved),
    (
        0x01F9,
        "CMSG_GM_SET_SECURITY_GROUP",
        DirectionClaim::Catalogued,
    ),
    (0x01FA, "CMSG_GM_NUKE", DirectionClaim::Catalogued),
    (0x020F, "CMSG_GM_TEACH", DirectionClaim::Catalogued),
    (
        0x0210,
        "CMSG_GM_CREATE_ITEM_TARGET",
        DirectionClaim::Catalogued,
    ),
    (0x0226, "CMSG_GM_VISION", DirectionClaim::Catalogued),
    (0x0228, "CMSG_GM_SILENCE", DirectionClaim::Catalogued),
    (0x0229, "CMSG_GM_REVEALTO", DirectionClaim::Catalogued),
    (0x022A, "CMSG_GM_RESURRECT", DirectionClaim::Catalogued),
    (0x022B, "CMSG_GM_SUMMONMOB", DirectionClaim::Catalogued),
    (0x022C, "CMSG_GM_MOVECORPSE", DirectionClaim::Catalogued),
    (0x022D, "CMSG_GM_FREEZE", DirectionClaim::Catalogued),
    (0x022E, "CMSG_GM_UBERINVIS", DirectionClaim::Catalogued),
    (
        0x022F,
        "CMSG_GM_REQUEST_PLAYER_INFO",
        DirectionClaim::Catalogued,
    ),
    (0x0230, "SMSG_GM_PLAYER_INFO", DirectionClaim::NotIndicated),
    (0x026E, "MSG_GM_ACCOUNT_ONLINE", DirectionClaim::Unresolved),
    (0x02AD, "MSG_DEV_SHOWLABEL", DirectionClaim::Unresolved),
    (0x02E5, "CMSG_GM_UNTEACH", DirectionClaim::Catalogued),
    (0x030F, "CMSG_GM_NUKE_ACCOUNT", DirectionClaim::Catalogued),
    (0x0310, "MSG_GM_DESTROY_CORPSE", DirectionClaim::Unresolved),
    (
        0x0311,
        "CMSG_GM_DESTROY_ONLINE_CORPSE",
        DirectionClaim::Catalogued,
    ),
    (
        0x033C,
        "MSG_GM_RESETINSTANCELIMIT",
        DirectionClaim::Unresolved,
    ),
    (0x03B4, "MSG_GM_GEARRATING", DirectionClaim::Unresolved),
    (0x03CB, "CMSG_GM_UNSQUELCH", DirectionClaim::Catalogued),
    (
        0x03FA,
        "CMSG_GM_CHARACTER_RESTORE",
        DirectionClaim::Catalogued,
    ),
    (0x03FB, "CMSG_GM_CHARACTER_SAVE", DirectionClaim::Catalogued),
    (
        0x040F,
        "MSG_GM_CHANGE_ARENA_RATING",
        DirectionClaim::Unresolved,
    ),
    (
        0x04C4,
        "CMSG_GM_GRANT_ACHIEVEMENT",
        DirectionClaim::Catalogued,
    ),
    (
        0x04C6,
        "CMSG_GM_SET_CRITERIA_FOR_PLAYER",
        DirectionClaim::Catalogued,
    ),
    (0x0507, "CMSG_GM_NUKE_CHARACTER", DirectionClaim::Catalogued),
];

#[test]
fn gm_administration_rows_remain_catalogued_without_payload_codecs() {
    for (opcode, name, client_claim) in GM_ADMIN_ROWS {
        if client_claim == DirectionClaim::Unresolved {
            assert_unresolved_msg(opcode, name);
        } else if name.starts_with("SMSG_") {
            assert_catalogued_server(opcode, name);
        } else {
            assert_catalogued_client(opcode, name);
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "each SPEC-063 fixture value must remain in the public catalog"
)]
fn assert_catalogued_record(
    opcode: u16,
    name: &str,
    client_claim: DirectionClaim,
    server_claim: DirectionClaim,
) {
    let info = opcode_info(u32::from(opcode)).unwrap();
    assert_eq!(info.canonical_name(), name, "{opcode:#06X}");
    assert_eq!(
        info.codec_status(),
        CodecStatus::Unimplemented,
        "{opcode:#06X}"
    );
    assert_eq!(
        info.direction().client_to_server(),
        client_claim,
        "client direction for {opcode:#06X}"
    );
    assert_eq!(
        info.direction().server_to_client(),
        server_claim,
        "server direction for {opcode:#06X}"
    );
}

fn assert_catalogued_client(opcode: u16, name: &str) {
    assert_catalogued_record(
        opcode,
        name,
        DirectionClaim::Catalogued,
        DirectionClaim::NotIndicated,
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Client(raw),
            direction: PacketDirection::ClientToServer,
            ..
        }) if raw.value() == u32::from(opcode)
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(opcode)),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ServerToClient,
            ..
        })
    ));
}

fn assert_catalogued_server(opcode: u16, name: &str) {
    assert_catalogued_record(
        opcode,
        name,
        DirectionClaim::NotIndicated,
        DirectionClaim::Catalogued,
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(opcode)),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Server(raw),
            direction: PacketDirection::ServerToClient,
            ..
        }) if raw.value() == opcode
    ));
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
        Err(OpcodeError::WrongDirection {
            direction: PacketDirection::ClientToServer,
            ..
        })
    ));
}

fn assert_unresolved_msg(opcode: u16, name: &str) {
    assert_catalogued_record(
        opcode,
        name,
        DirectionClaim::Unresolved,
        DirectionClaim::Unresolved,
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
        Err(OpcodeError::DirectionUnresolved {
            opcode: OpcodeValue::Client(raw),
            direction: PacketDirection::ClientToServer,
            ..
        }) if raw.value() == u32::from(opcode)
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(opcode)),
        Err(OpcodeError::DirectionUnresolved {
            opcode: OpcodeValue::Server(raw),
            direction: PacketDirection::ServerToClient,
            ..
        }) if raw.value() == opcode
    ));
}
