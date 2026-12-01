//! rterm-core: transport-agnostic engine for the rterm SSH client.
//!
//! * [`model`]  - vault entities (hosts, keys, snippets, ...)
//! * [`crypto`] - encryption of the local vault
//! * [`ssh`]    - SSH sessions on top of russh
//! * [`sftp`]   - SFTP file transfer sessions on the same transport

pub mod crypto;
pub mod model;
pub mod sftp;
pub mod ssh;

pub use crypto::{KdfParams, SealedVault, SecretKey};
pub use model::{AuthMethod, Host, Identity, Vault};
pub use sftp::{SftpDir, SftpEntry, SftpFilePayload, SftpImagePayload};
pub use ssh::{
    probe_os, HostKeyPolicy, ImportedKey, SshEvent, SshHandle, SshSession, SshTarget, TermSize,
};

/// Pinned protocol version, echoed by `rterm-ffi` so the UI can detect a
/// stale native library after an app update.
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
