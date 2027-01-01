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
