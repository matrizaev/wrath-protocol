//! The single fixed target is shared metadata, not codec coverage.

use wrath_protocol::types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION};

#[test]
fn fixed_target_is_build_12340_with_login_protocol_eight() {
    assert_eq!(CLIENT_BUILD, 12_340);
    assert_eq!(CLIENT_VERSION, [3, 3, 5]);
    assert_eq!(LOGIN_PROTOCOL_VERSION, 8);
}
