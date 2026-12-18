//! Backend Linux : vrai matériel (`/proc`, `/sys`, `ir-keytable`).

mod ir;
mod network;
mod system;

pub use ir::LinuxIr;
pub use network::LinuxNetwork;
pub use system::LinuxSystem;
