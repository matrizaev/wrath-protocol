//! SPEC-058 public tests for opaque Warden outer-body codecs.

use proptest::collection::vec;
use proptest::prelude::any;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::world::messages::warden::{CmsgWardenData, SmsgWardenData};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[test]
fn smsg_warden_data_preserves_independent_opaque_body_literals() {
    let opcode: u16 = SmsgWardenData::OPCODE;
    assert_eq!(opcode, 0x02E6);

    let cases: [(&str, &str, &[u8]); 3] = [
        (
            "empty",
            include_str!("fixtures/spec_058/smsg-empty.hex"),
            &[],
        ),
        (
            "zero byte",
            include_str!("fixtures/spec_058/smsg-zero.hex"),
            &[0x00],
        ),
        (
            "mixed and high-bit bytes",
            include_str!("fixtures/spec_058/smsg-mixed.hex"),
            &[0x00, 0x7F, 0x80, 0xFF, 0x00],
        ),
    ];

    for (label, text, expected) in cases {
        let bytes = fixture(text);
        assert_eq!(bytes, expected, "{label} fixture literal");

        let decoded = SmsgWardenData::decode_body(&bytes).unwrap();
        assert_eq!(decoded.encrypted_data(), expected, "{label} decoded bytes");
        assert_eq!(
            decoded.encoded_body_len().unwrap(),
            expected.len(),
            "{label}"
        );
        assert_eq!(decoded.encode_body().unwrap(), expected, "{label}");

        let constructed = SmsgWardenData::new(expected.to_vec());
        assert_eq!(
            constructed.encrypted_data(),
            expected,
            "{label} constructed bytes"
        );
        assert_eq!(
            constructed.encode_body().unwrap(),
            expected,
            "{label} write bytes"
        );
        assert_eq!(
            constructed.encoded_body_len().unwrap(),
            expected.len(),
            "{label} length"
        );

        for end in 0..bytes.len() {
            let prefix = bytes.get(..end).unwrap();
            let prefix_message = SmsgWardenData::decode_body(prefix).unwrap();
            assert_eq!(
                prefix_message.encrypted_data(),
                prefix,
                "{label} prefix {end}"
            );
        }

        let mut appended = bytes.clone();
        appended.push(0xA5);
        let appended_message = SmsgWardenData::decode_body(&appended).unwrap();
        assert_eq!(
            appended_message.encrypted_data(),
            appended,
            "{label} remainder"
        );
    }
}

#[test]
fn cmsg_warden_data_preserves_independent_opaque_body_literals() {
    let opcode: u32 = CmsgWardenData::OPCODE;
    assert_eq!(opcode, 0x02E7);

    let cases: [(&str, &str, &[u8]); 3] = [
        (
            "empty",
            include_str!("fixtures/spec_058/cmsg-empty.hex"),
            &[],
        ),
        (
            "zero byte",
            include_str!("fixtures/spec_058/cmsg-zero.hex"),
            &[0x00],
        ),
        (
            "mixed and high-bit bytes",
            include_str!("fixtures/spec_058/cmsg-mixed.hex"),
            &[0x00, 0x7F, 0x80, 0xFF, 0x00],
        ),
    ];

    for (label, text, expected) in cases {
        let bytes = fixture(text);
        assert_eq!(bytes, expected, "{label} fixture literal");

        let decoded = CmsgWardenData::decode_body(&bytes).unwrap();
        assert_eq!(decoded.encrypted_data(), expected, "{label} decoded bytes");
        assert_eq!(
            decoded.encoded_body_len().unwrap(),
            expected.len(),
            "{label}"
        );
        assert_eq!(decoded.encode_body().unwrap(), expected, "{label}");

        let constructed = CmsgWardenData::new(expected.to_vec());
        assert_eq!(
            constructed.encrypted_data(),
            expected,
            "{label} constructed bytes"
        );
        assert_eq!(
            constructed.encode_body().unwrap(),
            expected,
            "{label} write bytes"
        );
        assert_eq!(
            constructed.encoded_body_len().unwrap(),
            expected.len(),
            "{label} length"
        );

        for end in 0..bytes.len() {
            let prefix = bytes.get(..end).unwrap();
            let prefix_message = CmsgWardenData::decode_body(prefix).unwrap();
            assert_eq!(
                prefix_message.encrypted_data(),
                prefix,
                "{label} prefix {end}"
            );
        }

        let mut appended = bytes.clone();
        appended.push(0xA5);
        let appended_message = CmsgWardenData::decode_body(&appended).unwrap();
        assert_eq!(
            appended_message.encrypted_data(),
            appended,
            "{label} remainder"
        );
    }
}

proptest! {
    #[test]
    fn smsg_warden_data_preserves_arbitrary_remainders(bytes in vec(any::<u8>(), 0_usize..4096)) {
        let expected_len = bytes.len();
        let decoded = SmsgWardenData::decode_body(&bytes).unwrap();
        prop_assert_eq!(decoded.encrypted_data(), bytes.as_slice());
        let encoded = decoded.encode_body().unwrap();
        prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        prop_assert_eq!(decoded.encoded_body_len().unwrap(), expected_len);
    }

    #[test]
    fn cmsg_warden_data_preserves_arbitrary_remainders(bytes in vec(any::<u8>(), 0_usize..4096)) {
        let expected_len = bytes.len();
        let decoded = CmsgWardenData::decode_body(&bytes).unwrap();
        prop_assert_eq!(decoded.encrypted_data(), bytes.as_slice());
        let encoded = decoded.encode_body().unwrap();
        prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        prop_assert_eq!(decoded.encoded_body_len().unwrap(), expected_len);
    }
}
