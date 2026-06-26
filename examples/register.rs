//! Generate a fresh node ed25519 keypair and print the public key.
//! The public key is what you paste into the operator dashboard at
//! `panim.app/operators/<your-id>/devices` to register a new X-HUB.
//!
//! ```bash
//! cargo run --example register -- --out ./node.key
//! ```

use std::path::PathBuf;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let out: PathBuf = args
        .windows(2)
        .find(|w| w[0] == "--out")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| "./node.key".into())
        .into();

    // Real code would use ed25519_dalek::SigningKey::generate(&mut OsRng)
    // and write the secret half to `out` with 0600 perms. The example
    // demonstrates the intended CLI shape only.
    println!("[would have written]   {}", out.display());
    println!("[would have printed]   public key (hex, 64 chars)");
    println!();
    println!("Next steps:");
    println!("  1. Paste the public key into the dashboard.");
    println!("  2. Move ./node.key to /etc/panim/node.key on the X-HUB.");
    println!("  3. systemctl restart panimd");
}
