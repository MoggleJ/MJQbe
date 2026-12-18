//! Backend Linux : vrai matériel (`/proc`, `/sys`, `ir-keytable`, processus).

mod ir;
mod network;
// Sondes système et lancement de processus (code de #56 et #60).
mod system;

pub use ir::LinuxIr;
pub use network::LinuxNetwork;
pub use system::{LinuxProcesses, LinuxSystem};
