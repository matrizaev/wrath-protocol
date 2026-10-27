//! Public catalog and direction-resolution checks for SPEC-067.

use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
};

#[test]
fn umsg_catalog_rows_retain_metadata_and_reject_both_unresolved_directions() {
    let rows: [(u16, &str); 4] = [
        (0x0080, "UMSG_UPDATE_GROUP_MEMBERS"),
        (0x0094, "UMSG_UPDATE_GUILD"),
        (0x02C0, "UMSG_DELETE_GUILD_CHARTER"),
        (0x04FE, "UMSG_UPDATE_GROUP_INFO"),
    ];

    for (opcode, canonical_name) in rows {
        let raw_client_opcode = u32::from(opcode);
        let info = opcode_info(raw_client_opcode).unwrap();
        assert_eq!(info.opcode(), opcode);
        assert_eq!(info.canonical_name(), canonical_name);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Unresolved
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Unresolved
        );
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);

        assert!(
            matches!(
                resolve_client_opcode(ClientOpcode::new(raw_client_opcode)),
                Err(OpcodeError::DirectionUnresolved {
                    opcode: OpcodeValue::Client(raw),
                    canonical_name: actual_name,
                    direction: PacketDirection::ClientToServer,
                }) if raw.value() == raw_client_opcode && actual_name == canonical_name
            ),
            "client-to-server resolver must preserve unresolved catalog metadata for {opcode:#06X}"
        );
        assert!(
            matches!(
                resolve_server_opcode(ServerOpcode::new(opcode)),
                Err(OpcodeError::DirectionUnresolved {
                    opcode: OpcodeValue::Server(raw),
                    canonical_name: actual_name,
                    direction: PacketDirection::ServerToClient,
                }) if raw.value() == opcode && actual_name == canonical_name
            ),
            "server-to-client resolver must preserve unresolved catalog metadata for {opcode:#06X}"
        );
    }
}
