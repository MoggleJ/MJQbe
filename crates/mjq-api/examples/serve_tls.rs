//! Sert l'API en HTTPS avec TLS mutuel, comme le hub :
//! `MJQ_DATA_DIR=/tmp/mjq MJQ_LAN_ADDR=127.0.0.1:8443 cargo run -p mjq-api --example serve_tls`.
//! Au premier démarrage, `premier-demarrage/` contient `admin.p12` et son mot
//! de passe. Sert aux essais de navigateurs (`scripts/test-navigateurs.mjs`).

use std::sync::Arc;

use mjq_core::Core;
use mjq_hal::{Hal, HalKind};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let kind = HalKind::from_env().unwrap_or_default();
    let core = Arc::new(Core::new(Hal::new(kind)));
    let lan = mjq_api::lan::start(core, mjq_api::lan::LanConfig::from_env()).await?;
    eprintln!("HTTPS (TLS mutuel) sur https://{}", lan.local_addr);
    if let Some(first) = lan.first_start {
        eprintln!("premier démarrage : {}", first.dir.display());
    }
    std::future::pending::<()>().await;
    Ok(())
}
