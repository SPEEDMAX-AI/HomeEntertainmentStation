//! Offer identity, version labels and which offer the hub picks by default (V0.2-WIRE §7).
//!
//! An `Item`'s offers are the executable paths a connector produced. A film a remote library holds
//! in several resolutions has one `play` offer per version (`item:<id>#<MediaSourceId>`); the shell
//! shows them as `versions[]` and sends back an `offerId` (`POST /v1/action-plans`).
//!
//! Offers live in a table without ids (and are replaced wholesale on every scan), so the wire id
//! is **derived** from what identifies the offer: its connector, action and locator. Same offer,
//! same id, across rescans and hub restarts - and it stays opaque, so no path or URL leaks onto
//! the wire.

use crate::item::{Item, Offer};
use crate::kind::ActionKind;

/// The wire id of one offer. Opaque and stable; see the module note.
pub fn offer_id(offer: &Offer) -> String {
    let key = format!(
        "{}\u{0}{}\u{0}{}",
        offer.connector_id.as_str(),
        offer.action.as_str(),
        offer.locator
    );
    format!("of_{:08x}", fnv1a(key.as_bytes()))
}

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in bytes {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// What `Offer.quality` reads as on the wire: `2160p` / `1080p` (V0.2-WIRE §7.1).
///
/// The frame height is the number; a server that reported only a width gets 16:9 assumed.
pub fn resolution(offer: &Offer) -> Option<String> {
    let quality = offer.quality.as_ref()?;
    let height = quality.height.or_else(|| {
        quality
            .width
            .map(|width| ((u32::from(width) * 9) + 8) / 16)
            .filter(|height| *height > 0)
    })?;
    (height > 0).then(|| format!("{height}p"))
}

/// The offers that are versions of the same thing: the item's `play` offers, in the order the
/// connector gave them. An input card's `open` offer or a Steam launch is not a version.
pub fn versions(item: &Item) -> Vec<&Offer> {
    offers_for(item, ActionKind::Play)
}

/// One action's offers, in connector order.
pub fn offers_for(item: &Item, action: ActionKind) -> Vec<&Offer> {
    item.offers
        .iter()
        .filter(|offer| offer.action == action)
        .collect()
}

/// The offer the hub picks when the request carries no `offerId`: the highest resolution, then the
/// highest bitrate; a tie keeps connector order. One offer is its own default.
pub fn default_offer_for(item: &Item, action: ActionKind) -> Option<&Offer> {
    let mut best: Option<&Offer> = None;
    for offer in offers_for(item, action) {
        let better = match best {
            None => true,
            Some(current) => rank(offer) > rank(current),
        };
        if better {
            best = Some(offer);
        }
    }
    best
}

/// `(height, width, bitrate)`: what "the better version" means, highest first.
fn rank(offer: &Offer) -> (u32, u32, u32) {
    let Some(quality) = offer.quality.as_ref() else {
        return (0, 0, 0);
    };
    (
        quality.height.unwrap_or(0),
        quality.width.unwrap_or(0),
        quality.bitrate_kbps.unwrap_or(0),
    )
}

/// Which of the item's offers an `offerId` names. Unknown (another item, an older scan, a made-up
/// id) is `None` - the caller refuses the plan rather than picking something else.
pub fn offer_by_id<'a>(item: &'a Item, id: &str) -> Option<&'a Offer> {
    item.offers.iter().find(|offer| offer_id(offer) == id)
}

/// The multi-version badge (V0.2-WIRE §7.1): the highest resolution among the item's versions,
/// as a neutral badge. **Single-version items get nothing.**
pub fn version_badge(item: &Item) -> Option<hes_proto::Badge> {
    let offers = versions(item);
    if offers.len() < 2 {
        return None;
    }
    let best = offers
        .iter()
        .filter_map(|offer| resolution(offer))
        .max_by_key(|text| text.trim_end_matches('p').parse::<u32>().unwrap_or(0))?;
    Some(hes_proto::Badge {
        text: best,
        tone: hes_proto::BadgeTone::Neutral,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::ConnectorId;
    use crate::item::Quality;

    fn offer(locator: &str, height: Option<u32>, bitrate: Option<u32>) -> Offer {
        Offer {
            connector_id: ConnectorId::new("jellyfin"),
            action: ActionKind::Play,
            locator: locator.to_owned(),
            requires: None,
            quality: height.map(|height| Quality {
                width: Some(height * 16 / 9),
                height: Some(height),
                hdr: None,
                bitrate_kbps: bitrate,
            }),
            availability: crate::kind::Availability::Ready,
        }
    }

    fn item(offers: Vec<Offer>) -> Item {
        Item {
            id: crate::ids::ItemId::new("item-1"),
            canonical_id: None,
            kind: crate::kind::ItemKind::Movie,
            title: "Big Buck Bunny".to_owned(),
            subtitle: None,
            overview: None,
            source_id: ConnectorId::new("jellyfin"),
            instance_id: None,
            actions: Item::actions_from_offers(&offers),
            offers,
            artwork: crate::item::Artwork::default(),
            external_ids: Default::default(),
            release_year: None,
            runtime_ms: None,
            genres: Vec::new(),
            original_language: None,
            parent_ref: None,
            season_number: None,
            episode_number: None,
            game: None,
            live: None,
            retro: None,
            input: None,
            runnable: None,
            data: serde_json::Value::Null,
            added_at: None,
        }
    }

    #[test]
    fn an_offer_id_is_derived_from_what_identifies_the_offer() {
        let first = offer("item:movie-1#mediasource_4k", Some(2160), Some(24_000));
        let second = offer("item:movie-1#mediasource_hd", Some(1080), Some(6_000));
        assert_eq!(offer_id(&first), offer_id(&first.clone()));
        assert_ne!(offer_id(&first), offer_id(&second));
        // Opaque: neither the locator nor a path shows in the id the shell sees.
        assert!(offer_id(&first).starts_with("of_"));
        assert!(!offer_id(&first).contains("movie-1"));
    }

    #[test]
    fn the_hub_picks_the_highest_resolution_as_the_default() {
        let hd = offer("item:movie-1#mediasource_hd", Some(1080), Some(6_000));
        let uhd = offer("item:movie-1#mediasource_4k", Some(2160), Some(24_000));
        let item = item(vec![hd.clone(), uhd.clone()]);
        let picked = default_offer_for(&item, ActionKind::Play).expect("a default");
        assert_eq!(picked.locator, uhd.locator);
        // And the same id round-trips back to the same offer.
        let resolved = offer_by_id(&item, &offer_id(&hd)).expect("resolved");
        assert_eq!(resolved.locator, hd.locator);
        assert!(offer_by_id(&item, "of_deadbeef").is_none());
    }

    #[test]
    fn resolution_reads_as_2160p_and_falls_back_to_a_16_9_width() {
        assert_eq!(resolution(&offer("a", Some(2160), None)).as_deref(), Some("2160p"));
        let width_only = Offer {
            quality: Some(Quality {
                width: Some(1920),
                height: None,
                hdr: None,
                bitrate_kbps: None,
            }),
            ..offer("b", None, None)
        };
        assert_eq!(resolution(&width_only).as_deref(), Some("1080p"));
        assert_eq!(resolution(&offer("c", None, None)), None);
    }

    #[test]
    fn only_a_multi_version_item_gets_a_badge() {
        let single = item(vec![offer("item:movie-2", Some(720), None)]);
        assert!(version_badge(&single).is_none(), "a single version has no badge");

        let both = item(vec![
            offer("item:movie-1#mediasource_hd", Some(1080), Some(6_000)),
            offer("item:movie-1#mediasource_4k", Some(2160), Some(24_000)),
        ]);
        let badge = version_badge(&both).expect("badge");
        assert_eq!(badge.text, "2160p");
        assert_eq!(badge.tone, hes_proto::BadgeTone::Neutral);
    }
}
