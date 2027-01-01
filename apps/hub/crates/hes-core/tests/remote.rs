//! Remote-library copy (V0.2-WIRE §4): unreachable and rejected credentials are different
//! problems and must read differently; neither may promise items that were never scanned.

use hes_core::{remote_source_error_copy, RemoteErrorKind};

#[test]
fn an_unreachable_server_and_a_rejected_sign_in_read_differently() {
    let offline = remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Offline, 412);
    assert_eq!(offline.title, "Home Jellyfin is not answering");
    assert_eq!(
        offline.body,
        "Home Jellyfin did not answer. The 412 items from the last scan are still listed, but they cannot play until it is back."
    );
    assert_eq!(offline.action, "Try again");
    assert_eq!(RemoteErrorKind::Offline.reason_code(), "offline");

    let unauthorized =
        remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Unauthorized, 412);
    assert_eq!(unauthorized.title, "Home Jellyfin rejected the sign-in");
    assert!(unauthorized.body.contains("refused the credentials"));
    assert_eq!(unauthorized.action, "Try again");
    assert_eq!(RemoteErrorKind::Unauthorized.reason_code(), "unknown");
    assert_ne!(offline.body, unauthorized.body);

    // Nothing scanned yet: no invented item counts.
    let empty = remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Offline, 0);
    assert_eq!(
        empty.body,
        "Home Jellyfin did not answer, and nothing has been scanned from it yet."
    );
    assert!(!empty.body.contains("0 items"));
    let empty_unauthorized =
        remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Unauthorized, 0);
    assert!(empty_unauthorized.body.contains("Nothing has been scanned"));
}
