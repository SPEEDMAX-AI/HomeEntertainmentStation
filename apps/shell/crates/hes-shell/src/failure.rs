//! F-39: what 12.0·6 shows when the hub refuses to start something.
//!
//! The hub answers a refused confirm with `{"error":{"code","message"}}` (V0.2-WIRE §3/§4),
//! and the shell used to throw that away and always print the generic "Can’t play this file" — so a
//! missing app, a session conflict and an unknown `offerId` all read as a format problem. Now
//! the hub's own words go on screen; the generic sentence is only for a failure that carried no
//! message at all (the hub being unreachable, or a 5xx).

use hes_client::{ClientError, HubApiError, ItemRef};

/// R4 #61: a single photo is a detail page whose confirm has nothing to send - the hub offered no
/// action and marked the item `runnable: {ok: false, reasonCode: "unsupported-format"}`. That is
/// the same dialog the 409 path draws (FAILURE-COPY.md), in the shell because there is no request
/// to make; the item's title goes in the body the way the hub words a refusal.
pub fn unsupported_format_copy(item: &ItemRef) -> Option<(String, String)> {
    let runnable = item.runnable.as_ref()?;
    if runnable.ok || runnable.reason_code.as_deref() != Some(hes_client::reason::UNSUPPORTED_FORMAT) {
        return None;
    }
    let title = item.title.trim();
    let title = if title.is_empty() { "this item" } else { title };
    Some((
        "Can’t play this file".to_string(),
        format!("{title} uses a format this box can’t play."),
    ))
}

/// Codes whose `message` is a sentence written **for the screen** (FAILURE-COPY.md: the shell shows
/// the hub's words and never writes its own for a code the table does not name).
///
/// Anything else is a hub-internal failure: its message can carry a file path, an entity id or
/// other log detail (`cannot read file: entity not found` is the one the visual design review saw
/// on screen), which FAILURE-COPY rule 3 keeps off the TV. Such a failure falls back to the
/// generic 12.0·6 sentence instead of printing raw backend text.
const USER_FACING_CODES: &[&str] = &["NOT_PLAYABLE", "INVALID_ARGUMENT", "SESSION_CONFLICT"];

/// `Some((title, body))` to draw on 12.0·6, `None` to fall back to the generic sentence.
///
/// Three shapes, in the order the hub sends them:
/// - **`title` + `body`** - the failures that are a dialog of their own (a device step that
///   failed, an unsupported format, a misconfigured or unreachable source) arrive as two fields
///   the hub composed from `FAILURE-COPY.md`, and are drawn as two: title on top, body underneath.
/// - **only `message`** - an unknown `offerId`, a session conflict, a missing core: shown verbatim
///   with no body under it, but **only for a code in `USER_FACING_CODES`**. A message that comes
///   without that shape is hub-internal detail, not copy (P1-14).
/// - **no hub answer at all** (unreachable, timeout, a 5xx) - `None`, so the caller keeps the
///   generic "Can’t play this file" sentence.
pub fn plan_failure_copy(error: &ClientError) -> Option<(String, String)> {
    let ClientError::Api(HubApiError { status, code, message, title, body, .. }) = error else {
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
    // A message-only refusal is only copy when the hub wrote it for the screen; an unknown code's
    // message is log detail (P1-14) and must not reach the TV.
    if !USER_FACING_CODES.contains(&code.as_str()) {
        return None;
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

    fn item(title: &str, runnable: Option<hes_client::Runnable>) -> ItemRef {
        ItemRef {
            id: "item-1".into(),
            kind: "photo".into(),
            title: title.into(),
            source_id: "folder".into(),
            subtitle: None,
            canonical_id: None,
            related_ids: Vec::new(),
            artwork: None,
            badges: Vec::new(),
            progress: None,
            runnable,
            actions: Vec::new(),
            live: None,
            retro: None,
            input: None,
            meta: None,
        }
    }

    #[test]
    fn an_unsupported_format_item_shows_the_format_dialog_and_nothing_else_does() {
        // R4 #61: a single photo has no action and keeps `runnable.unsupported-format`, so the
        // detail page's confirm has nothing to send - it now shows the F-39 dialog the 409 path
        // draws instead of returning in silence.
        let unsupported = hes_client::Runnable {
            ok: false,
            reason_code: Some(hes_client::reason::UNSUPPORTED_FORMAT.into()),
            reason: Some("image/jpeg is not playable".into()),
        };
        assert_eq!(
            unsupported_format_copy(&item("Night market", Some(unsupported))),
            Some((
                "Can’t play this file".to_string(),
                "Night market uses a format this box can’t play.".to_string()
            ))
        );
        // A runnable item, another reason token, or no `runnable` at all is not this dialog.
        let runnable = hes_client::Runnable { ok: true, reason_code: None, reason: None };
        assert_eq!(unsupported_format_copy(&item("Night market", Some(runnable))), None);
        let offline = hes_client::Runnable {
            ok: false,
            reason_code: Some(hes_client::reason::OFFLINE.into()),
            reason: None,
        };
        assert_eq!(unsupported_format_copy(&item("Night market", Some(offline))), None);
        assert_eq!(unsupported_format_copy(&item("Night market", None)), None);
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

        // A title without a body is not a dialog of two fields either - the message says it all
        // (a user-facing code, so it may show its message).
        let half = api(409, "NOT_PLAYABLE", "Can’t reach tv-avd", Some("Can’t reach tv-avd"), None);
        assert_eq!(
            plan_failure_copy(&half),
            Some(("Can’t reach tv-avd".to_string(), String::new()))
        );

        // P1-14 (visual design review): a message that came without a `title`+`body` pair and
        // without a user-facing code is hub-internal detail, not copy. The build printed
        // `cannot read file: entity not found` on the TV; it must fall back to the generic
        // sentence instead (FAILURE-COPY rule 3: no logs, no internal detail).
        let raw = api(
            404,
            "NOT_FOUND",
            "读不到文件：entity not found",
            None,
            None,
        );
        assert_eq!(plan_failure_copy(&raw), None, "raw backend text never reaches the TV");
        assert_eq!(plan_failure_copy(&api(500, "INTERNAL", "cannot read file", None, None)), None);

        // No message, a 5xx, or not reaching the hub at all: the generic 12.0·6 sentence.
        assert!(plan_failure_copy(&api(409, "NOT_PLAYABLE", "  ", None, None)).is_none());
        assert!(plan_failure_copy(&api(503, "UNAVAILABLE", "try later", None, None)).is_none());
        assert!(plan_failure_copy(&api(500, "INTERNAL", "boom", Some("x"), Some("y"))).is_none());
        assert!(plan_failure_copy(&ClientError::Http("connection refused".to_string())).is_none());
        assert!(plan_failure_copy(&ClientError::Decode("bad json".to_string())).is_none());
    }
}