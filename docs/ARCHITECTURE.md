# Architecture

RuTerm is local-only: one encrypted JSON vault on the device, no account, no
cloud, no sync server. The only network listeners are outbound SSH/SFTP
connections you start and an optional loopback MCP bridge for local AI agents.

## Layers

```
┌──────────────────────────────────────────────────────────┐
│ Svelte 5 UI (desktop/src)                                │
│  Setup/Unlock (PIN) → VaultShell → Terminal/Settings     │
└───────────────▲──────────────────────────────────────────┘
                │ invoke(command)        event: ssh://<id>
┌───────────────┴──────────────────────────────────────────┐
│ Tauri command layer (desktop/src-tauri)                  │
│  vault · ssh · SFTP · chat · keychain · atomic JSON      │
└───────────────▲──────────────────────────────────────────┘
                │ crate path dependency
┌───────────────┴──────────────────────────────────────────┐
│ rterm-core (Rust)                                        │
│  model · crypto · ssh (russh)                            │
└──────────────────────────────────────────────────────────┘
```

The frontend calls Rust directly through Tauri. There is no native FFI/JNI/ObjC
layer. The local MCP bridge (`crate::mcp::Bridge` in `desktop/src-tauri/src/mcp.rs`)
is a separate loopback HTTP endpoint for installed agents; it is not a cloud
bridge and does not leave the machine.

## State in the Rust process

`desktop/src-tauri/src/state.rs`

| Field | Contents |
| --- | --- |
| `paths` | `vault.json` + `settings.json` under `app_data_dir` (`~/Library/Application Support/app.rterm` on macOS) |
| `vault` | `Vault` **plaintext** while open (secrets already decrypted) |
| `key` | Vault `SecretKey` (32 bytes) derived with Argon2id |
| `kdf` | `KdfParams` from the file, used when rewriting |
| `ssh` | `HashMap<session_id, SshHandle>` for input/resize/close |

The file never stores plaintext secrets; `vault.json` always contains the
output of `secrets::seal_vault()`.

## Vault schema

The source of truth lives in `rust/crates/rterm-core/src/model.rs` (serde).
Summary:

- `Vault { schema, hosts, groups, identities, snippets, port_forwards, settings, updated_at }`
- `Host { id, label, address, port, username, auth, group_id, tags, color, icon,
  favorite, notes, startup_snippet_id, jump_host_id, keepalive_secs,
  connect_timeout_secs, env, terminal, agent_forwarding, compression,
  host_key_fingerprint, created_at, updated_at, last_used_at, deleted }`
- `AuthMethod`: `Password`, `Key { identity_id, passphrase }`, `Agent`,
  `KeyboardInteractive`
- `Identity { id, label, private_key, passphrase, kind, fingerprint, … }`
- All entities carry `updated_at` + `deleted` so local history stays ordered.

## Field-level encryption

`desktop/src-tauri/src/secrets.rs`

```
enc:v1:<nonce_b64>:<ciphertext_b64>
```

- XChaCha20-Poly1305, 24-byte random nonce per value.
- Key = the vault `SecretKey`; associated data = key epoch || entity id || field name.
- Sealed: host passwords, keyboard-interactive passwords, `private_key`,
  `passphrase`. Everything else stays readable so the file can be `jq`-ed,
  diffed and reviewed.
- The `rterm-canary-v1` canary is sealed in the local file to detect a wrong PIN
  without decrypting the whole vault.

### PIN, key derivation and keychain

```
8-digit PIN ──Argon2id(salt, m=19MiB, t=2, p=1)──► SecretKey(32B)
                                                   │
                     ┌─────────────────────────────┴──────────────┐
                     ▼                                            ▼
         OS keychain: service "app.rterm",            seal each field
         account "vault-key"                          (enc:v1:…)
```

- First run asks for `Create PIN` and `Verify PIN`; later launches ask for one
  `PIN`. The PIN must be exactly 8 digits.
- The keychain entry is opt-in (`Remember key`). Clearing it never deletes the
  vault; it only removes the convenience of unlocking without typing the PIN.
- Reset is destructive and requires the literal text `RESET`. It replaces the
  local vault and removes local backups. There is no recovery shortcut and no
  default PIN.

## Local storage

`desktop/src-tauri/src/store.rs`

1. `vault.json.bak` ← copy of the old file
2. write `vault.json.tmp` + `sync_all()`
3. `rename(tmp → vault.json)`

`settings.json` stores `device_id` (a per-install UUID), `key_saved`, and UI
preferences. Nothing in it authenticates to a remote service.

## SSH sessions

`rterm-core::ssh`

- `open_shell(target, size)` performs TCP + handshake + auth, opens a PTY
  channel, then returns an `SshSession`.
- `SshSession` owns the event receiver; the UI cannot hold it directly, so
  `session.handle()` yields an `SshHandle` (a cloneable `mpsc::Sender`) for
  `write` / `resize` / `close`.
- The `ssh_open` command stores the handle in state, then `spawn`s a task that
  reads `next_event()` and emits `SshEvent` on the `ssh://<session_id>` channel.
- The frontend creates the `session_id` (UUID) **before** calling `ssh_open`
  so `listen()` is registered before the first banner arrives — this avoids
  losing output on fast connections.
- Events: `connected {fingerprint}`, `banner`, `data`, `stderr`, `error`,
  `exit_status`, `closed`. Terminal payloads are base64 so partial UTF-8 is safe.
- TOFU: `connected.fingerprint` is stored into `host.host_key_fingerprint` by
  the UI; subsequent connections use `HostKeyPolicy::Pinned`.

## Local MCP bridge and AI chat

- `mcp::Bridge::start` binds `127.0.0.1` with a random per-launch token and
  validates `Host`/`Origin` before serving local agents. The token is written
  to a Rust-owned 0600 config file under `~/.ruterm/agents/<id>/`, never exposed
  as webview state.
- BYOK OpenRouter keys are sealed in the vault. Rust returns the placeholder
  `__RTERM_SEALED__` to the renderer; the raw key never crosses IPC.
- `Test connection` performs a real completion and reports
  `Connected — AI replied: Hello World!`.
- Chat history is kept in `localStorage` on this device and cleared on lock or
  vault reset.

## Tauri commands

| Command | Purpose |
| --- | --- |
| `app_status` | summary: vault present/open, key saved, device id |
| `app_version` | crate version |
| `vault_create` | new KDF, canary, writes an empty vault from an 8-digit PIN |
| `vault_unlock` | derive key from PIN + verify the canary |
| `vault_reset` | erase the local vault and create a new one after typed `RESET` |
| `vault_try_auto_unlock` | open with the optional keychain key |
| `vault_lock` | forget the in-memory key + vault |
| `vault_get` | fetch the plaintext vault |
| `vault_save` | seal + atomic write + bump the revision |
| `ssh_open` / `ssh_write` / `ssh_resize` / `ssh_close` | session lifecycle |
| `ssh_keygen` | generate Ed25519/ECDSA keys into the vault |
| `chat_*` / `mcp_*` | local BYOK chat and loopback agent bridge |

## Design decisions

- **One JSON document** = one local unit of backup. No per-host files, no
  database, no remote replica. Easy to back up, easy to inspect.
- **Field-level**, not whole-file encryption: the host structure stays readable
  (auditing, `jq`) while credentials remain ciphertext.
- **PIN-only**, exactly 8 digits, derived locally with Argon2id. No OAuth, no
  account identity, no default/legacy PIN.
- **Strict CSP**: production and dev use `script-src 'self'`; the bootstrap is
  an external `desktop/static/bootstrap.js` file, not inline script.
- **Desktop first**: Tauri on macOS needs only Command Line Tools; Windows and
  Linux bundles come from CI.
