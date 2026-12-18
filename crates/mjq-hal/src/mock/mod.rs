//! Backend simulé : aucune dépendance au matériel, résultats déterministes.

mod ir;
mod network;
mod system;

pub use ir::{MOCK_REMOTE_ENV, MockIr, MockRemote};
pub use network::MockNetwork;
pub use system::MockSystem;
