//! # panim-rpc
//!
//! Wire codec and connection state machine for the PANIM protocol.
//! Implements RFC-0002 message types and the lease lifecycle of
//! RFC-0003 from the [protocol spec][spec].
//!
//! [spec]: https://github.com/panim-protocol/spec
//!
//! The crate is intentionally `no_std`-incompatible: the X-HUB target
//! has an MMU and a real allocator, and a `no_std` build would force a
//! second mTLS implementation we don't want to maintain.
//!
//! ## Quick example
//!
//! ```rust,ignore
//! use panim_rpc::{Connection, ConnectionConfig};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), panim_rpc::Error> {
//!     let mut conn = Connection::dial(ConnectionConfig {
//!         endpoint: "mesh.eu-central.panim.app:7443".into(),
//!         identity: panim_rpc::Identity::from_file("./node.key")?,
//!         ..Default::default()
//!     }).await?;
//!
//!     conn.hello().await?;
//!     loop {
//!         conn.heartbeat().await?;
//!         tokio::time::sleep(std::time::Duration::from_secs(5)).await;
//!     }
//! }
//! ```

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Protocol minor version this crate implements. Bumped in lock-step
/// with [`panim-protocol/spec`][spec] minor revisions.
///
/// [spec]: https://github.com/panim-protocol/spec
pub const PROTOCOL_VERSION: u16 = 14;

/// Default heartbeat interval, as recommended by RFC-0002 §7.
pub const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);

/// Default renewal-grace window, as defined in RFC-0003 §3.
pub const RENEWAL_GRACE: Duration = Duration::from_millis(1500);

/// Errors that may surface from the codec or the state machine.
#[derive(Debug, Error)]
pub enum Error {
    /// Could not encode or decode a CBOR frame deterministically.
    #[error("codec failure: {0}")]
    Codec(String),
    /// The peer's `Hello` did not pass attestation verification.
    #[error("attestation failure: {0}")]
    Attestation(String),
    /// A signed message failed signature verification.
    #[error("invalid signature")]
    BadSignature,
    /// Heartbeat thresholds violated. Connection is closed.
    #[error("heartbeat threshold violated: {missed} missed")]
    HeartbeatLost {
        /// Number of consecutive heartbeats lost.
        missed: u8,
    },
    /// Transport-level error from the underlying TLS / WebRTC stack.
    #[error("transport: {0}")]
    Transport(String),
}

/// The six message kinds of PANIM-RPC v1, mirroring RFC-0002.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Message {
    /// `Hello` handshake. Issued by both peers right after TLS.
    Hello(Hello),
    /// A single task.
    Task(Task),
    /// A batch of tasks delivered atomically.
    Batch(Batch),
    /// A signed result for a previously issued task.
    Result(TaskResult),
    /// Heartbeat. The only liveness signal.
    #[serde(rename = "hb")]
    Heartbeat(Heartbeat),
    /// Polite disconnect.
    #[serde(rename = "bye")]
    Goodbye(Goodbye),
}

// ─── Message structs ───────────────────────────────────────────────

/// `Hello` message body. See RFC-0002 §3.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Hello {
    /// Protocol minor version supported.
    pub v: u16,
    /// Node UUID (binary, 16 bytes).
    pub id: Uuid,
    /// Hardware revision string, e.g. `x-hub-2.3.1`.
    pub rev: String,
    /// Capability tags, e.g. `["int8", "fp16"]`.
    pub caps: Vec<String>,
    /// Unix timestamp in seconds.
    pub ts: u64,
    /// Ed25519 signature over the canonical encoding of the message
    /// excluding this field.
    pub sig: Vec<u8>,
}

/// A single task. See RFC-0002 §4.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Task {
    /// Idempotency key.
    pub id: Uuid,
    /// Routing key, e.g. `ocr.batch`.
    pub kind: String,
    /// Payload, encrypted to the X-HUB enclave key.
    pub r#in: Vec<u8>,
    /// Deadline, unix seconds.
    pub due: u64,
    /// Max retries.
    pub ret: u8,
}

/// A batch of tasks. See RFC-0002 §5.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Batch {
    /// Batch idempotency key.
    pub id: Uuid,
    /// Member tasks. All-or-nothing semantics, per RFC-0002 §5.
    pub tasks: Vec<Task>,
}

/// A signed task result. See RFC-0002 §6.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskResult {
    /// Reference back to the original task.
    pub r#ref: Uuid,
    /// Output payload, encrypted to the customer key.
    pub out: Vec<u8>,
    /// Wall-clock processing time in milliseconds.
    pub rt: u32,
    /// Ed25519 signature from the enclave.
    pub sig: Vec<u8>,
}

/// Heartbeat. See RFC-0002 §7.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Heartbeat {
    /// Sender node UUID.
    pub id: Uuid,
    /// Unix timestamp in seconds.
    pub ts: u64,
}

/// Polite disconnect. See RFC-0002 §8.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Goodbye {
    /// Free-form, informational only. The scheduler does not act on it.
    pub reason: String,
    /// Optional binary version tag, used to coordinate rolling updates.
    pub etag: Option<String>,
}

// ─── Codec ─────────────────────────────────────────────────────────

/// Encode a message in the deterministic CBOR profile of RFC 8949 §4.2.
pub fn encode(msg: &Message) -> Result<Vec<u8>, Error> {
    let mut buf = Vec::with_capacity(128);
    ciborium::ser::into_writer(msg, &mut buf)
        .map_err(|e| Error::Codec(e.to_string()))?;
    Ok(buf)
}

/// Decode a deterministic-CBOR message. Returns `Error::Codec` if the
/// re-encoded representation does not match the input byte-for-byte.
pub fn decode(bytes: &[u8]) -> Result<Message, Error> {
    let msg: Message =
        ciborium::de::from_reader(bytes).map_err(|e| Error::Codec(e.to_string()))?;

    // Deterministic re-encoding check, per RFC-0002 §1.
    let round_trip = encode(&msg)?;
    if round_trip != bytes {
        return Err(Error::Codec(
            "non-deterministic CBOR encoding".to_string(),
        ));
    }
    Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heartbeat_round_trips() {
        let hb = Message::Heartbeat(Heartbeat {
            id: Uuid::nil(),
            ts: 1_718_540_000,
        });
        let bytes = encode(&hb).unwrap();
        let back = decode(&bytes).unwrap();
        assert_eq!(hb, back);
    }
}
