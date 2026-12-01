//! Domain model for the local JSON vault.
//!
//! Everything in here is *client side* data: it is serialised to JSON. Secret
//! fields are sealed before they reach the local vault file.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

pub type Id = Uuid;

pub fn now() -> DateTime<Utc> {
    Utc::now()
}

/// How we authenticate to a host.
///
/// Secret fields are sealed client-side before they reach the vault file.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthMethod {
    Password {
        password: String,
    },
    /// Reference to an `Identity` stored in the vault.
    Key {
        identity_id: Id,
        passphrase: Option<String>,
    },
    Agent,
    /// Password based "keyboard-interactive" (2FA prompts get the password).
    KeyboardInteractive {
        password: String,
    },
}

impl Default for AuthMethod {
    fn default() -> Self {
        AuthMethod::Password {
            password: String::new(),
        }
    }
}

// F-12/R-05: credentials must never leak through a derived `Debug`.
impl std::fmt::Debug for AuthMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Password { .. } => f.write_str("Password { password: [REDACTED] }"),
            Self::Key {
                identity_id,
                passphrase,
            } => f
                .debug_struct("Key")
                .field("identity_id", identity_id)
                .field("passphrase", &passphrase.as_ref().map(|_| "[REDACTED]"))
                .finish(),
            Self::Agent => f.write_str("Agent"),
            Self::KeyboardInteractive { .. } => {
                f.write_str("KeyboardInteractive { password: [REDACTED] }")
            }
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum IdentityKind {
    Ed25519,
    Rsa,
    Ecdsa,
    Imported,
}

/// A reusable SSH key.
#[derive(Serialize, Deserialize, Clone)]
pub struct Identity {
    pub id: Id,
    pub label: String,
    /// OpenSSH / PEM / PPK private key, encrypted at rest by the vault itself.
    pub private_key: String,
    /// Passphrase of the private key (not of the vault).
    #[serde(default)]
    pub passphrase: Option<String>,
    #[serde(default)]
    pub kind: Option<IdentityKind>,
    /// `SHA256:...` of the public key, filled when the key is imported/generated.
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted: bool,
}

// F-12/R-05: private key material and its passphrase are never printed.
impl std::fmt::Debug for Identity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Identity")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("private_key", &"[REDACTED]")
            .field(
                "passphrase",
                &self.passphrase.as_ref().map(|_| "[REDACTED]"),
            )
            .field("kind", &self.kind)
            .field("fingerprint", &self.fingerprint)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .field("deleted", &self.deleted)
            .finish()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Group {
    pub id: Id,
    pub label: String,
    #[serde(default)]
    pub parent_id: Option<Id>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Snippet {
    pub id: Id,
    pub label: String,
    pub content: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted: bool,
}

/// A free-form note. The title shown in lists is derived from the first words
/// of `body`, so a note stores only its text.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Note {
    pub id: Id,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct TerminalPrefs {
    /// TERM value, e.g. `xterm-256color`.
    #[serde(default)]
    pub term: Option<String>,
    #[serde(default)]
    pub font_size: Option<u16>,
    #[serde(default)]
    pub font_family: Option<String>,
    #[serde(default)]
    pub scrollback: Option<u32>,
    #[serde(default)]
    pub cursor_blink: Option<bool>,
    #[serde(default)]
    pub theme: Option<String>,
}

/// A saved server.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Host {
    pub id: Id,
    #[serde(default)]
    pub label: String,
    pub address: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub auth: AuthMethod,

    #[serde(default)]
    pub group_id: Option<Id>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub favorite: bool,

    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub startup_snippet_id: Option<Id>,
    /// Another host used as a jump/proxy host (`ssh -J`).
    #[serde(default)]
    pub jump_host_id: Option<Id>,
    #[serde(default)]
    pub keepalive_secs: Option<u64>,
    #[serde(default)]
    pub connect_timeout_secs: Option<u64>,
    /// Extra environment variables requested on the session.
    #[serde(default)]
    pub env: Vec<(String, String)>,
    #[serde(default)]
    pub terminal: TerminalPrefs,
    #[serde(default)]
    pub agent_forwarding: bool,
    #[serde(default)]
    pub compression: bool,

    /// Detected OS family on the remote host, e.g. `ubuntu`, `macos`, `windows`.
    /// Filled by a one-shot probe after the first successful connection.
    #[serde(default)]
    pub os: Option<String>,

    /// Pinned `SHA256:...` host key (TOFU when empty).
    #[serde(default)]
    pub host_key_fingerprint: Option<String>,

    #[serde(default)]
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub last_used_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub deleted: bool,
}

fn default_port() -> u16 {
    22
}

impl Host {
    pub fn display_name(&self) -> &str {
        if self.label.is_empty() {
            &self.address
        } else {
            &self.label
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ForwardKind {
    Local,
    Remote,
    Dynamic,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PortForward {
    pub id: Id,
    pub host_id: Id,
    pub kind: ForwardKind,
    pub bind_host: String,
    pub bind_port: u16,
    pub target_host: String,
    pub target_port: u16,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VaultSettings {
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default = "default_term")]
    pub default_term: String,
    #[serde(default = "default_font_size")]
    pub font_size: u16,
    #[serde(default)]
    pub font_family: Option<String>,
    #[serde(default = "default_scrollback")]
    pub scrollback: u32,
    /// Auto lock the vault after N seconds without activity (0 = never).
    #[serde(default = "default_lock_timeout")]
    pub lock_timeout_secs: u64,
    #[serde(default)]
    pub copy_on_select: bool,
    /// OpenRouter API key for the in-app AI chat. Stored sealed by the
    /// desktop app; the renderer only ever sees `SEALED_PLACEHOLDER`.
    #[serde(default)]
    pub openrouter_api_key: String,
    /// Model id sent to OpenRouter. User-editable (BYOK).
    #[serde(default = "default_openrouter_model")]
    pub openrouter_model: String,
    /// Allow the chat to *request* credential fields. Every such read still
    /// needs an explicit per-call approval in the UI.
    #[serde(default)]
    pub chat_allow_credentials: bool,
    /// Let the in-app AI Chat drive the focused SSH tab through the embedded MCP bridge.
    /// Off by default; risky commands still need the MCP confirmation dialog.
    #[serde(default)]
    pub chat_allow_vps: bool,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

fn default_term() -> String {
    "xterm-256color".into()
}
fn default_font_size() -> u16 {
    13
}
fn default_scrollback() -> u32 {
    10_000
}
fn default_lock_timeout() -> u64 {
    300
}

fn default_openrouter_model() -> String {
    "openai/gpt-4o-mini".into()
}

impl Default for VaultSettings {
    fn default() -> Self {
        Self {
            theme: None,
            default_term: default_term(),
            font_size: default_font_size(),
            font_family: None,
            scrollback: default_scrollback(),
            lock_timeout_secs: default_lock_timeout(),
            copy_on_select: false,
            openrouter_api_key: String::new(),
            openrouter_model: default_openrouter_model(),
            chat_allow_credentials: false,
            chat_allow_vps: false,
            updated_at: None,
        }
    }
}

/// The whole user data set. Serialised and encrypted into one local blob.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Vault {
    #[serde(default = "schema_version")]
    pub schema: u32,
    #[serde(default)]
    pub hosts: Vec<Host>,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub identities: Vec<Identity>,
    #[serde(default)]
    pub snippets: Vec<Snippet>,
    #[serde(default)]
    pub notes: Vec<Note>,
    #[serde(default)]
    pub port_forwards: Vec<PortForward>,
    #[serde(default)]
    pub settings: VaultSettings,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

fn schema_version() -> u32 {
    1
}

impl Default for Vault {
    fn default() -> Self {
        Self {
            schema: 1,
            hosts: Vec::new(),
            groups: Vec::new(),
            identities: Vec::new(),
            snippets: Vec::new(),
            notes: Vec::new(),
            port_forwards: Vec::new(),
            settings: VaultSettings::default(),
            updated_at: None,
        }
    }
}

impl Vault {
    pub fn identity(&self, id: &Id) -> Option<&Identity> {
        self.identities.iter().find(|i| &i.id == id && !i.deleted)
    }

    pub fn host(&self, id: &Id) -> Option<&Host> {
        self.hosts.iter().find(|h| &h.id == id && !h.deleted)
    }

    pub fn live_hosts(&self) -> impl Iterator<Item = &Host> {
        self.hosts.iter().filter(|h| !h.deleted)
    }

    /// Marks the vault as modified now.
    pub fn touch(&mut self) {
        self.updated_at = Some(now());
    }

    /// All tags in use, sorted and de-duplicated.
    pub fn tags(&self) -> Vec<String> {
        let mut set: HashSet<String> = HashSet::new();
        for h in self.live_hosts() {
            for t in &h.tags {
                set.insert(t.clone());
            }
        }
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        v
    }
}

/// Public-facing, non-secret view of a saved host (used by list UIs).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HostSummary {
    pub id: Id,
    pub label: String,
    pub address: String,
    pub port: u16,
    pub username: String,
    pub tags: Vec<String>,
    pub group_id: Option<Id>,
    pub color: Option<String>,
    pub favorite: bool,
    pub last_used_at: Option<DateTime<Utc>>,
}

impl From<&Host> for HostSummary {
    fn from(h: &Host) -> Self {
        Self {
            id: h.id,
            label: h.display_name().to_string(),
            address: h.address.clone(),
            port: h.port,
            username: h.username.clone(),
            tags: h.tags.clone(),
            group_id: h.group_id,
            color: h.color.clone(),
            favorite: h.favorite,
            last_used_at: h.last_used_at,
        }
    }
}
