//! Shared application state: unlocked vault and live SSH/SFTP handles.

use rterm_core::crypto::{KdfParams, SecretKey};
use rterm_core::model::{Identity, Vault};
use rterm_core::sftp::SftpConnection;
use rterm_core::ssh::{SshHandle, SshTarget};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::store::AppSettings;

const KEYRING_SERVICE: &str = "app.rterm";

pub struct Paths {
    pub vault: PathBuf,
    pub settings: PathBuf,
    /// Persisted trust-on-first-use host-key pins (`user@host:port` → SHA256).
    pub tofu: PathBuf,
}

/// A native-dialog path held for one IPC call. Upload handles are additionally
/// bound to the requesting SFTP tab and its capability token, so a token from
/// another tab can never be spent to upload a victim's local file (L7).
pub struct LocalFileHandle {
    pub path: PathBuf,
    pub sftp_id: Option<String>,
    pub capability: Option<String>,
}

impl LocalFileHandle {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            sftp_id: None,
            capability: None,
        }
    }

    pub fn for_upload(path: PathBuf, sftp_id: &str, capability: &str) -> Self {
        Self {
            path,
            sftp_id: Some(sftp_id.to_string()),
            capability: Some(capability.to_string()),
        }
    }
}

/// One entry per live or recently finished session: a small rolling buffer of
/// raw terminal output so a webview reload can replay what xterm missed.
pub struct StreamEntry {
    pub buf: Vec<u8>,
    /// Absolute bytes appended over the session's lifetime.
    pub total: u64,
    pub closed: bool,
}

const OUTPUT_CAP: usize = 512 * 1024;

impl StreamEntry {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            total: 0,
            closed: false,
        }
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
        self.total = self.total.saturating_add(bytes.len() as u64);
        if self.buf.len() > OUTPUT_CAP {
            let drop = self.buf.len() - OUTPUT_CAP;
            self.buf.drain(..drop);
        }
    }
}

/// A live SSH tab's recipe for reconnecting after an unexpected drop (e.g. a
/// VPS reboot). Kept in memory only; the vault stays the source of truth for
/// saved hosts, while quick-connect tabs reuse the cached one-shot target.
pub struct ReconnectEntry {
    pub target: SshTarget,
    /// `Some` for saved hosts so credentials can be refreshed from the vault.
    pub host_id: Option<String>,
    pub cols: u32,
    pub rows: u32,
    pub display_name: String,
    /// False once the user closes the tab; the supervisor checks this before
    /// every retry so a close always wins over an in-flight reconnect.
    pub enabled: bool,
    /// True while a reconnect attempt is in progress (drives the UI overlay).
    pub in_progress: bool,
}

pub struct AppState {
    pub paths: Paths,
    pub settings: AppSettings,
    pub settings_rw: RwLock<AppSettings>,
    pub key: RwLock<Option<SecretKey>>,
    pub kdf: RwLock<Option<KdfParams>>,
    /// Plaintext vault in memory (secrets decrypted).
    pub vault: RwLock<Option<Vault>>,
    pub revision: RwLock<i64>,
    pub ssh: Mutex<HashMap<String, SshHandle>>,
    pub local: crate::local::LocalSessions,
    /// Live SFTP sessions, keyed by SFTP tab id. Tokio mutex: every SFTP
    /// command awaits the session, so the guard is held across await points.
    pub sftp: tokio::sync::Mutex<HashMap<String, SftpConnection>>,
    /// Output buffers for every session, keyed by session id (tab id).
    pub output: Mutex<HashMap<String, StreamEntry>>,
    /// Everything needed to reopen an SSH tab after the connection drops.
    /// Removed on a deliberate tab close so closing never reconnects.
    pub reconnect: Mutex<HashMap<String, ReconnectEntry>>,
    /// Opaque, Rust-issued capability per terminal session. Every write,
    /// resize, close and replay must present the token returned by `*_open`.
    pub session_tokens: Mutex<HashMap<String, String>>,
    /// Same capability model for SFTP sessions: every list/read/write/close
    /// must present the token returned by `sftp_open_*` (R-01).
    pub sftp_tokens: Mutex<HashMap<String, String>>,
    /// One-shot handles for local paths chosen in a native dialog. Renderer
    /// never supplies a raw local path to an SFTP command.
    pub local_file_tokens: Mutex<HashMap<String, LocalFileHandle>>,
    /// One-shot handles for SSH private keys chosen in a native dialog. The
    /// renderer sends only the token and passphrase; Rust reads the file (M12).
    pub ssh_key_tokens: Mutex<HashMap<String, PathBuf>>,
    /// Newly generated/imported private keys awaiting the renderer's next
    /// `vault_save`. Kept in Rust so the plaintext key never crosses IPC.
    pub pending_identities: Mutex<HashMap<Uuid, Identity>>,
    /// Conversations for the in-app BYOK chat, keyed by a renderer-chosen id.
    /// Never persisted: locking the vault drops them.
    pub chat_sessions: Mutex<HashMap<String, Vec<crate::chat::ChatMessage>>>,
    /// Approval requests waiting on the UI. Dropping the sender denies it.
    pub chat_pending: Mutex<HashMap<String, crate::chat::PendingApproval>>,
    /// Exact operations the user chose "Always allow" for, current process only.
    pub chat_always: Mutex<HashSet<String>>,
    /// Sessions whose next loop iteration should stop.
    pub chat_cancel: Mutex<HashSet<String>>,
}

impl AppState {
    pub fn new(paths: Paths, settings: AppSettings) -> Self {
        Self {
            paths,
            settings_rw: RwLock::new(settings.clone()),
            settings,
            key: RwLock::new(None),
            kdf: RwLock::new(None),
            vault: RwLock::new(None),
            revision: RwLock::new(0),
            ssh: Mutex::new(HashMap::new()),
            local: Mutex::new(HashMap::new()),
            sftp: tokio::sync::Mutex::new(HashMap::new()),
            output: Mutex::new(HashMap::new()),
            reconnect: Mutex::new(HashMap::new()),
            session_tokens: Mutex::new(HashMap::new()),
            sftp_tokens: Mutex::new(HashMap::new()),
            local_file_tokens: Mutex::new(HashMap::new()),
            ssh_key_tokens: Mutex::new(HashMap::new()),
            pending_identities: Mutex::new(HashMap::new()),
            chat_sessions: Mutex::new(HashMap::new()),
            chat_pending: Mutex::new(HashMap::new()),
            chat_always: Mutex::new(HashSet::new()),
            chat_cancel: Mutex::new(HashSet::new()),
        }
    }

    pub async fn unlocked_key(&self) -> Result<SecretKey, String> {
        self.key
            .read()
            .await
            .clone()
            .ok_or_else(|| "Vault is locked".to_string())
    }

    pub async fn unlocked_vault(&self) -> Result<Vault, String> {
        self.vault
            .read()
            .await
            .clone()
            .ok_or_else(|| "Vault is locked".to_string())
    }
}

// --------------------------------------------------------------- keychain

pub fn keyring_set(account: &str, value: &str) -> bool {
    keyring::Entry::new(KEYRING_SERVICE, account)
        .and_then(|entry| entry.set_password(value))
        .is_ok()
}

pub fn keyring_get(account: &str) -> Option<String> {
    keyring::Entry::new(KEYRING_SERVICE, account)
        .ok()
        .and_then(|entry| entry.get_password().ok())
}

pub fn keyring_delete(account: &str) {
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, account) {
        let _ = entry.delete_credential();
    }
}

pub const KEY_VAULT: &str = "vault-key";
