use std::fmt::Debug;

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, proptest};

use super::support::{
    CodecStatus, ServerOpcode, SmsgCorpseNotInInstance, SmsgGroupActionThrottled,
    SmsgGroupDestroyed, SmsgGroupUninvite, SmsgRaidReadyCheckError, SmsgResetFailedNotify, fixture,
    resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in independent empty-body fixtures must decode and encode"
)]
fn check_empty_server_codec<T, E>(
    opcode: u16,
    body: &[u8],
    decode: fn(&[u8]) -> Result<T, E>,
    encode: fn(T) -> Result<Vec<u8>, E>,
    body_len: fn(T) -> usize,
) where
    T: Copy + Debug + Eq,
    E: Debug,
{
    assert!(
        body.is_empty(),
        "independent empty-body fixture must be zero bytes"
    );
    let info = resolve_server_opcode(ServerOpcode::new(opcode)).unwrap();
    assert_eq!(info.codec_status(), CodecStatus::Implemented);

    let message = decode(body).unwrap();
    assert_eq!(body_len(message), 0);
    assert_eq!(encode(message).unwrap(), body);
    assert!(
        decode(&[0]).is_err(),
        "complete-body decoder rejects suffix"
    );
}

fn empty_body_matches_input<T, E>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, E>,
    encode: fn(T) -> Result<Vec<u8>, E>,
    body_len: fn(T) -> usize,
) -> bool
where
    T: Copy,
{
    match decode(input) {
        Ok(message) => {
            input.is_empty()
                && body_len(message) == 0
                && encode(message).is_ok_and(|body| body.as_slice() == input)
        }
        Err(_) => !input.is_empty(),
    }
}

#[test]
fn active_empty_group_messages_have_exact_zero_byte_bodies() {
    check_empty_server_codec(
        SmsgGroupUninvite::OPCODE,
        &fixture(include_str!(
            "../fixtures/spec_042/group-uninvite-empty.hex"
        )),
        SmsgGroupUninvite::decode_body,
        SmsgGroupUninvite::encode_body,
        SmsgGroupUninvite::encoded_body_len,
    );
    check_empty_server_codec(
        SmsgGroupDestroyed::OPCODE,
        &fixture(include_str!(
            "../fixtures/spec_042/group-destroyed-empty.hex"
        )),
        SmsgGroupDestroyed::decode_body,
        SmsgGroupDestroyed::encode_body,
        SmsgGroupDestroyed::encoded_body_len,
    );
    check_empty_server_codec(
        SmsgResetFailedNotify::OPCODE,
        &fixture(include_str!(
            "../fixtures/spec_042/reset-failed-notify-empty.hex"
        )),
        SmsgResetFailedNotify::decode_body,
        SmsgResetFailedNotify::encode_body,
        SmsgResetFailedNotify::encoded_body_len,
    );
    check_empty_server_codec(
        SmsgRaidReadyCheckError::OPCODE,
        &fixture(include_str!(
            "../fixtures/spec_042/raid-ready-check-error-empty.hex"
        )),
        SmsgRaidReadyCheckError::decode_body,
        SmsgRaidReadyCheckError::encode_body,
        SmsgRaidReadyCheckError::encoded_body_len,
    );
    check_empty_server_codec(
        SmsgGroupActionThrottled::OPCODE,
        &fixture(include_str!(
            "../fixtures/spec_042/group-action-throttled-empty.hex"
        )),
        SmsgGroupActionThrottled::decode_body,
        SmsgGroupActionThrottled::encode_body,
        SmsgGroupActionThrottled::encoded_body_len,
    );
    check_empty_server_codec(
        SmsgCorpseNotInInstance::OPCODE,
        &fixture(include_str!(
            "../fixtures/spec_042/corpse-not-in-instance-empty.hex"
        )),
        SmsgCorpseNotInInstance::decode_body,
        SmsgCorpseNotInInstance::encode_body,
        SmsgCorpseNotInInstance::encoded_body_len,
    );
}

proptest! {
    #[test]
    fn active_empty_group_decoders_handle_arbitrary_input(bytes in collection::vec(any::<u8>(), 0..128)) {
        prop_assert!(empty_body_matches_input(
            &bytes,
            SmsgGroupUninvite::decode_body,
            SmsgGroupUninvite::encode_body,
            SmsgGroupUninvite::encoded_body_len,
        ));
        prop_assert!(empty_body_matches_input(
            &bytes,
            SmsgGroupDestroyed::decode_body,
            SmsgGroupDestroyed::encode_body,
            SmsgGroupDestroyed::encoded_body_len,
        ));
        prop_assert!(empty_body_matches_input(
            &bytes,
            SmsgResetFailedNotify::decode_body,
            SmsgResetFailedNotify::encode_body,
            SmsgResetFailedNotify::encoded_body_len,
        ));
        prop_assert!(empty_body_matches_input(
            &bytes,
            SmsgRaidReadyCheckError::decode_body,
            SmsgRaidReadyCheckError::encode_body,
            SmsgRaidReadyCheckError::encoded_body_len,
        ));
        prop_assert!(empty_body_matches_input(
            &bytes,
            SmsgGroupActionThrottled::decode_body,
            SmsgGroupActionThrottled::encode_body,
            SmsgGroupActionThrottled::encoded_body_len,
        ));
        prop_assert!(empty_body_matches_input(
            &bytes,
            SmsgCorpseNotInInstance::decode_body,
            SmsgCorpseNotInInstance::encode_body,
            SmsgCorpseNotInInstance::encoded_body_len,
        ));
    }
}
