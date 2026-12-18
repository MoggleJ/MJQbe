//! Sert uniquement l'API (sans fenêtre) : `cargo run -p mjq-api --example serve`.
//! Pratique avec `npm run ui:dev` pour développer l'interface dans un navigateur.
//! Respecte `MJQ_HAL`, `MJQ_MOCK_REMOTE` et `MJQ_DATA_DIR`.

use std::sync::Arc;

use mjq_core::Core;
use mjq_hal::{Hal, HalKind};

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let kind = HalKind::from_env().unwrap_or_default();
    let core = Arc::new(Core::new(Hal::new(kind)));
    eprintln!("API sur http://{} (MJQ_HAL={kind})", mjq_api::LOCAL_ADDR);
    mjq_api::serve(core, mjq_api::LOCAL_ADDR).await
}
