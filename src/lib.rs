//! Versioned JSON event envelopes with native Laravel dispatch.

use std::num::NonZeroU16;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

/// The wire identity of a typed event payload.
pub trait EventSchema {
    /// A stable event name made of lowercase alphanumeric segments.
    ///
    /// Separate segments with dots. Hyphens and underscores are allowed
    /// inside a segment that starts with an ASCII lowercase letter.
    const NAME: &'static str;

    /// Increment this when making a breaking wire change.
    const VERSION: NonZeroU16;
}

/// An event bound to the schema of its typed payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Envelope<T> {
    #[serde(rename = "type")]
    name: &'static str,
    version: NonZeroU16,
    payload: T,
}

/// The reason an event failed schema validation.
#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    /// The declared event name does not meet the name rules.
    #[error("invalid declared event name {0:?}")]
    InvalidName(&'static str),
    /// JSON does not contain the expected envelope fields or field types.
    #[error("invalid event envelope")]
    Envelope(#[source] serde_json::Error),
    /// The wire event type does not match the requested payload type.
    #[error("expected event {expected:?}, got {actual:?}")]
    UnexpectedName {
        expected: &'static str,
        actual: String,
    },
    /// The event version is unsupported by the requested payload type.
    #[error("expected event version {expected}, got {actual}")]
    UnsupportedVersion { expected: NonZeroU16, actual: u16 },
    /// The event payload could not be decoded as the requested type.
    #[error("invalid event payload")]
    Payload(#[source] serde_json::Error),
}

impl<T: EventSchema> Envelope<T> {
    /// Wraps a payload using its declared event name and version.
    pub fn new(payload: T) -> Result<Self, SchemaError> {
        if !T::NAME.split('.').all(valid_segment) {
            return Err(SchemaError::InvalidName(T::NAME));
        }

        Ok(Self {
            name: T::NAME,
            version: T::VERSION,
            payload,
        })
    }

    /// Returns the payload without the wire metadata.
    pub fn into_payload(self) -> T {
        self.payload
    }

    /// Borrows the typed payload.
    pub fn payload(&self) -> &T {
        &self.payload
    }

    /// Decodes a JSON event after checking its name and version.
    pub fn from_json(bytes: &[u8]) -> Result<Self, SchemaError>
    where
        T: DeserializeOwned,
    {
        #[derive(Deserialize)]
        struct Wire {
            #[serde(rename = "type")]
            name: String,
            version: u16,
            payload: Value,
        }

        let wire: Wire = serde_json::from_slice(bytes).map_err(SchemaError::Envelope)?;
        if wire.name != T::NAME {
            return Err(SchemaError::UnexpectedName {
                expected: T::NAME,
                actual: wire.name,
            });
        }
        if wire.version != T::VERSION.get() {
            return Err(SchemaError::UnsupportedVersion {
                expected: T::VERSION,
                actual: wire.version,
            });
        }

        let payload = serde_json::from_value(wire.payload).map_err(SchemaError::Payload)?;
        Self::new(payload)
    }

    /// Dispatches this validated envelope inside a Laravel application context.
    pub async fn dispatch(self) -> laravel::Result<()>
    where
        T: Send + Sync + 'static,
    {
        laravel::event::dispatch(self).await
    }
}

fn valid_segment(segment: &str) -> bool {
    let mut bytes = segment.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}
