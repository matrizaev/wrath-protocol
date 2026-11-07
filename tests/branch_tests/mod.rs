use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::envelope::server_payload::{ServerPayloadError, ServerWorldPayload};
use wrath_protocol::world::envelope::{EnvelopeError, SmsgMultiplePackets};
use wrath_protocol::world::framing::PreparedServerFrame;
use wrath_protocol::world::messages::authentication::{
    AuthResponseBody, AuthSuccess, AuthenticationError, SmsgAuthResponse,
};
use wrath_protocol::world::messages::channel::{ChannelNotification, SmsgChannelNotify};
use wrath_protocol::world::messages::client_settings::SmsgTutorialFlags;
use wrath_protocol::world::messages::combat_log::SmsgDispelFailed;
use wrath_protocol::world::messages::group::SmsgRaidReadyCheckConfirm;
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::social::{SmsgContactList, SmsgSetPlayerDeclinedNamesResult};
use wrath_protocol::world::messages::spell_cast::{
    CastFailureTail, SmsgCastFailed, SmsgPetCastFailed, SpellId,
};
use wrath_protocol::world::messages::transfer::{
    SmsgTransferPending, TeleportError, TransferTransport,
};
use wrath_protocol::world::opcode::ServerOpcode;

use super::fixture;

#[test]
fn cast_failure_optional_words_own_all_suffix_bytes() {
    let no_tail = CastFailureTail::None;
    let one_tail = CastFailureTail::One(0x4D);
    let two_tails = CastFailureTail::Two {
        first: 0x4D,
        second: 0x5566_7788,
    };
    let literals = [
        include_str!("../fixtures/spec_068/smsg-multiple-packets-cast-failed-no-tail.hex"),
        include_str!("../fixtures/spec_068/smsg-multiple-packets-cast-failed-one-tail.hex"),
        include_str!("../fixtures/spec_068/smsg-multiple-packets-cast-failed-two-tails.hex"),
        include_str!("../fixtures/spec_068/smsg-multiple-packets-pet-cast-failed-no-tail.hex"),
        include_str!("../fixtures/spec_068/smsg-multiple-packets-pet-cast-failed-one-tail.hex"),
        include_str!("../fixtures/spec_068/smsg-multiple-packets-pet-cast-failed-two-tails.hex"),
    ];
    let payloads = [
        ServerWorldPayload::SmsgCastFailed(
            SmsgCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), 0x66, no_tail)
                .expect("raw cast-failure values are representable"),
        ),
        ServerWorldPayload::SmsgCastFailed(
            SmsgCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), 0x66, one_tail)
                .expect("raw cast-failure values are representable"),
        ),
        ServerWorldPayload::SmsgCastFailed(
            SmsgCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), 0x66, two_tails)
                .expect("raw cast-failure values are representable"),
        ),
        ServerWorldPayload::SmsgPetCastFailed(
            SmsgPetCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), 0x66, no_tail)
                .expect("raw pet-cast-failure values are representable"),
        ),
        ServerWorldPayload::SmsgPetCastFailed(
            SmsgPetCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), 0x66, one_tail)
                .expect("raw pet-cast-failure values are representable"),
        ),
        ServerWorldPayload::SmsgPetCastFailed(
            SmsgPetCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), 0x66, two_tails)
                .expect("raw pet-cast-failure values are representable"),
        ),
    ];

    for (literal, payload) in literals.into_iter().zip(payloads) {
        let bytes = fixture(literal);
        let decoded = SmsgMultiplePackets::decode_body(&bytes)
            .expect("cast-failure remainder-selected branch decodes");
        assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("cast-failure branch encodes exact bytes"),
            bytes
        );
        assert!(matches!(
            SmsgMultiplePackets::try_new(vec![
                vec![payload.clone()],
                vec![ServerWorldPayload::SmsgLogoutComplete(
                    SmsgLogoutComplete::new(),
                )],
            ]),
            Err(EnvelopeError::SuffixConsumerNotLast { opcode, .. })
                if opcode == payload.opcode()
        ));
        assert!(matches!(
            SmsgMultiplePackets::try_new(vec![vec![payload], Vec::new()]),
            Err(EnvelopeError::SuffixConsumerNotLast { .. })
        ));
    }

    let suffix = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-cast-failed-two-tails-with-suffix.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&suffix),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgCastFailed::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::SpellCast(
                wrath_protocol::world::messages::spell_cast::SpellCastError::Read(
                    ReadError::TrailingBytes {
                        offset: 16,
                        remaining: 2,
                    }
                )
            ))
    ));
}

#[test]
fn channel_notification_suffix_and_fixed_branches_are_distinct() {
    let channel_name =
        WireCString::try_from_bytes(b"x").expect("one-byte channel name is valid wire text");
    let cases = [
        (
            include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-channel-you-joined-no-extra.hex"
            ),
            ChannelNotification::YouJoined {
                flags: 0xA5,
                zone_channel_id: 0x1122_3344,
                channel_flags: 0x5566_7788,
                extra_text: None,
            },
        ),
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-channel-you-joined-extra.hex"),
            ChannelNotification::YouJoined {
                flags: 0xA5,
                zone_channel_id: 0x1122_3344,
                channel_flags: 0x5566_7788,
                extra_text: Some(
                    WireCString::try_from_bytes(b"M")
                        .expect("one-byte notification text is valid wire text"),
                ),
            },
        ),
        (
            include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-channel-unknown-remainder.hex"
            ),
            ChannelNotification::Unknown {
                selector: 0xFE,
                payload: vec![0x4D, 0x00],
            },
        ),
    ];

    let mut terminal_payloads = Vec::new();
    for (literal, notification) in cases {
        let message = SmsgChannelNotify::try_new(channel_name.clone(), notification)
            .expect("channel notification value matches native selector");
        let payload = ServerWorldPayload::SmsgChannelNotify(message);
        let bytes = fixture(literal);
        let decoded = SmsgMultiplePackets::decode_body(&bytes)
            .expect("channel notification remainder branch decodes");
        assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("channel notification branch encodes"),
            bytes
        );
        terminal_payloads.push(payload);
    }

    for payload in terminal_payloads {
        assert!(matches!(
            SmsgMultiplePackets::try_new(vec![
                vec![payload.clone()],
                vec![ServerWorldPayload::SmsgLogoutComplete(
                    SmsgLogoutComplete::new(),
                )],
            ]),
            Err(EnvelopeError::SuffixConsumerNotLast {
                sequence_index: 0,
                message_index: 0,
                opcode,
            }) if opcode.value() == SmsgChannelNotify::OPCODE
        ));
    }

    let fixed_bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-channel-joined-fixed-with-sibling.hex"
    ));
    let fixed = SmsgMultiplePackets::decode_body(&fixed_bytes)
        .expect("fixed joined notification permits following sibling");
    assert_eq!(
        fixed.sequence(0),
        Some(
            [
                ServerWorldPayload::SmsgChannelNotify(
                    SmsgChannelNotify::try_new(
                        channel_name,
                        ChannelNotification::Joined {
                            player: Guid::new(0x0102_0304_0506_0708),
                        },
                    )
                    .expect("fixed joined selector matches its typed fields"),
                ),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]
            .as_slice()
        )
    );
}

#[test]
fn declined_names_result_branch_controls_suffix_boundary() {
    let absent_bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-declined-names-error-absent-guid.hex"
    ));
    let absent = SmsgSetPlayerDeclinedNamesResult::new(1, None)
        .expect("nonzero result may omit optional GUID");
    let absent_payload = ServerWorldPayload::SmsgSetPlayerDeclinedNamesResult(absent);
    let decoded_absent = SmsgMultiplePackets::decode_body(&absent_bytes)
        .expect("nonzero result-only branch is valid without following bytes");
    assert_eq!(
        decoded_absent.sequence(0),
        Some(std::slice::from_ref(&absent_payload))
    );

    let guid_bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-declined-names-error-guid.hex"
    ));
    let with_guid =
        SmsgSetPlayerDeclinedNamesResult::new(1, Some(Guid::new(0x1122_3344_5566_004D)))
            .expect("nonzero result may preserve canonical GUID output");
    let with_guid_payload = ServerWorldPayload::SmsgSetPlayerDeclinedNamesResult(with_guid);
    let decoded_guid = SmsgMultiplePackets::decode_body(&guid_bytes)
        .expect("nonzero optional-GUID branch consumes exact suffix");
    assert_eq!(
        decoded_guid.sequence(0),
        Some(std::slice::from_ref(&with_guid_payload))
    );
    assert_eq!(
        decoded_guid
            .encode_body(ZlibCompressionLevel::None)
            .expect("nonzero GUID branch encodes"),
        guid_bytes
    );

    for payload in [absent_payload, with_guid_payload] {
        for sequences in [
            vec![
                vec![payload.clone()],
                vec![ServerWorldPayload::SmsgLogoutComplete(
                    SmsgLogoutComplete::new(),
                )],
            ],
            vec![vec![
                payload.clone(),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]],
        ] {
            assert!(matches!(
                SmsgMultiplePackets::try_new(sequences),
                Err(EnvelopeError::SuffixConsumerNotLast {
                    sequence_index: 0,
                    message_index: 0,
                    opcode,
                }) if opcode.value() == SmsgSetPlayerDeclinedNamesResult::OPCODE
            ));
        }
    }

    let success_bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-declined-names-success-with-sibling.hex"
    ));
    let success = SmsgSetPlayerDeclinedNamesResult::new(0, Some(Guid::new(0x0102_0304_0506_0708)))
        .expect("zero result requires fixed GUID");
    let decoded_success = SmsgMultiplePackets::decode_body(&success_bytes)
        .expect("success fixed-GUID branch permits following sibling");
    assert_eq!(
        decoded_success.sequence(0),
        Some(
            [
                ServerWorldPayload::SmsgSetPlayerDeclinedNamesResult(success),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]
            .as_slice()
        )
    );

    let guid_with_sibling = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-declined-names-error-guid-with-sibling.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&guid_with_sibling),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgSetPlayerDeclinedNamesResult::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Social(
                wrath_protocol::world::messages::social::SocialError::Read(
                    ReadError::TrailingBytes {
                        offset: 14,
                        remaining: 2,
                    }
                )
            ))
    ));
}

#[test]
fn contact_list_optional_module_key_branches_are_terminal() {
    let module_key = [
        0x4D, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD,
        0xEE,
    ];
    let cases = [
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-contact-list-absent-key.hex"),
            ServerWorldPayload::SmsgContactList(
                SmsgContactList::new(0x8000_0005, Vec::new(), None)
                    .expect("empty contact list is representable"),
            ),
        ),
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-contact-list-module-key.hex"),
            ServerWorldPayload::SmsgContactList(
                SmsgContactList::new(0x8000_0005, Vec::new(), Some(module_key))
                    .expect("contact module key is fixed-width"),
            ),
        ),
    ];

    for (literal, payload) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgMultiplePackets::decode_body(&bytes)
            .expect("contact-list optional-key branch decodes");
        assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("contact-list branch encodes exactly"),
            bytes
        );

        for sequences in [
            vec![
                vec![payload.clone()],
                vec![ServerWorldPayload::SmsgLogoutComplete(
                    SmsgLogoutComplete::new(),
                )],
            ],
            vec![vec![
                payload,
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]],
        ] {
            assert!(matches!(
                SmsgMultiplePackets::try_new(sequences),
                Err(EnvelopeError::SuffixConsumerNotLast {
                    sequence_index: 0,
                    message_index: 0,
                    opcode,
                }) if opcode.value() == SmsgContactList::OPCODE
            ));
        }
    }

    let with_sibling = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-contact-list-module-key-with-sibling.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&with_sibling),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgContactList::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Social(
                wrath_protocol::world::messages::social::SocialError::Read(
                    ReadError::TrailingBytes {
                        offset: 26,
                        remaining: 2,
                    }
                )
            ))
    ));
}

#[test]
fn dispel_failed_consumes_all_counted_remainder_and_is_terminal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-dispel-failed-remainder.hex"
    ));
    let message = SmsgDispelFailed::try_new(
        Guid::new(0x0807_0605_0403_0201),
        Guid::new(0x1817_1615_1413_1211),
        vec![0x4D],
    )
    .expect("dispel-failed requires at least one spell ID");
    let payload = ServerWorldPayload::SmsgDispelFailed(message);
    let decoded = SmsgMultiplePackets::decode_body(&bytes)
        .expect("dispel-failed remainder decodes through owner codec");
    assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("dispel-failed remainder encodes exactly"),
        bytes
    );

    for sequences in [
        vec![
            vec![payload.clone()],
            vec![ServerWorldPayload::SmsgLogoutComplete(
                SmsgLogoutComplete::new(),
            )],
        ],
        vec![vec![
            payload,
            ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
        ]],
    ] {
        assert!(matches!(
            SmsgMultiplePackets::try_new(sequences),
            Err(EnvelopeError::SuffixConsumerNotLast {
                sequence_index: 0,
                message_index: 0,
                opcode,
            }) if opcode.value() == SmsgDispelFailed::OPCODE
        ));
    }
}

#[test]
fn tutorial_flags_owns_all_remainder_bytes_and_is_terminal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-tutorial-remainder.hex"
    ));
    let payload =
        ServerWorldPayload::SmsgTutorialFlags(SmsgTutorialFlags::new(vec![0x11, 0x4D, 0x00]));
    let decoded =
        SmsgMultiplePackets::decode_body(&bytes).expect("tutorial bitmap preserves full remainder");
    assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("tutorial bitmap remainder re-encodes exactly"),
        bytes
    );

    for sequences in [
        vec![
            vec![payload.clone()],
            vec![ServerWorldPayload::SmsgLogoutComplete(
                SmsgLogoutComplete::new(),
            )],
        ],
        vec![vec![
            payload,
            ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
        ]],
    ] {
        assert!(matches!(
            SmsgMultiplePackets::try_new(sequences),
            Err(EnvelopeError::SuffixConsumerNotLast {
                sequence_index: 0,
                message_index: 0,
                opcode,
            }) if opcode.value() == SmsgTutorialFlags::OPCODE
        ));
    }
}

#[test]
fn transfer_pending_remainder_branches_are_terminal() {
    let cases = [
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-transfer-pending-absent.hex"),
            SmsgTransferPending::new(0x89AB_CDEF, None),
        ),
        (
            include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-transfer-pending-transport.hex"
            ),
            SmsgTransferPending::new(0x89AB_CDEF, Some(TransferTransport::new(0x1122_3344, 0x4D))),
        ),
    ];

    for (literal, message) in cases {
        let bytes = fixture(literal);
        let payload = ServerWorldPayload::SmsgTransferPending(message);
        let decoded = SmsgMultiplePackets::decode_body(&bytes)
            .expect("transfer-pending remainder branch decodes");
        assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("transfer-pending branch encodes"),
            bytes
        );

        for sequences in [
            vec![
                vec![payload.clone()],
                vec![ServerWorldPayload::SmsgLogoutComplete(
                    SmsgLogoutComplete::new(),
                )],
            ],
            vec![vec![
                payload.clone(),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]],
        ] {
            assert!(matches!(
                SmsgMultiplePackets::try_new(sequences),
                Err(EnvelopeError::SuffixConsumerNotLast {
                    sequence_index: 0,
                    message_index: 0,
                    opcode,
                }) if opcode.value() == SmsgTransferPending::OPCODE
            ));
        }
    }

    let absent_with_sibling = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-transfer-pending-absent-with-sibling.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&absent_with_sibling),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgTransferPending::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Transfer(
                TeleportError::Read(ReadError::Truncated {
                    offset: 6,
                    needed: 4,
                    remaining: 2,
                })
            ))
    ));

    let present_with_sibling = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-transfer-pending-with-sibling.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&present_with_sibling),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgTransferPending::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Transfer(
                TeleportError::Read(ReadError::TrailingBytes {
                    offset: 14,
                    remaining: 2,
                })
            ))
    ));
}

#[test]
fn ready_check_optional_state_is_terminal_in_both_branches() {
    let cases = [
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-ready-check-absent.hex"),
            None,
        ),
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-ready-check-present.hex"),
            Some(0x4D),
        ),
    ];
    let player = Guid::new(0x0123_4567_89AB_CDEF);

    for (literal, state) in cases {
        let bytes = fixture(literal);
        let payload = ServerWorldPayload::SmsgRaidReadyCheckConfirm(SmsgRaidReadyCheckConfirm {
            player,
            state,
        });
        let decoded =
            SmsgMultiplePackets::decode_body(&bytes).expect("ready-check selector shape decodes");
        assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("ready-check shape encodes"),
            bytes
        );

        for sequences in [
            vec![
                vec![payload.clone()],
                vec![ServerWorldPayload::SmsgLogoutComplete(
                    SmsgLogoutComplete::new(),
                )],
            ],
            vec![vec![
                payload.clone(),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]],
        ] {
            assert!(matches!(
                SmsgMultiplePackets::try_new(sequences),
                Err(EnvelopeError::SuffixConsumerNotLast {
                    sequence_index: 0,
                    message_index: 0,
                    opcode,
                }) if opcode.value() == SmsgRaidReadyCheckConfirm::OPCODE
            ));
        }
    }

    let present_with_sibling = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-ready-check-present-with-sibling.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&present_with_sibling),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgRaidReadyCheckConfirm::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Group(
                wrath_protocol::world::messages::group::GroupError::Read(
                    ReadError::TrailingBytes {
                        offset: 11,
                        remaining: 2,
                    }
                )
            ))
    ));
}

#[test]
fn auth_response_terminal_and_fixed_selector_branches_route_differently() {
    let success_bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-auth-response-success.hex"
    ));
    let success = SmsgAuthResponse::try_new(
        0x0C,
        AuthResponseBody::Success(AuthSuccess::new(0x4D, 0xA5, 0x4433_2211, 0x55)),
    )
    .expect("success result selects ten-byte auth extension");
    let success_payload = ServerWorldPayload::SmsgAuthResponse(success);
    let decoded_success = SmsgMultiplePackets::decode_body(&success_bytes)
        .expect("auth-success extension consumes compound suffix");
    assert_eq!(
        decoded_success.sequence(0),
        Some(std::slice::from_ref(&success_payload))
    );
    assert_eq!(
        decoded_success
            .encode_body(ZlibCompressionLevel::None)
            .expect("auth-success child encodes"),
        success_bytes
    );

    for sequences in [
        vec![
            vec![success_payload],
            vec![ServerWorldPayload::SmsgLogoutComplete(
                SmsgLogoutComplete::new(),
            )],
        ],
        vec![vec![
            ServerWorldPayload::SmsgAuthResponse(
                SmsgAuthResponse::result_only(0x0C)
                    .expect("result-only success is a valid complete-body branch"),
            ),
            ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
        ]],
    ] {
        assert!(matches!(
            SmsgMultiplePackets::try_new(sequences),
            Err(EnvelopeError::SuffixConsumerNotLast {
                sequence_index: 0,
                message_index: 0,
                opcode,
            }) if opcode.value() == SmsgAuthResponse::OPCODE
        ));
    }

    let unknown_bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-auth-response-unknown-with-sibling.hex"
    ));
    let unknown_payload = ServerWorldPayload::SmsgAuthResponse(
        SmsgAuthResponse::result_only(0x7F).expect("unknown raw result is retained"),
    );
    let decoded_unknown = SmsgMultiplePackets::decode_body(&unknown_bytes)
        .expect("unknown result has fixed result-only boundary");
    assert_eq!(
        decoded_unknown.sequence(0),
        Some(
            [
                unknown_payload,
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]
            .as_slice()
        )
    );

    let success_with_sibling = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-auth-response-success-with-sibling.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&success_with_sibling),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgAuthResponse::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Authentication(
                AuthenticationError::Read(
                    ReadError::TrailingBytes {
                        offset: 13,
                        remaining: 2,
                    }
                )
            ))
    ));
}

#[test]
fn malformed_calendar_child_reaches_owner_decoder_without_opaque_fallback() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-implemented-unrouted.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&bytes),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == 0x043D
            && matches!(source.as_ref(), ServerPayloadError::Calendar(_))
    ));
}

#[test]
fn empty_outer_chain_is_rejected_and_sequence_construction_is_flat() {
    assert!(matches!(
        SmsgMultiplePackets::try_new(Vec::new()),
        Err(EnvelopeError::EmptyMultiplePacketsChain)
    ));

    let expected = fixture(include_str!(
        "../fixtures/spec_068/smsg-multiple-packets-nested-empty.hex"
    ));
    let nested = SmsgMultiplePackets::try_new(vec![Vec::new(), Vec::new(), Vec::new()])
        .expect("empty nested sequences are valid");
    assert_eq!(nested.sequence_count(), 3);
    assert_eq!(
        nested
            .encode_body(ZlibCompressionLevel::None)
            .expect("flat empty sequence chain encodes"),
        expected
    );
}

#[test]
fn compound_body_fixtures_prepare_exact_server_frames() {
    let cases = [
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-empty.hex"),
            "00 02 CD 04",
        ),
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-one-movie.hex"),
            "00 08 CD 04 64 04 78 56 34 12",
        ),
        (
            include_str!("../fixtures/spec_068/smsg-multiple-packets-nested.hex"),
            "00 0C CD 04 64 04 78 56 34 12 CD 04 4D 00",
        ),
    ];

    for (body_fixture, frame_fixture) in cases {
        let body = fixture(body_fixture);
        let expected_frame = fixture(frame_fixture);
        let frame = PreparedServerFrame::new(ServerOpcode::new(SmsgMultiplePackets::OPCODE), &body)
            .expect("SPEC-068 body fits server frame size");
        assert_eq!(frame.body_len(), body.len());
        assert_eq!(frame.wire_len(), expected_frame.len());
        assert_eq!(frame.as_bytes(), expected_frame);
    }
}

#[test]
fn deeply_nested_empty_wrappers_decode_encode_and_drop_iteratively() {
    const NESTED_WRAPPERS: usize = 131_072;
    const NESTED_SEQUENCES: usize = 131_073;
    let body = SmsgMultiplePackets::OPCODE
        .to_le_bytes()
        .repeat(NESTED_WRAPPERS);
    assert_eq!(body.len(), 262_144);
    let sequences = std::iter::repeat_with(Vec::new)
        .take(NESTED_SEQUENCES)
        .collect();
    let constructed = SmsgMultiplePackets::try_new(sequences)
        .expect("deep nesting constructs with a flat heap-backed representation");
    assert_eq!(constructed.sequence_count(), NESTED_SEQUENCES);
    assert_eq!(
        constructed
            .encode_body(ZlibCompressionLevel::None)
            .expect("deep nested chain encodes without call-stack recursion"),
        body
    );

    let decoded = SmsgMultiplePackets::decode_body(&body)
        .expect("deep nesting decodes with a flat heap-backed representation");
    assert_eq!(decoded, constructed);
    assert_eq!(decoded.sequence(0).expect("root exists"), []);
    assert_eq!(
        decoded
            .sequence(NESTED_WRAPPERS)
            .expect("deepest nested sequence exists"),
        []
    );
    let cloned = decoded.clone();
    assert_eq!(cloned, decoded);
    drop(cloned);
    drop(decoded);
    drop(constructed);
}

proptest! {
    #[test]
    fn arbitrary_compound_bodies_never_panic(input in prop::collection::vec(any::<u8>(), 0..=64)) {
        if let Ok(decoded) = SmsgMultiplePackets::decode_body(&input) {
            prop_assert_eq!(
                decoded.encode_body(ZlibCompressionLevel::None)
                    .expect("successfully decoded body re-encodes"),
                input
            );
        }
    }
}
