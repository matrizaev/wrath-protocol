//! SPEC-068 typed dispatch coverage for admitted SPEC-065 client messages.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::framing::{ClientWorldMessage, WorldDecodeLimits, decode_client_body};
use wrath_protocol::world::opcode::ClientOpcode;

struct Fixture {
    opcode: u32,
    name: &'static str,
    bytes: &'static str,
}

const FIXTURES: &[Fixture] = &[
    Fixture {
        opcode: 0x0508,
        name: "set-allow-low-level-raid1-0",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid1-0.hex"),
    },
    Fixture {
        opcode: 0x0508,
        name: "set-allow-low-level-raid1-1",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid1-1.hex"),
    },
    Fixture {
        opcode: 0x0508,
        name: "set-allow-low-level-raid1-raw-80",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid1-raw-80.hex"),
    },
    Fixture {
        opcode: 0x0508,
        name: "set-allow-low-level-raid1-raw-ff",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid1-raw-ff.hex"),
    },
    Fixture {
        opcode: 0x0509,
        name: "set-allow-low-level-raid2-0",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid2-0.hex"),
    },
    Fixture {
        opcode: 0x0509,
        name: "set-allow-low-level-raid2-1",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid2-1.hex"),
    },
    Fixture {
        opcode: 0x0509,
        name: "set-allow-low-level-raid2-raw-80",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid2-raw-80.hex"),
    },
    Fixture {
        opcode: 0x0509,
        name: "set-allow-low-level-raid2-raw-ff",
        bytes: include_str!("fixtures/spec_065/set-allow-low-level-raid2-raw-ff.hex"),
    },
];

#[expect(
    clippy::expect_used,
    reason = "checked-in independent hexadecimal fixture literals are valid"
)]
fn fixture_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x0508 => matches!(message, ClientWorldMessage::SetAllowLowLevelRaid1(_)),
        0x0509 => matches!(message, ClientWorldMessage::SetAllowLowLevelRaid2(_)),
        _ => false,
    }
}

#[test]
fn admitted_legacy_service_client_directions_route_all_raw_fixture_values() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for case in FIXTURES {
        let opcode = ClientOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-065 body routes through canonical owner");
        assert!(variant_matches(case.opcode, &decoded), "{}", case.name);
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-065 client body encodes"),
            body,
            "{}",
            case.name
        );
    }
}

proptest! {
    #[test]
    fn arbitrary_legacy_service_client_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..64)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x0508, 0x0509] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
    }
}
