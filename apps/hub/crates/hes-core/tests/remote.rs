//! Remote-library copy (V0.2-WIRE §4): unreachable, rejected credentials and a missing setting
//! are different problems and must read differently; none may promise items that were never
//! scanned.

use hes_core::{remote_error_kind_from, remote_source_error_copy, RemoteErrorKind};

#[test]
fn an_unreachable_server_and_a_rejected_sign_in_read_differently() {
    let offline = remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Offline, 412, "");
    assert_eq!(offline.title, "Home Jellyfin is not answering");
    assert_eq!(
        offline.body,
        "Home Jellyfin did not answer. The 412 items from the last scan are still listed, but they cannot play until it is back."
    );
    assert_eq!(offline.action, Some("Try again"));
    assert_eq!(RemoteErrorKind::Offline.reason_code(), "offline");

    let unauthorized =
        remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Unauthorized, 412, "");
    assert_eq!(unauthorized.title, "Home Jellyfin rejected the sign-in");
    assert!(unauthorized.body.contains("refused the credentials"));
    assert_eq!(unauthorized.action, Some("Try again"));
    assert_eq!(RemoteErrorKind::Unauthorized.reason_code(), "unknown");
    assert_ne!(offline.body, unauthorized.body);

    // Nothing scanned yet: no invented item counts.
    let empty = remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Offline, 0, "");
    assert_eq!(
        empty.body,
        "Home Jellyfin did not answer, and nothing has been scanned from it yet."
    );
    assert!(!empty.body.contains("0 items"));
    let empty_unauthorized =
        remote_source_error_copy("Home Jellyfin", RemoteErrorKind::Unauthorized, 0, "");
    assert!(empty_unauthorized.body.contains("Nothing has been scanned"));
}

#[test]
fn a_missing_setting_is_never_described_as_the_server_not_answering() {
    // F-33: a source declared without credentials was reported as "Emby is not answering".
    let config = remote_source_error_copy(
        "emby-toml",
        RemoteErrorKind::Config,
        0,
        "this source needs a token, or a username and password",
    );
    assert_eq!(config.title, "emby-toml isn't set up yet");
    assert!(config.body.contains("needs a token, or a username and password"), "{}", config.body);
    assert!(!config.body.contains("did not answer"), "{}", config.body);
    // Retrying cannot fix a missing setting: no primary button.
    assert_eq!(config.action, None);
    assert_eq!(RemoteErrorKind::Config.reason_code(), "config");

    // The stored error text round-trips to the config kind, not to Offline.
    let stored = hes_core::config_error("this source needs a token, or a username and password");
    assert_eq!(remote_error_kind_from(&stored), RemoteErrorKind::Config);
    assert_eq!(remote_error_kind_from("offline: unreachable"), RemoteErrorKind::Offline);
    assert_eq!(remote_error_kind_from("unknown: 401"), RemoteErrorKind::Unauthorized);
}
