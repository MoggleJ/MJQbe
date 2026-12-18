//! Backend simulé : aucune dépendance au matériel, résultats déterministes.

mod ir;
mod network;
// Sondes système et processus simulés (code de #56 et #60).
mod system;

pub use ir::{MOCK_REMOTE_ENV, MockIr, MockRemote};
pub use network::MockNetwork;
pub use system::{MockProcesses, MockSystem};
