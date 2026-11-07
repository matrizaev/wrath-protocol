//! Manifest-driven SPEC-020 movement-control dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and independent owner fixtures are checked-in test data"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";
const PREFIX: &str = "wrath_protocol::world::messages::movement_control::";

struct Case {
    opcode: u16,
    direction: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture: &'static str,
}

fn add(
    cases: &mut Vec<Case>,
    opcodes: &[u16],
    direction: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture: &'static str,
) {
    cases.extend(opcodes.iter().map(|opcode| Case {
        opcode: *opcode,
        direction,
        payload,
        variant,
        fixture,
    }));
}

fn client_cases() -> Vec<Case> {
    let mut cases = Vec::with_capacity(32);
    add(
        &mut cases,
        &[0x00B6, 0x02CA, 0x02D1, 0x0346, 0x038D],
        "C2S",
        "CmsgMovementEvent",
        "MovementEvent",
        "movement.hex",
    );
    add(
        &mut cases,
        &[0x00E9, 0x00EB, 0x00F0, 0x04CF, 0x04D1],
        "C2S",
        "CmsgCounterAck",
        "CounterAck",
        "counter-ack.hex",
    );
    add(
        &mut cases,
        &[
            0x00E3, 0x00E5, 0x00E7, 0x00F6, 0x02CF, 0x02D0, 0x02DB, 0x02DD, 0x02DF, 0x0340, 0x0345,
            0x0382, 0x0384, 0x0517,
        ],
        "C2S",
        "CmsgScalarAck",
        "ScalarAck",
        "pitch-rate-ack.hex",
    );
    add(
        &mut cases,
        &[0x045D],
        "C2S",
        "CmsgForcePitchRateChangeAck",
        "ForcePitchRateChangeAck",
        "pitch-rate-ack.hex",
    );
    add(
        &mut cases,
        &[0x02CE],
        "C2S",
        "CmsgMoveTimeSkipped",
        "MoveTimeSkipped",
        "transition-control.hex",
    );
    add(
        &mut cases,
        &[0x00E0],
        "C2S",
        "CmsgMoveCharmPortCheat",
        "CharmPortCheat",
        "charm-port.hex",
    );
    add(
        &mut cases,
        &[0x00E1],
        "C2S",
        "CmsgMoveSetRawPosition",
        "MoveSetRawPosition",
        "raw-position.hex",
    );
    add(
        &mut cases,
        &[0x0194],
        "C2S",
        "CmsgQuestlogRemoveQuest",
        "QuestlogRemoveQuest",
        "quest-remove.hex",
    );
    add(
        &mut cases,
        &[0x0257],
        "C2S",
        "CmsgAuctionRemoveItem",
        "AuctionRemoveItem",
        "auction-remove.hex",
    );
    add(
        &mut cases,
        &[0x026A],
        "C2S",
        "CmsgSetActiveMover",
        "SetActiveMover",
        "active-mover.hex",
    );
    add(
        &mut cases,
        &[0x048A],
        "C2S",
        "CmsgRemoveGlyph",
        "RemoveGlyph",
        "glyph-remove.hex",
    );
    cases
}

fn server_update_cases() -> Vec<Case> {
    let mut cases = Vec::with_capacity(42);
    add(
        &mut cases,
        &[
            0x00B6, 0x00D9, 0x00EC, 0x00ED, 0x00F7, 0x02B0, 0x02B1, 0x0341, 0x0342, 0x03AD, 0x04D2,
        ],
        "S2C",
        "SmsgMovementUpdate",
        "SmsgMovementUpdate",
        "movement.hex",
    );
    add(
        &mut cases,
        &[
            0x00DE, 0x00DF, 0x00E8, 0x00EA, 0x00F2, 0x00F3, 0x00F4, 0x00F5, 0x0343, 0x0344, 0x04CE,
            0x04D0,
        ],
        "S2C",
        "SmsgCounterCommand",
        "SmsgCounterCommand",
        "transition-control.hex",
    );
    add(
        &mut cases,
        &[
            0x00E4, 0x00E6, 0x02DA, 0x02DC, 0x02DE, 0x0381, 0x0383, 0x045C, 0x0516,
        ],
        "S2C",
        "SmsgRateCommand",
        "SmsgRateCommand",
        "rate-command.hex",
    );
    add(
        &mut cases,
        &[0x00E2],
        "S2C",
        "SmsgForceRunSpeedChange",
        "SmsgForceRunSpeedChange",
        "run-command.hex",
    );
    add(
        &mut cases,
        &[
            0x00CD, 0x00CF, 0x00D1, 0x00D3, 0x00D5, 0x00D8, 0x037E, 0x0380, 0x045B,
        ],
        "S2C",
        "SmsgRateUpdate",
        "SmsgRateUpdate",
        "collision-height-update.hex",
    );
    cases
}

fn server_control_cases() -> Vec<Case> {
    let mut cases = Vec::with_capacity(7);
    add(
        &mut cases,
        &[0x0159],
        "S2C",
        "SmsgClientControlUpdate",
        "SmsgClientControlUpdate",
        "client-control.hex",
    );
    add(
        &mut cases,
        &[0x0319],
        "S2C",
        "SmsgMoveTimeSkipped",
        "SmsgMoveTimeSkipped",
        "transition-control.hex",
    );
    add(
        &mut cases,
        &[0x033E],
        "S2C",
        "SmsgMoveSetCanTransitionBetweenSwimAndFly",
        "SmsgMoveSetCanTransitionBetweenSwimAndFly",
        "transition-control.hex",
    );
    add(
        &mut cases,
        &[0x033F],
        "S2C",
        "SmsgMoveUnsetCanTransitionBetweenSwimAndFly",
        "SmsgMoveUnsetCanTransitionBetweenSwimAndFly",
        "transition-control.hex",
    );
    add(
        &mut cases,
        &[0x0518],
        "S2C",
        "SmsgMoveSetCollisionHgt",
        "SmsgMoveSetCollisionHgt",
        "collision-height-update.hex",
    );
    add(
        &mut cases,
        &[0x00EF],
        "S2C",
        "SmsgMoveKnockBack",
        "SmsgMoveKnockBack",
        "knockback-command.hex",
    );
    add(
        &mut cases,
        &[0x00F1],
        "S2C",
        "SmsgMoveKnockBackBroadcast",
        "SmsgMoveKnockBackBroadcast",
        "knockback-update.hex",
    );
    cases
}

fn server_cases() -> Vec<Case> {
    let mut cases = server_update_cases();
    cases.extend(server_control_cases());
    cases
}

fn cases() -> Vec<Case> {
    let mut cases = client_cases();
    cases.extend(server_cases());
    cases
}

fn fixture_hex(name: &str) -> Option<&'static str> {
    match name {
        "active-mover.hex" => Some(include_str!("fixtures/spec_020/active-mover.hex")),
        "auction-remove.hex" => Some(include_str!("fixtures/spec_020/auction-remove.hex")),
        "charm-port.hex" => Some(include_str!("fixtures/spec_020/charm-port.hex")),
        "client-control.hex" => Some(include_str!("fixtures/spec_020/client-control.hex")),
        "collision-height-update.hex" => Some(include_str!(
            "fixtures/spec_020/collision-height-update.hex"
        )),
        "counter-ack.hex" => Some(include_str!("fixtures/spec_020/counter-ack.hex")),
        "glyph-remove.hex" => Some(include_str!("fixtures/spec_020/glyph-remove.hex")),
        "knockback-command.hex" => Some(include_str!("fixtures/spec_020/knockback-command.hex")),
        "knockback-update.hex" => Some(include_str!("fixtures/spec_020/knockback-update.hex")),
        "movement.hex" => Some(include_str!("fixtures/spec_020/movement.hex")),
        "pitch-rate-ack.hex" => Some(include_str!("fixtures/spec_020/pitch-rate-ack.hex")),
        "quest-remove.hex" => Some(include_str!("fixtures/spec_020/quest-remove.hex")),
        "rate-command.hex" => Some(include_str!("fixtures/spec_020/rate-command.hex")),
        "raw-position.hex" => Some(include_str!("fixtures/spec_020/raw-position.hex")),
        "run-command.hex" => Some(include_str!("fixtures/spec_020/run-command.hex")),
        "transition-control.hex" => Some(include_str!("fixtures/spec_020/transition-control.hex")),
        _ => None,
    }
}

fn fixture_bytes(name: &str) -> Vec<u8> {
    fixture_hex(name)
        .expect("fixture name is listed in SPEC-020 manifest cases")
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_020_manifest_direction_dispatches_its_owner_fixture() {
    let cases = cases();
    assert_eq!(cases.len(), 81);
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split('\t').collect()).collect();
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for case in cases {
        let opcode_text = format!("0x{:04X}", case.opcode);
        let matching: Vec<_> = rows
            .iter()
            .filter(|row| {
                row.len() == 10
                    && row[2] == opcode_text
                    && row[3] == case.direction
                    && row[6] == "SPEC-020"
            })
            .collect();
        assert_eq!(
            matching.len(),
            1,
            "SPEC-020 {opcode_text} {}",
            case.direction
        );
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], format!("{PREFIX}{}", case.payload));
        let expected_variant = if case.direction == "C2S" {
            format!(
                "wrath_protocol::world::framing::ClientWorldMessage::{}",
                case.variant
            )
        } else {
            format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{}",
                case.variant
            )
        };
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(
            row[9],
            format!("{}@tests/fixtures/spec_020/{}", case.fixture, case.fixture)
        );

        let body = fixture_bytes(case.fixture);
        if case.direction == "C2S" {
            let opcode = ClientOpcode::new(u32::from(case.opcode));
            let message = decode_client_body(opcode, &body, &limits)
                .expect("manifest client movement-control fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("client movement-control message encodes"),
                body
            );
        } else {
            let opcode = ServerOpcode::new(case.opcode);
            let message = decode_server_body(opcode, &body, &limits, &context)
                .expect("manifest server movement-control fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("server movement-control message encodes"),
                body
            );
        }
    }
}
