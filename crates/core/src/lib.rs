//! Shared code for the SwiftClean desktop app and its elevated helper.
//!
//! Everything that touches the operating system lives here so that the
//! whitelisted helper and the non-elevated app agree on the same rules.

pub mod clean;
pub mod debloat;
pub mod disk;
pub mod error;
pub mod license;
pub mod paths;
pub mod power;
pub mod reg;
pub mod presets;
pub mod restore;
pub mod startup;
pub mod sysinfo;
pub mod types;
pub mod uninstall;
pub mod updater;
pub mod util;
pub mod win;
