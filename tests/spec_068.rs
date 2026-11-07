//! SPEC-068 compound-envelope integration regressions for implemented child routes.

use std::num::NonZeroU8;

use wrath_protocol::codec::ReadError;
use wrath_protocol::compression::{CompressionError, ZlibCompressionLevel};
use wrath_protocol::types::Guid;
use wrath_protocol::types::{F32Bits, PackedCalendarTime};
use wrath_protocol::world::envelope::server_payload::{ServerPayloadError, ServerWorldPayload};
use wrath_protocol::world::envelope::{
    EnvelopeError, ServerDecodeContext, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, DispatchError, FrameError, ServerWorldMessage, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::authentication::{
    AddonRecord, AuthenticationError, CmsgAuthSession, SmsgAddonInfo, SmsgAuthChallenge,
};
use wrath_protocol::world::messages::character::{
    CmsgAlterAppearance, CmsgCharCreate, CmsgCharCustomize, CmsgCharDelete, CmsgCharEnum,
    CmsgCharFactionChange, CmsgCharRaceChange, CmsgCharRename, CmsgPlayerLogin, CmsgRealmSplit,
    SmsgBarberShopResult, SmsgCharCreate, SmsgCharCustomize, SmsgCharDelete, SmsgCharEnum,
    SmsgCharFactionChange, SmsgCharRename, SmsgCharacterLoginFailed, SmsgEnableBarberShop,
    SmsgInvalidPromotionCode, SmsgLoginVerifyWorld, SmsgRealmSplit,
};
use wrath_protocol::world::messages::chat::ChatError;
use wrath_protocol::world::messages::diagnostic::SmsgCheckForBots;
use wrath_protocol::world::messages::group::{RaidTargetEntry, SmsgRaidTargetUpdate};
use wrath_protocol::world::messages::lfg::{KickReasonContext, SmsgKickReason};
use wrath_protocol::world::messages::liveness::{
    CmsgCompleteMovie, CmsgKeepAlive, CmsgLogoutCancel, CmsgLogoutRequest, CmsgPing,
    CmsgPlayerLogout, CmsgTimeSyncResponse, LivenessError, LogoutResult, SmsgLoginSettimespeed,
    SmsgLogoutCancelAck, SmsgLogoutComplete, SmsgLogoutResponse, SmsgPong, SmsgTimeSyncRequest,
    SmsgTriggerMovie,
};
use wrath_protocol::world::messages::mail::{
    CmsgGetMailList, CmsgMailCreateTextItem, CmsgMailDelete, CmsgMailMarkAsRead,
    CmsgMailReturnToSender, CmsgMailTakeItem, CmsgMailTakeMoney, CmsgQueryNextMailTime,
    CmsgSendMail, SmsgMailListResult, SmsgQueryNextMailTime, SmsgReceivedMail, SmsgSendMailResult,
    SmsgShowMailbox,
};
use wrath_protocol::world::messages::spell_state::{
    AuraUpdate, SmsgAuraUpdateAll, SmsgSpellCooldown, SpellCooldownEntry,
};
use wrath_protocol::world::messages::trade::{SmsgTradeStatusExtended, TradeItem, TradeUpdate};
use wrath_protocol::world::messages::warden::SmsgWardenData;
use wrath_protocol::world::opcode::{ClientOpcode, OpcodeError, OpcodeValue, ServerOpcode};

mod branch_tests;
mod query_tests;

#[expect(
    clippy::unwrap_used,
    reason = "checked-in SPEC-068 literal fixtures contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn is_truncation(error: &EnvelopeError) -> bool {
    match error {
        EnvelopeError::Read(ReadError::Truncated { .. }) => true,
        EnvelopeError::MultiplePacketsChild { source, .. } => matches!(
            source.as_ref(),
            ServerPayloadError::Liveness(LivenessError::Read(ReadError::Truncated { .. }))
        ),
        _ => false,
    }
}

#[test]
fn every_prefix_of_movie_and_nested_fixtures_is_valid_or_typed_truncation() {
    let movie = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-one-movie.hex"
    ));
    for prefix_length in 0..movie.len() {
        let prefix = movie
            .get(..prefix_length)
            .expect("prefix length is bounded by fixture length");
        let decoded = SmsgMultiplePackets::decode_body(prefix);
        if prefix_length == 0 {
            assert_eq!(
                decoded
                    .expect("zero-byte prefix is a valid empty root sequence")
                    .sequence_count(),
                1
            );
        } else {
            assert!(matches!(decoded, Err(error) if is_truncation(&error)));
        }
    }

    let nested = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-nested.hex"
    ));
    for prefix_length in 0..nested.len() {
        let prefix = nested
            .get(..prefix_length)
            .expect("prefix length is bounded by fixture length");
        let decoded = SmsgMultiplePackets::decode_body(prefix);
        if [0, 6, 8].contains(&prefix_length) {
            let decoded = decoded.expect("complete child-stream prefix remains valid");
            assert_eq!(
                decoded
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("valid prefix re-encodes exactly"),
                prefix
            );
        } else {
            assert!(matches!(decoded, Err(error) if is_truncation(&error)));
        }
    }
}

#[test]
fn empty_and_movie_literals_decode_and_preserve_exact_bytes() {
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-empty.hex"
    ));
    let empty = SmsgMultiplePackets::decode_body(&empty_bytes)
        .expect("empty compound body has one empty root sequence");
    assert_eq!(empty.sequence_count(), 1);
    assert_eq!(empty.sequence(0), Some([].as_slice()));
    assert_eq!(empty.sequence(1), None);
    assert_eq!(
        empty
            .encode_body(ZlibCompressionLevel::None)
            .expect("empty compound body encodes"),
        empty_bytes
    );

    let movie_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-one-movie.hex"
    ));
    let movie =
        SmsgMultiplePackets::decode_body(&movie_bytes).expect("movie child fixture decodes");
    assert_eq!(movie.sequence_count(), 1);
    assert_eq!(
        movie.sequence(0),
        Some(
            [ServerWorldPayload::SmsgTriggerMovie(SmsgTriggerMovie {
                movie_id: 0x1234_5678,
            })]
            .as_slice()
        )
    );
    assert_eq!(
        movie
            .encode_body(ZlibCompressionLevel::None)
            .expect("movie compound body encodes"),
        movie_bytes
    );
}

#[test]
fn sibling_nested_and_empty_nested_literals_keep_sequence_boundaries() {
    let siblings_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-two-messages.hex"
    ));
    let siblings = SmsgMultiplePackets::decode_body(&siblings_bytes)
        .expect("two typed sibling messages decode");
    assert_eq!(siblings.sequence_count(), 1);
    assert_eq!(
        siblings.sequence(0),
        Some(
            [
                ServerWorldPayload::SmsgTriggerMovie(SmsgTriggerMovie {
                    movie_id: 0x1234_5678,
                }),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]
            .as_slice()
        )
    );
    assert_eq!(
        siblings
            .encode_body(ZlibCompressionLevel::None)
            .expect("sibling compound body encodes"),
        siblings_bytes
    );

    let nested_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-nested.hex"
    ));
    let nested = SmsgMultiplePackets::decode_body(&nested_bytes)
        .expect("nested marker consumes remainder as next sequence");
    assert_eq!(nested.sequence_count(), 2);
    assert_eq!(
        nested.sequence(0),
        Some(
            [ServerWorldPayload::SmsgTriggerMovie(SmsgTriggerMovie {
                movie_id: 0x1234_5678,
            })]
            .as_slice()
        )
    );
    assert_eq!(
        nested.sequence(1),
        Some(
            [ServerWorldPayload::SmsgLogoutComplete(
                SmsgLogoutComplete::new()
            )]
            .as_slice()
        )
    );
    assert_eq!(
        nested
            .encode_body(ZlibCompressionLevel::None)
            .expect("nested compound body encodes"),
        nested_bytes
    );

    let empty_nested_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-nested-empty.hex"
    ));
    let empty_nested = SmsgMultiplePackets::decode_body(&empty_nested_bytes)
        .expect("nested wrappers may end in an empty child sequence");
    assert_eq!(empty_nested.sequence_count(), 3);
    assert_eq!(empty_nested.sequence(0), Some([].as_slice()));
    assert_eq!(empty_nested.sequence(1), Some([].as_slice()));
    assert_eq!(empty_nested.sequence(2), Some([].as_slice()));
    assert_eq!(
        empty_nested
            .encode_body(ZlibCompressionLevel::None)
            .expect("empty nested sequence chain encodes"),
        empty_nested_bytes
    );
}

#[test]
fn public_dispatch_routes_spec039_mail_directions_through_owner_codecs() {
    let limits = WorldDecodeLimits::new(1024);
    let client_cases = [
        (
            CmsgGetMailList::OPCODE,
            fixture(include_str!("fixtures/spec_039/get-mail-list.hex")),
        ),
        (
            CmsgMailMarkAsRead::OPCODE,
            fixture(include_str!("fixtures/spec_039/mail-mark-as-read.hex")),
        ),
        (
            CmsgMailTakeMoney::OPCODE,
            fixture(include_str!("fixtures/spec_039/mail-take-money.hex")),
        ),
        (
            CmsgMailTakeItem::OPCODE,
            fixture(include_str!("fixtures/spec_039/mail-take-item.hex")),
        ),
        (
            CmsgMailDelete::OPCODE,
            fixture(include_str!("fixtures/spec_039/mail-delete.hex")),
        ),
        (
            CmsgMailCreateTextItem::OPCODE,
            fixture(include_str!("fixtures/spec_039/mail-create-text-item.hex")),
        ),
        (
            CmsgSendMail::OPCODE,
            fixture(include_str!(
                "fixtures/spec_039/send-mail-one-attachment.hex"
            )),
        ),
        (
            CmsgQueryNextMailTime::OPCODE,
            fixture(include_str!(
                "fixtures/spec_039/query-next-mail-time-client.hex"
            )),
        ),
        (
            CmsgMailReturnToSender::OPCODE,
            fixture(include_str!("fixtures/spec_039/mail-return-to-sender.hex")),
        ),
    ];
    for (opcode, body) in client_cases {
        let decoded = decode_client_body(ClientOpcode::new(opcode), &body, &limits)
            .expect("SPEC-039 client body routes through its owner codec");
        assert_eq!(decoded.opcode().value(), opcode);
        let correct_variant = match opcode {
            value if value == CmsgGetMailList::OPCODE => {
                matches!(&decoded, ClientWorldMessage::GetMailList(_))
            }
            value if value == CmsgMailMarkAsRead::OPCODE => {
                matches!(&decoded, ClientWorldMessage::MailMarkAsRead(_))
            }
            value if value == CmsgMailTakeMoney::OPCODE => {
                matches!(&decoded, ClientWorldMessage::MailTakeMoney(_))
            }
            value if value == CmsgMailTakeItem::OPCODE => {
                matches!(&decoded, ClientWorldMessage::MailTakeItem(_))
            }
            value if value == CmsgMailDelete::OPCODE => {
                matches!(&decoded, ClientWorldMessage::MailDelete(_))
            }
            value if value == CmsgMailCreateTextItem::OPCODE => {
                matches!(&decoded, ClientWorldMessage::MailCreateTextItem(_))
            }
            value if value == CmsgSendMail::OPCODE => {
                matches!(&decoded, ClientWorldMessage::SendMail(_))
            }
            value if value == CmsgQueryNextMailTime::OPCODE => {
                matches!(&decoded, ClientWorldMessage::QueryNextMailTime(_))
            }
            value if value == CmsgMailReturnToSender::OPCODE => {
                matches!(&decoded, ClientWorldMessage::MailReturnToSender(_))
            }
            _ => false,
        };
        assert!(correct_variant, "client mail opcode {opcode:#06X}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("SPEC-039 client route re-encodes its body"),
            body
        );
    }
}

#[test]
fn public_server_dispatch_routes_spec039_mail_bodies_through_owner_codecs() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let server_cases = [
        (
            SmsgSendMailResult::OPCODE,
            fixture(include_str!(
                "fixtures/spec_039/send-mail-result-send-success.hex"
            )),
        ),
        (
            SmsgMailListResult::OPCODE,
            fixture(include_str!("fixtures/spec_039/mail-list-empty.hex")),
        ),
        (
            SmsgQueryNextMailTime::OPCODE,
            fixture(include_str!(
                "fixtures/spec_039/query-next-mail-time-server-no-mail.hex"
            )),
        ),
        (
            SmsgReceivedMail::OPCODE,
            fixture(include_str!("fixtures/spec_039/received-mail.hex")),
        ),
        (
            SmsgShowMailbox::OPCODE,
            fixture(include_str!("fixtures/spec_039/show-mailbox.hex")),
        ),
    ];
    for (opcode, body) in server_cases {
        let decoded = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context)
            .expect("SPEC-039 server body routes through its owner codec");
        assert_eq!(decoded.opcode().value(), opcode);
        let correct_variant = match opcode {
            value if value == SmsgSendMailResult::OPCODE => {
                matches!(
                    &decoded,
                    ServerWorldMessage::Payload(ServerWorldPayload::SmsgSendMailResult(_))
                )
            }
            value if value == SmsgMailListResult::OPCODE => {
                matches!(
                    &decoded,
                    ServerWorldMessage::Payload(ServerWorldPayload::SmsgMailListResult(_))
                )
            }
            value if value == SmsgQueryNextMailTime::OPCODE => {
                matches!(
                    &decoded,
                    ServerWorldMessage::Payload(ServerWorldPayload::SmsgQueryNextMailTime(_))
                )
            }
            value if value == SmsgReceivedMail::OPCODE => {
                matches!(
                    &decoded,
                    ServerWorldMessage::Payload(ServerWorldPayload::SmsgReceivedMail(_))
                )
            }
            value if value == SmsgShowMailbox::OPCODE => {
                matches!(
                    &decoded,
                    ServerWorldMessage::Payload(ServerWorldPayload::SmsgShowMailbox(_))
                )
            }
            _ => false,
        };
        assert!(correct_variant, "server mail opcode {opcode:#06X}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("SPEC-039 server route re-encodes its body"),
            body
        );
    }

    let mail_list_with_sibling = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-mail-list-empty-with-logout-complete.hex"
    ));
    let decoded = SmsgMultiplePackets::decode_body(&mail_list_with_sibling)
        .expect("bounded mail-list count parser leaves following sibling available");
    let root = decoded.sequence(0).expect("root sequence exists");
    assert_eq!(root.len(), 2);
    assert!(matches!(
        root.first(),
        Some(ServerWorldPayload::SmsgMailListResult(_))
    ));
    assert!(matches!(
        root.get(1),
        Some(ServerWorldPayload::SmsgLogoutComplete(_))
    ));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("mail-list and empty sibling encode exactly"),
        mail_list_with_sibling
    );
}

#[test]
fn compound_character_messages_leave_following_siblings() {
    let bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-char-enum-empty-with-logout-complete.hex"
    ));
    let decoded = SmsgMultiplePackets::decode_body(&bytes)
        .expect("count-bounded character enumeration leaves sibling bytes for next child");
    let root = decoded.sequence(0).expect("root sequence exists");
    assert_eq!(root.len(), 2);
    assert!(matches!(
        root.first(),
        Some(ServerWorldPayload::SmsgCharEnum(_))
    ));
    if let Some(ServerWorldPayload::SmsgCharEnum(message)) = root.first() {
        assert_eq!(message.characters(), []);
    }
    assert!(matches!(
        root.get(1),
        Some(ServerWorldPayload::SmsgLogoutComplete(_))
    ));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("character enumeration and sibling re-encode exactly"),
        bytes
    );

    let realm_split_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-realm-split-with-logout-complete.hex"
    ));
    let realm_split = SmsgMultiplePackets::decode_body(&realm_split_bytes)
        .expect("NUL-bounded realm split leaves following sibling available");
    let root = realm_split.sequence(0).expect("root sequence exists");
    assert_eq!(root.len(), 2);
    assert!(matches!(
        root.first(),
        Some(ServerWorldPayload::SmsgRealmSplit(_))
    ));
    assert!(matches!(
        root.get(1),
        Some(ServerWorldPayload::SmsgLogoutComplete(_))
    ));
    assert_eq!(
        realm_split
            .encode_body(ZlibCompressionLevel::None)
            .expect("realm split and sibling re-encode exactly"),
        realm_split_bytes
    );

    let rename_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-char-rename-failure-with-logout-complete.hex"
    ));
    let rename = SmsgMultiplePackets::decode_body(&rename_bytes)
        .expect("result-selected one-byte failure branch leaves following sibling");
    let root = rename.sequence(0).expect("root sequence exists");
    assert_eq!(root.len(), 2);
    assert!(matches!(
        root.first(),
        Some(ServerWorldPayload::SmsgCharRename(_))
    ));
    assert!(matches!(
        root.get(1),
        Some(ServerWorldPayload::SmsgLogoutComplete(_))
    ));
    assert_eq!(
        rename
            .encode_body(ZlibCompressionLevel::None)
            .expect("character rename failure and sibling re-encode exactly"),
        rename_bytes
    );
}

#[test]
fn public_client_dispatch_routes_liveness_and_mail_bodies_and_rejects_unrouted_opcodes() {
    let limits = WorldDecodeLimits::new(1024);
    let cases = [
        (
            CmsgPlayerLogout::OPCODE,
            fixture(include_str!("fixtures/spec_016/player-logout.hex")),
            ClientWorldMessage::PlayerLogout(CmsgPlayerLogout::new()),
        ),
        (
            CmsgLogoutRequest::OPCODE,
            fixture(include_str!("fixtures/spec_016/logout-request.hex")),
            ClientWorldMessage::LogoutRequest(CmsgLogoutRequest::new()),
        ),
        (
            CmsgLogoutCancel::OPCODE,
            fixture(include_str!("fixtures/spec_016/logout-cancel.hex")),
            ClientWorldMessage::LogoutCancel(CmsgLogoutCancel::new()),
        ),
        (
            CmsgPing::OPCODE,
            fixture(include_str!("fixtures/spec_016/ping.hex")),
            ClientWorldMessage::Ping(CmsgPing {
                sequence: 0x1122_3344,
                latency_ms: 0x5566_7788,
            }),
        ),
        (
            CmsgTimeSyncResponse::OPCODE,
            fixture(include_str!("fixtures/spec_016/sync-response.hex")),
            ClientWorldMessage::TimeSyncResponse(CmsgTimeSyncResponse {
                counter: u32::MAX,
                client_timestamp: 0x0102_0304,
            }),
        ),
        (
            CmsgKeepAlive::OPCODE,
            fixture(include_str!("fixtures/spec_016/keepalive-empty.hex")),
            ClientWorldMessage::KeepAlive(CmsgKeepAlive::new()),
        ),
        (
            CmsgCompleteMovie::OPCODE,
            fixture(include_str!("fixtures/spec_016/movie-complete.hex")),
            ClientWorldMessage::CompleteMovie(CmsgCompleteMovie::new()),
        ),
    ];
    for (opcode, body, expected) in cases {
        let decoded = decode_client_body(ClientOpcode::new(opcode), &body, &limits)
            .expect("each admitted liveness body routes through its owner codec");
        assert_eq!(decoded, expected, "client opcode {opcode:#06X}");
        assert_eq!(decoded.opcode().value(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("client dispatch re-encodes exact body bytes"),
            body,
            "client opcode {opcode:#06X}"
        );
    }
    assert!(matches!(
        decode_client_body(ClientOpcode::new(0x0042), &[], &limits),
        Err(DispatchError::Opcode(OpcodeError::WrongDirection { .. }))
    ));
    assert!(matches!(
        decode_client_body(ClientOpcode::new(0x0002), &[], &limits),
        Err(DispatchError::Opcode(
            OpcodeError::KnownUnimplemented { .. }
        ))
    ));
    assert!(matches!(
        decode_client_body(ClientOpcode::new(0x0095), &[], &limits),
        Err(DispatchError::ClientChat(ChatError::Read(
            ReadError::Truncated { .. }
        )))
    ));
    assert!(matches!(
        decode_client_body(ClientOpcode::new(0x1_0000), &[], &limits),
        Err(DispatchError::Opcode(OpcodeError::UnknownOpcode {
            opcode: OpcodeValue::Client(opcode),
            ..
        })) if opcode.value() == 0x1_0000
    ));
}

#[test]
fn public_server_dispatch_routes_auth_challenge_with_exact_owner_bytes() {
    let body = fixture(include_str!("fixtures/spec_014/auth-challenge-40.hex"));
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let decoded = decode_server_body(
        ServerOpcode::new(SmsgAuthChallenge::OPCODE),
        &body,
        &limits,
        &context,
    )
    .expect("SPEC-014 auth challenge uses server dispatch");
    assert!(matches!(
        &decoded,
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgAuthChallenge(_))
    ));
    assert_eq!(decoded.opcode().value(), SmsgAuthChallenge::OPCODE);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("auth challenge owner bytes re-encode exactly"),
        body
    );
}

#[test]
fn public_server_dispatch_routes_spec015_character_replies() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let cases = [
        (
            SmsgCharCreate::OPCODE,
            fixture(include_str!("fixtures/spec_015/smsg-char-create.hex")),
        ),
        (
            SmsgCharEnum::OPCODE,
            fixture(include_str!("fixtures/spec_015/smsg-char-enum-empty.hex")),
        ),
        (
            SmsgCharDelete::OPCODE,
            fixture(include_str!("fixtures/spec_015/smsg-char-delete.hex")),
        ),
        (
            SmsgCharacterLoginFailed::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-character-login-failed.hex"
            )),
        ),
        (
            SmsgLoginVerifyWorld::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-login-verify-world.hex"
            )),
        ),
        (
            SmsgInvalidPromotionCode::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-invalid-promotion-code.hex"
            )),
        ),
        (
            SmsgEnableBarberShop::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-enable-barber-shop.hex"
            )),
        ),
        (
            SmsgBarberShopResult::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-barber-shop-result.hex"
            )),
        ),
        (
            SmsgRealmSplit::OPCODE,
            fixture(include_str!("fixtures/spec_015/smsg-realm-split.hex")),
        ),
    ];
    for (opcode, body) in cases {
        let decoded = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context)
            .expect("SPEC-015 fixed reply routes through its owner codec");
        assert_eq!(decoded.opcode().value(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("SPEC-015 server reply re-encodes exact fixture bytes"),
            body,
            "server character opcode {opcode:#06X}"
        );
    }
}

#[test]
fn public_server_dispatch_routes_spec015_character_service_branches() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let cases = [
        (
            SmsgCharRename::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-char-rename-failure.hex"
            )),
        ),
        (
            SmsgCharRename::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-char-rename-success-empty.hex"
            )),
        ),
        (
            SmsgCharCustomize::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-char-customize-failure.hex"
            )),
        ),
        (
            SmsgCharCustomize::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-char-customize-success.hex"
            )),
        ),
        (
            SmsgCharFactionChange::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-char-faction-change-failure.hex"
            )),
        ),
        (
            SmsgCharFactionChange::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/smsg-char-faction-change-success.hex"
            )),
        ),
    ];
    for (opcode, body) in cases {
        let decoded = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context)
            .expect("SPEC-015 service reply branch routes through owner codec");
        assert_eq!(decoded.opcode().value(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("SPEC-015 service branch re-encodes exact bytes"),
            body,
            "server character opcode {opcode:#06X}"
        );
    }
}

#[test]
fn public_client_dispatch_routes_spec015_character_requests() {
    let limits = WorldDecodeLimits::new(1024);
    let cases = [
        (
            CmsgCharCreate::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-char-create.hex")),
        ),
        (
            CmsgCharEnum::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-char-enum-empty.hex")),
        ),
        (
            CmsgCharDelete::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-char-delete.hex")),
        ),
        (
            CmsgPlayerLogin::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-player-login.hex")),
        ),
        (
            CmsgCharRename::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-char-rename.hex")),
        ),
        (
            CmsgAlterAppearance::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-alter-appearance.hex")),
        ),
        (
            CmsgRealmSplit::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-realm-split.hex")),
        ),
        (
            CmsgCharCustomize::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-char-customize.hex")),
        ),
        (
            CmsgCharFactionChange::OPCODE,
            fixture(include_str!(
                "fixtures/spec_015/cmsg-char-faction-change.hex"
            )),
        ),
        (
            CmsgCharRaceChange::OPCODE,
            fixture(include_str!("fixtures/spec_015/cmsg-char-race-change.hex")),
        ),
    ];
    for (opcode, body) in cases {
        let decoded = decode_client_body(ClientOpcode::new(opcode), &body, &limits)
            .expect("SPEC-015 request routes through its owner codec");
        assert_eq!(decoded.opcode().value(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("SPEC-015 request re-encodes exact fixture bytes"),
            body,
            "client character opcode {opcode:#06X}"
        );
    }
}

#[test]
fn public_client_dispatch_uses_decode_limit_and_compression_for_auth_session() {
    let body = fixture(include_str!(
        "fixtures/spec_014/auth-session-zero-addons.hex"
    ));
    let limits = WorldDecodeLimits::new(8);
    let decoded = decode_client_body(ClientOpcode::new(CmsgAuthSession::OPCODE), &body, &limits)
        .expect("auth-session fixture uses caller's exact expansion budget");
    assert!(matches!(&decoded, ClientWorldMessage::AuthSession(_)));
    if let ClientWorldMessage::AuthSession(message) = &decoded {
        assert_eq!(message.client_build(), 12340);
        assert_eq!(message.addons().len(), 0);
    }
    assert_eq!(decoded.opcode().value(), CmsgAuthSession::OPCODE);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("auth-session dispatch prepares body through owner codec"),
        body
    );
    let too_small = WorldDecodeLimits::new(7);
    assert!(matches!(
        decode_client_body(
            ClientOpcode::new(CmsgAuthSession::OPCODE),
            &body,
            &too_small
        ),
        Err(DispatchError::ClientAuthentication(
            AuthenticationError::Envelope(EnvelopeError::Compression(
                CompressionError::OutputLimitExceeded { limit: 7 }
            ))
        ))
    ));
}

#[test]
fn public_server_dispatch_consumes_context_for_addon_and_kick_reason() {
    let limits = WorldDecodeLimits::new(1024);
    let empty_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let addon_body = [0, 0, 0, 0];
    let addon_context = ServerDecodeContext {
        expected_addon_counts: &[0],
        kick_reason_contexts: &[],
    };
    assert_eq!(
        decode_server_body(
            ServerOpcode::new(SmsgAddonInfo::OPCODE),
            &addon_body,
            &limits,
            &addon_context,
        )
        .expect("direct addon dispatch consumes caller count"),
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgAddonInfo(SmsgAddonInfo::new(
            Vec::new(),
            Vec::new(),
        )))
    );
    assert!(matches!(
        decode_server_body(
            ServerOpcode::new(SmsgAddonInfo::OPCODE),
            &addon_body,
            &limits,
            &empty_context,
        ),
        Err(DispatchError::ServerPayload(
            ServerPayloadError::MissingAddonCountContext { message_index: 0 }
        ))
    ));
    let kick_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[KickReasonContext::Active],
    };
    assert_eq!(
        decode_server_body(
            ServerOpcode::new(SmsgKickReason::OPCODE),
            &[],
            &limits,
            &kick_context,
        )
        .expect("direct kick-reason dispatch consumes caller context"),
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgKickReason(SmsgKickReason {
            reason: None,
            token_seed: None,
        }))
    );
}

#[test]
fn public_dispatch_checks_exact_native_body_maxima_before_catalog_lookup() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    let client_maximum = vec![0; 65_531];
    assert!(matches!(
        decode_client_body(ClientOpcode::new(0x1_0000), &client_maximum, &limits),
        Err(DispatchError::Opcode(OpcodeError::UnknownOpcode { .. }))
    ));
    let client_over = vec![0; 65_532];
    assert!(matches!(
        decode_client_body(ClientOpcode::new(0x1_0000), &client_over, &limits),
        Err(DispatchError::Frame(FrameError::ClientFrameTooLarge {
            body_length: 65_532,
            maximum: 65_531,
        }))
    ));

    let server_maximum = vec![0; 8_388_605];
    assert!(matches!(
        decode_server_body(
            ServerOpcode::new(u16::MAX),
            &server_maximum,
            &limits,
            &context
        ),
        Err(DispatchError::Opcode(OpcodeError::UnknownOpcode { .. }))
    ));
    let server_over = vec![0; 8_388_606];
    assert!(matches!(
        decode_server_body(ServerOpcode::new(u16::MAX), &server_over, &limits, &context),
        Err(DispatchError::Frame(FrameError::ServerFrameTooLarge {
            body_length: 8_388_606,
            maximum: 8_388_605,
        }))
    ));

    let maximum_payload = ServerWorldMessage::Payload(ServerWorldPayload::SmsgWardenData(
        SmsgWardenData::new(vec![0; 8_388_605]),
    ));
    let prepared = maximum_payload
        .prepare_body(ZlibCompressionLevel::None)
        .expect("maximum server body prepares");
    assert_eq!(prepared.body_len(), 8_388_605);
    let maximum_body = prepared.into_body();
    assert_eq!(maximum_body.len(), 8_388_605);
    assert!(maximum_body.iter().all(|byte| *byte == 0));
    let overlong_payload = ServerWorldMessage::Payload(ServerWorldPayload::SmsgWardenData(
        SmsgWardenData::new(vec![0; 8_388_606]),
    ));
    assert!(matches!(
        overlong_payload.encode_body(ZlibCompressionLevel::None),
        Err(DispatchError::Frame(FrameError::ServerFrameTooLarge {
            body_length: 8_388_606,
            maximum: 8_388_605,
        }))
    ));
}

#[test]
fn public_server_dispatch_routes_owned_payloads_and_preserves_catalog_errors() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let bot_check_bytes = fixture(include_str!(
        "fixtures/spec_064/smsg-check-for-bots-raw-16.hex"
    ));
    let bot_check =
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgCheckForBots(SmsgCheckForBots {
            key: [
                0x10, 0x32, 0x54, 0x76, 0x98, 0xBA, 0xDC, 0xFE, 0x01, 0x23, 0x45, 0x67, 0x89, 0xAB,
                0xCD, 0xEF,
            ],
        }));
    let decoded_bot_check = decode_server_body(
        ServerOpcode::new(SmsgCheckForBots::OPCODE),
        &bot_check_bytes,
        &limits,
        &context,
    )
    .expect("SPEC-064 bot-check route is successful server dispatch");
    assert_eq!(decoded_bot_check, bot_check);
    assert_eq!(decoded_bot_check.opcode().value(), SmsgCheckForBots::OPCODE);
    assert_eq!(
        decoded_bot_check
            .encode_body(ZlibCompressionLevel::None)
            .expect("public server dispatch encodes bot-check body"),
        bot_check_bytes
    );

    let movie_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-one-movie.hex"
    ));
    let decoded_movie = decode_server_body(
        ServerOpcode::new(SmsgMultiplePackets::OPCODE),
        &movie_bytes,
        &limits,
        &context,
    )
    .expect("implemented 0x04CD composition dispatches publicly");
    assert!(matches!(
        decoded_movie,
        ServerWorldMessage::MultiplePackets(_)
    ));
    assert_eq!(decoded_movie.opcode().value(), SmsgMultiplePackets::OPCODE);
    assert_eq!(
        decoded_movie
            .encode_body(ZlibCompressionLevel::None)
            .expect("public multiple-packets dispatcher preserves bytes"),
        movie_bytes
    );

    assert!(matches!(
        decode_server_body(ServerOpcode::new(0xFFFF), &[], &limits, &context),
        Err(DispatchError::Opcode(OpcodeError::UnknownOpcode { .. }))
    ));
    assert!(matches!(
        decode_server_body(ServerOpcode::new(0x04CA), &[], &limits, &context),
        Err(DispatchError::Opcode(
            OpcodeError::KnownUnimplemented { .. }
        ))
    ));
    assert!(matches!(
        decode_server_body(ServerOpcode::new(0x01ED), &[], &limits, &context),
        Err(DispatchError::Opcode(OpcodeError::WrongDirection { .. }))
    ));
}

#[test]
fn constructor_encodes_spec064_bot_check_child_before_following_movie() {
    let expected = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-check-for-bots-and-movie.hex"
    ));
    let bot_check_bytes = fixture(include_str!(
        "fixtures/spec_064/smsg-check-for-bots-raw-16.hex"
    ));
    let key: [u8; 16] = bot_check_bytes
        .as_slice()
        .try_into()
        .expect("SPEC-064 fixture contains exactly 16 bytes");
    let message = SmsgMultiplePackets::try_new(vec![vec![
        ServerWorldPayload::SmsgCheckForBots(SmsgCheckForBots { key }),
        ServerWorldPayload::SmsgTriggerMovie(SmsgTriggerMovie {
            movie_id: 0x1234_5678,
        }),
    ]])
    .expect("fixed-width bot check may be followed by a typed sibling");

    assert_eq!(message.sequence_count(), 1);
    assert_eq!(
        message
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed bot-check child encodes"),
        expected
    );
    assert_eq!(
        SmsgMultiplePackets::decode_body(&expected)
            .expect("bot-check child and following movie decode")
            .sequence(0)
            .expect("root sequence exists")
            .len(),
        2
    );
}

#[test]
fn nested_child_errors_keep_opcode_and_absolute_body_offset() {
    let truncated_opcode = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-truncated-opcode.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&truncated_opcode),
        Err(EnvelopeError::Read(ReadError::Truncated {
            offset: 0,
            needed: 2,
            remaining: 1,
        }))
    ));

    let truncated_body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-truncated-body.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&truncated_body),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 0,
            source,
        }) if opcode.value() == SmsgTriggerMovie::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Liveness(
                LivenessError::Read(ReadError::Truncated {
                    offset: 2,
                    needed: 4,
                    remaining: 3,
                })
            ))
    ));

    let nested_truncated = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-nested-truncated-body.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&nested_truncated),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            offset: 2,
            source,
        }) if opcode.value() == SmsgTriggerMovie::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::Liveness(
                LivenessError::Read(ReadError::Truncated {
                    offset: 4,
                    needed: 4,
                    remaining: 3,
                })
            ))
    ));
}

#[test]
fn unknown_wrong_direction_and_known_unimplemented_children_are_distinct() {
    let unknown = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-unknown-child.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&unknown),
        Err(EnvelopeError::MultiplePacketsChild {
            offset: 0,
            source,
            ..
        }) if matches!(source.as_ref(), ServerPayloadError::Opcode(
            OpcodeError::UnknownOpcode {
                opcode: OpcodeValue::Server(opcode),
                ..
            }
        ) if opcode.value() == u16::MAX)
    ));

    let wrong_direction = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-wrong-direction.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&wrong_direction),
        Err(EnvelopeError::MultiplePacketsChild {
            offset: 0,
            source,
            ..
        }) if matches!(source.as_ref(), ServerPayloadError::Opcode(
            OpcodeError::WrongDirection {
                opcode: OpcodeValue::Server(opcode),
                ..
            }
        ) if opcode.value() == 0x01ED)
    ));

    let known_unimplemented = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-known-unimplemented.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body(&known_unimplemented),
        Err(EnvelopeError::MultiplePacketsChild {
            offset: 0,
            source,
            ..
        }) if matches!(source.as_ref(), ServerPayloadError::Opcode(
            OpcodeError::KnownUnimplemented {
                opcode: OpcodeValue::Server(opcode),
                ..
            }
        ) if opcode.value() == 0x04CA)
    ));
}

#[test]
fn pong_child_uses_liveness_owner_codec_and_exact_literal() {
    let bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-pong.hex"
    ));
    let decoded = SmsgMultiplePackets::decode_body(&bytes)
        .expect("SPEC-016 pong payload decodes through typed server child routing");
    assert_eq!(
        decoded.sequence(0),
        Some(
            [ServerWorldPayload::SmsgPong(SmsgPong {
                sequence: 0x1234_5678,
            })]
            .as_slice()
        )
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed pong child encodes exactly"),
        bytes
    );
}

#[test]
fn liveness_children_route_to_owner_codecs_with_exact_bytes() {
    let cases = [
        (
            include_str!("fixtures/spec_068/smsg-multiple-packets-logout-response.hex"),
            ServerWorldPayload::SmsgLogoutResponse(SmsgLogoutResponse {
                result: LogoutResult::new(0x1122_3344),
                instant: 0xFE,
            }),
        ),
        (
            include_str!("fixtures/spec_068/smsg-multiple-packets-logout-cancel-ack.hex"),
            ServerWorldPayload::SmsgLogoutCancelAck(SmsgLogoutCancelAck::new()),
        ),
        (
            include_str!("fixtures/spec_068/smsg-multiple-packets-login-time.hex"),
            ServerWorldPayload::SmsgLoginSettimespeed(SmsgLoginSettimespeed {
                time: PackedCalendarTime::from_bits(0x1673_320A),
                speed: F32Bits::from_bits(0x3C88_888A),
                holiday_offset_bits: 0,
            }),
        ),
        (
            include_str!("fixtures/spec_068/smsg-multiple-packets-time-sync-request.hex"),
            ServerWorldPayload::SmsgTimeSyncRequest(SmsgTimeSyncRequest { counter: u32::MAX }),
        ),
    ];

    for (literal, expected) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgMultiplePackets::decode_body(&bytes)
            .expect("SPEC-016 liveness child decodes through typed owner route");
        assert_eq!(decoded.sequence_count(), 1);
        assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&expected)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed liveness child re-encodes"),
            bytes
        );
    }
}

#[test]
fn warden_remainder_is_terminal_and_retains_opcode_looking_bytes() {
    let bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-warden-remainder.hex"
    ));
    let decoded = SmsgMultiplePackets::decode_body(&bytes)
        .expect("Warden body owns all bytes after its opcode");
    assert_eq!(decoded.sequence_count(), 1);
    assert_eq!(
        decoded.sequence(0),
        Some(
            [ServerWorldPayload::SmsgWardenData(SmsgWardenData::new(
                vec![0x44, 0x4D, 0x00,]
            ))]
            .as_slice()
        )
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("opaque Warden remainder re-encodes exactly"),
        bytes
    );

    let payload = ServerWorldPayload::SmsgWardenData(SmsgWardenData::new(vec![0x44]));
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![
            vec![payload.clone()],
            vec![ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new())],
        ]),
        Err(EnvelopeError::SuffixConsumerNotLast {
            sequence_index: 0,
            message_index: 0,
            opcode,
        }) if opcode.value() == SmsgWardenData::OPCODE
    ));
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![vec![
            payload,
            ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
        ]]),
        Err(EnvelopeError::SuffixConsumerNotLast {
            sequence_index: 0,
            message_index: 0,
            opcode,
        }) if opcode.value() == SmsgWardenData::OPCODE
    ));
}

#[test]
fn addon_context_counts_follow_nested_wire_order_and_fail_exactly() {
    let limits = WorldDecodeLimits::new(1024);
    let zero_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-addon-info-zero-count.hex"
    ));
    let empty_addon = SmsgAddonInfo::new(Vec::new(), Vec::new());
    let zero_context = ServerDecodeContext {
        expected_addon_counts: &[0],
        kick_reason_contexts: &[],
    };
    let decoded_zero =
        SmsgMultiplePackets::decode_body_with_context(&zero_bytes, &limits, &zero_context)
            .expect("zero-count addon context decodes");
    assert_eq!(
        decoded_zero.sequence(0),
        Some(std::slice::from_ref(&ServerWorldPayload::SmsgAddonInfo(
            empty_addon.clone(),
        )))
    );

    let one_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-addon-info-one-count-with-sibling.hex"
    ));
    let addon =
        AddonRecord::try_new(0, 0, None, 0, None).expect("zero addon selectors omit selected data");
    let one_addon = SmsgAddonInfo::new(vec![addon.clone()], Vec::new());
    let one_context = ServerDecodeContext {
        expected_addon_counts: &[1],
        kick_reason_contexts: &[],
    };
    let decoded_one =
        SmsgMultiplePackets::decode_body_with_context(&one_bytes, &limits, &one_context)
            .expect("context-counted addon body leaves sibling boundary intact");
    assert_eq!(
        decoded_one.sequence(0),
        Some(
            [
                ServerWorldPayload::SmsgAddonInfo(one_addon),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]
            .as_slice()
        )
    );

    let nested_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-addon-info-nested-count-order.hex"
    ));
    let nested_context = ServerDecodeContext {
        expected_addon_counts: &[0, 1],
        kick_reason_contexts: &[],
    };
    let nested =
        SmsgMultiplePackets::decode_body_with_context(&nested_bytes, &limits, &nested_context)
            .expect("addon context cursor follows depth-first wire order");
    assert_eq!(nested.sequence_count(), 2);
    assert_eq!(
        nested.sequence(0),
        Some(std::slice::from_ref(&ServerWorldPayload::SmsgAddonInfo(
            empty_addon,
        )))
    );
    assert_eq!(
        nested.sequence(1),
        Some(std::slice::from_ref(&ServerWorldPayload::SmsgAddonInfo(
            SmsgAddonInfo::new(vec![addon], Vec::new()),
        )))
    );

    let missing_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    assert!(matches!(
        SmsgMultiplePackets::decode_body_with_context(&zero_bytes, &limits, &missing_context),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            source,
            ..
        }) if opcode.value() == SmsgAddonInfo::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::MissingAddonCountContext {
                message_index: 0,
            })
    ));

    let unused_context = ServerDecodeContext {
        expected_addon_counts: &[0],
        kick_reason_contexts: &[],
    };
    let logout = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-logout-cancel-ack.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body_with_context(&logout, &limits, &unused_context),
        Err(EnvelopeError::ServerPayloadContext { source })
            if matches!(source.as_ref(), ServerPayloadError::UnusedAddonCountContext {
                unused: 1,
            })
    ));
}

#[test]
fn kick_reason_context_selects_terminal_body_and_seed_layout() {
    let limits = WorldDecodeLimits::new(1024);
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-kick-reason-empty.hex"
    ));
    let active_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[KickReasonContext::Active],
    };
    let empty =
        SmsgMultiplePackets::decode_body_with_context(&empty_bytes, &limits, &active_context)
            .expect("empty kick-reason body retains default reason");
    assert_eq!(
        empty.sequence(0),
        Some(std::slice::from_ref(&ServerWorldPayload::SmsgKickReason(
            SmsgKickReason {
                reason: None,
                token_seed: None,
            },
        )))
    );

    let reason_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-kick-reason-active-no-seed.hex"
    ));
    let reason = SmsgKickReason {
        reason: Some(7),
        token_seed: None,
    };
    let reason_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[KickReasonContext::InactiveOrSuspended],
    };
    let decoded_reason =
        SmsgMultiplePackets::decode_body_with_context(&reason_bytes, &limits, &reason_context)
            .expect("inactive glue state accepts reason-only body");
    assert_eq!(
        decoded_reason.sequence(0),
        Some(std::slice::from_ref(&ServerWorldPayload::SmsgKickReason(
            reason,
        )))
    );

    let seed_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-kick-reason-active-seed.hex"
    ));
    let seed = [
        0x4D, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
        0x0E,
    ];
    let kick = SmsgKickReason {
        reason: Some(7),
        token_seed: Some(seed),
    };
    let decoded_seed =
        SmsgMultiplePackets::decode_body_with_context(&seed_bytes, &limits, &active_context)
            .expect("active glue state selects fixed 16-byte seed");
    assert_eq!(
        decoded_seed.sequence(0),
        Some(std::slice::from_ref(&ServerWorldPayload::SmsgKickReason(
            kick,
        )))
    );
}

#[test]
fn kick_reason_requires_exact_context_and_is_terminal() {
    let limits = WorldDecodeLimits::new(1024);
    let seed = [
        0x4D, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
        0x0E,
    ];
    let payload = ServerWorldPayload::SmsgKickReason(SmsgKickReason {
        reason: Some(7),
        token_seed: Some(seed),
    });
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
        }) if opcode.value() == SmsgKickReason::OPCODE
    ));
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![vec![payload], Vec::new()]),
        Err(EnvelopeError::SuffixConsumerNotLast { .. })
    ));

    let empty_bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-kick-reason-empty.hex"
    ));
    let missing_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    assert!(matches!(
        SmsgMultiplePackets::decode_body_with_context(&empty_bytes, &limits, &missing_context),
        Err(EnvelopeError::MultiplePacketsChild {
            opcode,
            source,
            ..
        }) if opcode.value() == SmsgKickReason::OPCODE
            && matches!(source.as_ref(), ServerPayloadError::MissingKickReasonContext {
                message_index: 0,
            })
    ));
    let unused_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[KickReasonContext::Active],
    };
    let logout = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-logout-cancel-ack.hex"
    ));
    assert!(matches!(
        SmsgMultiplePackets::decode_body_with_context(&logout, &limits, &unused_context),
        Err(EnvelopeError::ServerPayloadContext { source })
            if matches!(source.as_ref(), ServerPayloadError::UnusedKickReasonContext {
                unused: 1,
            })
    ));
}

#[test]
fn trade_status_extended_remainder_is_one_terminal_child() {
    let message = SmsgTradeStatusExtended {
        update: TradeUpdate {
            side: 1,
            trade_id: 0x0403_0201,
            client_state_index: 0x0807_0605,
            state_index: 0x0C0B_0A09,
            money: 0x100F_0E0D,
            enchant_spell: 0x1413_1211,
            items: vec![TradeItem {
                slot: 0x4D,
                item_id: 0,
                display_id: 0,
                stack_count: 0,
                wrapped: 0,
                gift_creator: Guid::new(0),
                enchantment: 0,
                socket_enchantments: [0; 3],
                item_creator: Guid::new(0),
                spell_charges: 0,
                suffix_factor: 0,
                random_property_id: 0,
                lock_id: 0,
                max_durability: 0,
                durability: 0,
            }],
        },
    };
    let payload = ServerWorldPayload::SmsgTradeStatusExtended(message);
    let bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-trade-status-extended-remainder.hex"
    ));
    assert_eq!(bytes.len(), 96, "fixture contains one 73-byte record");
    let decoded = SmsgMultiplePackets::decode_body(&bytes)
        .expect("trade update record stream reaches body end");
    assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("trade update encodes exact literal"),
        bytes
    );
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
        }) if opcode.value() == SmsgTradeStatusExtended::OPCODE
    ));
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![vec![payload], Vec::new()]),
        Err(EnvelopeError::SuffixConsumerNotLast { .. })
    ));
}

#[test]
fn raid_target_update_remainder_branches_are_terminal() {
    let entry = RaidTargetEntry {
        index: 0x4D,
        target: Guid::new(0x0706_0504_0302_0100),
    };
    let cases = [
        (
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-raid-target-update-remainder.hex"
            ),
            SmsgRaidTargetUpdate::Full {
                marker: NonZeroU8::new(1).expect("one is nonzero"),
                entries: vec![entry],
            },
        ),
        (
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-raid-target-update-partial-remainder.hex"
            ),
            SmsgRaidTargetUpdate::Partial {
                setter: Guid::new(0x0123_4567_89AB_CDEF),
                entries: vec![entry],
            },
        ),
    ];

    for (literal, message) in cases {
        let payload = ServerWorldPayload::SmsgRaidTargetUpdate(message);
        let bytes = fixture(literal);
        let decoded =
            SmsgMultiplePackets::decode_body(&bytes).expect("raid-target remainder branch decodes");
        assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("raid-target branch encodes exact bytes"),
            bytes
        );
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
            }) if opcode.value() == SmsgRaidTargetUpdate::OPCODE
        ));
        assert!(matches!(
            SmsgMultiplePackets::try_new(vec![vec![payload], Vec::new()]),
            Err(EnvelopeError::SuffixConsumerNotLast { .. })
        ));
    }
}

#[test]
fn aura_update_remainder_is_one_terminal_child() {
    let aura_update = SmsgAuraUpdateAll::try_new(Guid::new(0), vec![AuraUpdate::removed(0x4D)])
        .expect("removal aura record is representable");
    let payload = ServerWorldPayload::SmsgAuraUpdateAll(aura_update);
    let bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-aura-update-all-remainder.hex"
    ));
    let decoded =
        SmsgMultiplePackets::decode_body(&bytes).expect("complete aura-update remainder decodes");
    assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("aura-update remainder encodes exactly"),
        bytes
    );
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
        }) if opcode.value() == SmsgAuraUpdateAll::OPCODE
    ));
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![vec![payload], Vec::new()]),
        Err(EnvelopeError::SuffixConsumerNotLast { .. })
    ));
}

#[test]
fn spell_cooldown_remainder_is_one_terminal_child() {
    let cooldown = SmsgSpellCooldown::try_new(
        Guid::new(0x0807_0605_0403_0201),
        0xA5,
        vec![SpellCooldownEntry::new(0x4D, 0x1234_5678)],
    )
    .expect("raw cooldown fields are representable");
    let payload = ServerWorldPayload::SmsgSpellCooldown(cooldown);
    let bytes = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-spell-cooldown-remainder.hex"
    ));
    let decoded =
        SmsgMultiplePackets::decode_body(&bytes).expect("complete cooldown remainder decodes");
    assert_eq!(decoded.sequence(0), Some(std::slice::from_ref(&payload)));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("cooldown remainder encodes exactly"),
        bytes
    );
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
        }) if opcode.value() == SmsgSpellCooldown::OPCODE
    ));
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![vec![payload], Vec::new()]),
        Err(EnvelopeError::SuffixConsumerNotLast { .. })
    ));
}
