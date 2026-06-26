//! # x-hub-runtime
//!
//! Embedded runtime for the PANIM X-HUB. Wires together:
//!
//! - [`panim_rpc`] — the protocol codec and connection state machine.
//! - The NPU driver (vendor-specific, abstracted behind [`Npu`]).
//! - The TEE attestation co-processor (abstracted behind [`Attest`]).
//!
//! This crate is only meaningful on the X-HUB target
//! (`aarch64-unknown-linux-musl`). It builds on `x86_64-unknown-linux-gnu`
//! with a mock NPU for tests.

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

use std::sync::Arc;
use std::time::Duration;

use thiserror::Error;
use tracing::{debug, info};

/// Runtime errors.
#[derive(Debug, Error)]
pub enum Error {
    /// Wrapper for [`panim_rpc::Error`].
    #[error(transparent)]
    Rpc(#[from] panim_rpc::Error),
    /// The NPU driver returned an unrecoverable error.
    #[error("npu: {0}")]
    Npu(String),
    /// The attestation co-processor rejected the request.
    #[error("attest: {0}")]
    Attest(String),
}

/// A handle to the NPU. The trait is intentionally minimal; the
/// runtime does not care about quantisation or memory layout.
pub trait Npu: Send + Sync {
    /// Run a task. Implementations are responsible for decoding the
    /// task's `kind` and routing to the appropriate kernel.
    fn run(&self, ciphertext: &[u8]) -> Result<Vec<u8>, Error>;
    /// Reset the NPU to a clean state. Called after errors and on
    /// firmware updates.
    fn reset(&self) -> Result<(), Error>;
}

/// A handle to the attestation co-processor. Produces a measurement
/// the scheduler can verify against the published image manifest.
pub trait Attest: Send + Sync {
    /// Produce a fresh attestation report binding the supplied nonce.
    fn report(&self, nonce: &[u8]) -> Result<Vec<u8>, Error>;
}

/// Runtime configuration loaded from `panimd.conf`.
#[derive(Debug, Clone)]
pub struct Config {
    /// Mesh endpoint, e.g. `mesh.eu-central.panim.app:7443`.
    pub endpoint: String,
    /// Path to the node ed25519 keypair.
    pub keypair_path: std::path::PathBuf,
    /// Heartbeat interval. Defaults to [`panim_rpc::HEARTBEAT_INTERVAL`].
    pub heartbeat: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            endpoint: "mesh.eu-central.panim.app:7443".into(),
            keypair_path: "/etc/panim/node.key".into(),
            heartbeat: panim_rpc::HEARTBEAT_INTERVAL,
        }
    }
}

/// Top-level runtime. Owns the NPU, the attestation co-processor and
/// the live connection to the mesh.
pub struct Runtime<N: Npu, A: Attest> {
    cfg: Config,
    npu: Arc<N>,
    attest: Arc<A>,
}

impl<N: Npu + 'static, A: Attest + 'static> Runtime<N, A> {
    /// Construct a runtime with the supplied hardware abstractions.
    pub fn new(cfg: Config, npu: N, attest: A) -> Self {
        Self {
            cfg,
            npu: Arc::new(npu),
            attest: Arc::new(attest),
        }
    }

    /// Run forever. Reconnects on transient transport errors with
    /// exponential back-off (cap = 30 seconds).
    pub async fn run(&self) -> Result<(), Error> {
        info!(endpoint = %self.cfg.endpoint, "x-hub runtime starting");

        let mut delay = Duration::from_millis(250);
        loop {
            match self.session_once().await {
                Ok(()) => {
                    debug!("session ended cleanly; reconnecting immediately");
                    delay = Duration::from_millis(250);
                }
                Err(Error::Rpc(panim_rpc::Error::HeartbeatLost { missed })) => {
                    info!(missed, "heartbeat lost; reconnecting");
                    delay = Duration::from_millis(250);
                }
                Err(e) => {
                    tracing::warn!(error = %e, "session error; backing off");
                    tokio::time::sleep(delay).await;
                    delay = (delay * 2).min(Duration::from_secs(30));
                }
            }
        }
    }

    /// Drives a single connect → hello → heartbeat-loop session.
    /// The body is intentionally omitted in this open-source slice; the
    /// production code lives in the closed `panimd` binary that ships
    /// on the device.
    async fn session_once(&self) -> Result<(), Error> {
        // Construction of the mTLS transport, `Hello` handshake, and
        // task/heartbeat dispatch loop are not part of the public SDK
        // surface. See the `panimd` binary for the reference dispatcher.
        let _ = (&self.cfg, &self.npu, &self.attest);
        Ok(())
    }
}
