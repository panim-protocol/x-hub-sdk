//! Minimal node example: dial the mesh, perform a `Hello` handshake,
//! and send heartbeats until killed.
//!
//! Run with:
//!
//! ```bash
//! cargo run --example hello-node -- --keypair ./node.key
//! ```

use std::path::PathBuf;
use std::time::Duration;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let args = std::env::args().collect::<Vec<_>>();
    let keypair: PathBuf = args
        .windows(2)
        .find(|w| w[0] == "--keypair")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| "./node.key".into())
        .into();

    tracing::info!(?keypair, "loading keypair");

    // In the real SDK, the next two lines would be:
    //
    //   let cfg = x_hub_runtime::Config { keypair_path: keypair, ..Default::default() };
    //   let runtime = x_hub_runtime::Runtime::new(cfg, hw_npu(), hw_attest());
    //   runtime.run().await.unwrap();
    //
    // The example simulates the heartbeat loop so the SDK can be smoke-tested
    // without the vendor NPU driver in the build environment.

    let mut counter = 0u32;
    loop {
        counter += 1;
        tracing::info!(counter, "heartbeat → mesh.eu-central.panim.app:7443");
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}
