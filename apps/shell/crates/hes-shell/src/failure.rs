//! F-39: what 12.0·6 shows when the hub refuses to start something.
//!
//! The hub answers a refused confirm with `{"error":{"code","message"}}` (V0.2-WIRE §3/§4),
//! and the shell used to throw that away and always print the generic "Can’t play this file" — so a
//! missing app, a session conflict and an unknown `offerId` all read as a format problem. Now
//! the hub's own words go on screen; the generic sentence is only for a failure that carried no
//! message at all (the hub being unreachable, or a 5xx).

use hes_client::{ClientError, HubApiError};

/// `Some((title, body))` to draw on 12.0·6, `None` to fall back to the generic sentence.
///
/// Three shapes, in the order the hub sends them:
/// - **`title` + `body`** - the failures that are a dialog of their own (a device step that
///   failed, an unsupported format) arrive as two fields and are drawn as two: title on top,
///   body underneath.
/// - **only `message`** - an unknown `offerId`, a session conflict, a missing core. The message is
///   shown verbatim with no body under it; the shell neither re-cuts nor re-words it.
/// - **no hub answer at all** (unreachable, timeout, a 5xx) - `None`, so the caller keeps the
///   generic "Can’t play this file" sentence.
pub fn plan_failure_copy(error: &ClientError) -> Option<(String, String)> {
    let ClientError::Api(HubApiError { status, message, title, body, .. }) = error else {
        return None;
    };
    // A 5xx is the hub's own trouble, not something it said about this item.
    if *status >= 500 {
        return None;
    }
    let title = title.as_deref().map(str::trim).unwrap_or_default();
    let body = body.as_deref().map(str::trim).unwrap_or_default();
    if !title.is_empty() && !body.is_empty() {
        return Some((title.to_string(), body.to_string()));
    }
    let message = message.trim();
    (!message.is_empty()).then(|| (message.to_string(), String::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api(status: u16, code: &str, message: &str, title: Option<&str>, body: Option<&str>) -> ClientError {
        ClientError::Api(HubApiError {
            status,
            code: code.to_string(),
            message: message.to_string(),
            title: title.map(str::to_string),
            body: body.map(str::to_string),
        })
    }

    #[test]
    fn a_hub_refusal_is_shown_in_the_hubs_own_words() {
        // A device step that failed: two fields, drawn as a title and a body.
        let refused = api(
            409,
            "NOT_PLAYABLE",
            "Can’t open this on the TV QA Bad Package needs an app that is no longer on tv-avd.",
            Some("Can’t open this on the TV"),
            Some("QA Bad Package needs an app that is no longer on tv-avd."),
        );
        assert_eq!(
            plan_failure_copy(&refused),
            Some((
                "Can’t open this on the TV".to_string(),
                "QA Bad Package needs an app that is no longer on tv-avd.".to_string()
            ))
        );

        // An unsupported format comes the same way.
        let photo = api(
            409,
            "NOT_PLAYABLE",
            "Can’t play this file Night market uses a format this box can’t play.",
            Some("Can’t play this file"),
            Some("Night market uses a format this box can’t play."),
        );
        assert_eq!(
            plan_failure_copy(&photo),
            Some((
                "Can’t play this file".to_string(),
                "Night market uses a format this box can’t play.".to_string()
            ))
        );

        // Only a message (an unknown version, a session conflict): the message, word for word,
        // and nothing under it - it must never fall back to the format sentence.
        for (status, code, message) in [
            (400, "INVALID_ARGUMENT", "This item has no such version: 2160p."),
            (409, "SESSION_CONFLICT", "Something else is already playing."),
        ] {
            let error = api(status, code, message, None, None);
            assert_eq!(
                plan_failure_copy(&error),
                Some((message.to_string(), String::new())),
                "{code} keeps the hub's message"
            );
        }

        // A title without a body is not a dialog of two fields either - the message says it all.
        let half = api(409, "NOT_PLAYABLE", "Can’t reach tv-avd", Some("Can’t reach tv-avd"), None);
        assert_eq!(
            plan_failure_copy(&half),
            Some(("Can’t reach tv-avd".to_string(), String::new()))
        );

        // No message, a 5xx, or not reaching the hub at all: the generic 12.0·6 sentence.
        assert!(plan_failure_copy(&api(409, "NOT_PLAYABLE", "  ", None, None)).is_none());
        assert!(plan_failure_copy(&api(503, "UNAVAILABLE", "try later", None, None)).is_none());
        assert!(plan_failure_copy(&api(500, "INTERNAL", "boom", Some("x"), Some("y"))).is_none());
        assert!(plan_failure_copy(&ClientError::Http("connection refused".to_string())).is_none());
        assert!(plan_failure_copy(&ClientError::Decode("bad json".to_string())).is_none());
    }
}