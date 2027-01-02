//! Identifier newtypes. Each one is a `String` in JSON.

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

macro_rules! string_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_owned())
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

string_id!(
    /// Stable identity of an item, assigned by the hub the first time it is seen (D1).
    ///
    /// Never derived from a path: paths live on offers only.
    ItemId
);
string_id!(
    /// Connector that declared an item or can execute an offer. Never changes once published.
    ConnectorId
);
string_id!(
    /// A configured instance of a connector (one movie directory, one Steam library folder).
    SourceId
);
string_id!(
    /// Family member. v0.1 only ever has the default profile (D12).
    ProfileId
);
string_id!(
    /// Device that can execute a step of an `ActionPlan` (an Android TV box, this shell, a PC).
    DeviceId
);
string_id!(
    /// Merge identity computed by the hub, never by a connector (see `identity::canonical_id`).
    CanonicalId
);
string_id!(
    /// Step inside an `ActionPlan`.
    StepId
);
string_id!(PlanId);
string_id!(SessionId);
string_id!(RowId);

impl ItemId {
    /// A fresh hub-assigned item identity (D1).
    pub fn new_uuid() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// True when the value looks like a UUID, the only shape the hub hands out.
    pub fn is_uuid(&self) -> bool {
        Uuid::parse_str(&self.0).is_ok()
    }
}

impl ProfileId {
    /// The single profile v0.1 ships with (D12).
    pub fn default_profile() -> Self {
        Self("default".to_owned())
    }
}

impl ConnectorId {
    /// A per-device connector instance: `<connector>:<deviceId>` (domain 09 §2.1 - one TV is one
    /// connector instance, `android-tv:tv-living-7f3a`).
    ///
    /// This is what a device source and its items carry, so `ItemRef.sourceId` names the device
    /// (V0.2-WIRE §5.1) and a step can tell which device to send it to.
    pub fn scoped(connector: &str, device_id: &str) -> Self {
        Self(format!("{connector}{SCOPE}{device_id}"))
    }

    /// The connector that serves this id: the whole id, or the part before the device scope.
    pub fn connector(&self) -> &str {
        self.0.split_once(SCOPE).map(|(base, _)| base).unwrap_or(&self.0)
    }

    /// The device id when this id is device-scoped.
    pub fn device(&self) -> Option<&str> {
        self.0
            .split_once(SCOPE)
            .map(|(_, device)| device)
            .filter(|device| !device.is_empty())
    }
}

/// Separates a connector id from the device it is scoped to (`android-tv:tv-living-7f3a`).
const SCOPE: char = ':';
