//! Partial SPEC-017 public fixture tests: UI-time bodies only.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::framing::{PreparedClientFrame, PreparedServerFrame};
use wrath_protocol::world::messages::query::{
    CmsgWorldStateUiTimerUpdate, QueryError, SmsgWorldStateUiTimerUpdate,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[test]
fn ui_time_request_is_exactly_empty() {
    let message = CmsgWorldStateUiTimerUpdate::new();
    assert_eq!(CmsgWorldStateUiTimerUpdate::OPCODE, 0x04F6);
    assert_eq!(
        CmsgWorldStateUiTimerUpdate::decode_body(&[]).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len().unwrap(), 0);
    assert_eq!(message.encode_body().unwrap(), []);
    for bytes in [&[0x00][..], &[0xF6, 0x04][..]] {
        assert!(matches!(
            CmsgWorldStateUiTimerUpdate::decode_body(bytes),
            Err(QueryError::Read(ReadError::TrailingBytes { offset: 0, remaining })) if remaining == bytes.len()
        ));
    }
    let frame = PreparedClientFrame::new(
        ClientOpcode::new(CmsgWorldStateUiTimerUpdate::OPCODE),
        &message.encode_body().unwrap(),
    )
    .unwrap();
    assert_eq!(frame.as_bytes(), [0x00, 0x04, 0xF6, 0x04, 0x00, 0x00]);
}

#[test]
fn ui_time_response_reads_and_writes_independent_literal() {
    let bytes = [0x78, 0x56, 0x34, 0x12];
    let saved = include_str!("fixtures/spec_017/ui-time-response.hex");
    assert_eq!(saved.trim(), "78 56 34 12");
    assert_eq!(SmsgWorldStateUiTimerUpdate::OPCODE, 0x04F7);
    let decoded = SmsgWorldStateUiTimerUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded.time(), 0x1234_5678);
    let separate = SmsgWorldStateUiTimerUpdate::try_new(0x1234_5678).unwrap();
    assert_eq!(separate.encode_body().unwrap(), bytes);
    assert_eq!(separate.encoded_body_len().unwrap(), 4);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                SmsgWorldStateUiTimerUpdate::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgWorldStateUiTimerUpdate::decode_body(&[0x78, 0x56, 0x34, 0x12, 0xEE]),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 4,
            remaining: 1
        }))
    ));
    for time in [0, 1, u32::MAX] {
        let message = SmsgWorldStateUiTimerUpdate::try_new(time).unwrap();
        assert_eq!(
            SmsgWorldStateUiTimerUpdate::decode_body(&time.to_le_bytes()).unwrap(),
            message
        );
        assert_eq!(message.encode_body().unwrap(), time.to_le_bytes());
    }
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgWorldStateUiTimerUpdate::OPCODE),
        &separate.encode_body().unwrap(),
    )
    .unwrap();
    assert_eq!(
        frame.as_bytes(),
        [0x00, 0x06, 0xF7, 0x04, 0x78, 0x56, 0x34, 0x12]
    );
}

proptest! {
    #[test]
    fn ui_time_arbitrary_input_never_decodes_wrong_length(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..64)) {
        let result = SmsgWorldStateUiTimerUpdate::decode_body(&bytes);
        prop_assert_eq!(result.is_ok(), bytes.len() == 4);
    }
    #[test]
    fn ui_time_all_u32_words_preserved(word in proptest::prelude::any::<u32>()) {
        let message = SmsgWorldStateUiTimerUpdate::try_new(word).unwrap();
        prop_assert_eq!(message.encode_body().unwrap(), word.to_le_bytes());
        prop_assert_eq!(SmsgWorldStateUiTimerUpdate::decode_body(&word.to_le_bytes()).unwrap(), message);
    }
}
