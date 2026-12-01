# Testing

## 1. Automated tests (Rust)

```bash
cd ~/Desktop/rterm/rust
cargo test --workspace
```

What `rterm-core` covers:

- `crypto` — key derivation, seal/open round-trip, distinct ciphertext every
  time (random nonce), wrong key fails.
- `model` — schema defaults, per-entity timestamps/tombstones, vault helpers.
- `ssh` — connect/auth/pinning paths exercised through the CLI harness.

Frontend:

```bash
cd ~/Desktop/rterm/desktop
npm run check          # svelte-check + TypeScript
npm run build          # production build (adapter-static)
```

## 2. Engine testing without the UI (CLI)

Set up a throwaway local sshd (macOS ships `/usr/sbin/sshd`):

```bash
mkdir -p /tmp/rterm-sshd && cd /tmp/rterm-sshd
ssh-keygen -q -t ed25519 -N '' -f host_ed25519
cp ~/.ssh/id_ed25519.pub authorized_keys 2>/dev/null || \
  ssh-keygen -q -t ed25519 -N '' -f id_ed25519 && cp id_ed25519.pub authorized_keys

cat > sshd_config <<'EOF'
Port 2222
ListenAddress 127.0.0.1
HostKey /tmp/rterm-sshd/host_ed25519
PidFile /tmp/rterm-sshd/sshd.pid
AuthorizedKeysFile /tmp/rterm-sshd/authorized_keys
PasswordAuthentication yes
UsePAM no
StrictModes no
EOF

sudo /usr/sbin/sshd -f /tmp/rterm-sshd/sshd_config -E /tmp/rterm-sshd/sshd.log
```

Then:

```bash
cd ~/Desktop/rterm/rust

# PTY shell
cargo run -p rterm-cli -- shell --host 127.0.0.1 --port 2222 \
  --user "$USER" --identity /tmp/rterm-sshd/id_ed25519

# one-shot command
cargo run -p rterm-cli -- exec --host 127.0.0.1 --port 2222 \
  --user "$USER" --identity /tmp/rterm-sshd/id_ed25519 -- uname -a

# host key pinning
cargo run -p rterm-cli -- exec --host 127.0.0.1 --port 2222 --user "$USER" \
  --identity /tmp/rterm-sshd/id_ed25519 --pin SHA256:wrong -- true   # must be rejected

# generate a key
cargo run -p rterm-cli -- keygen --out /tmp/rterm-sshd/generated
```

Tear down afterwards: `sudo kill $(cat /tmp/rterm-sshd/sshd.pid)`.

## 3. Manual app checklist

Run `cd desktop && npm run tauri dev`.

### Onboarding

- [ ] First run shows **Create PIN** and **Verify PIN** — no account or browser step.
- [ ] A PIN shorter or longer than 8 digits is rejected.
- [ ] A mismatched verify PIN is rejected.
- [ ] After creation the vault screen opens; `vault.json` appears in
  `~/Library/Application Support/app.rterm/`.
- [ ] A fresh install with no `vault.json` returns to the two-field setup.
- [ ] An existing vault shows a single **PIN** field (no verify field).

### Vault & hosts

- [ ] Add a host with a password; it is saved and shows in the sidebar.
- [ ] Opt in to **Remember key**, close and reopen the app: it auto-unlocks
      without asking for the PIN.
- [ ] Turn **Remember key** off: the next launch asks for the PIN again.
- [ ] **Lock vault** → the unlock screen appears; a wrong PIN shows a clear error.
- [ ] Edit a host (⋯ button or double-click) → changes persist.
- [ ] Delete a host → it disappears from the list (the tombstone stays in the JSON).
- [ ] Generate an Ed25519 key from the host form → a new identity appears in the picker.

### Terminal

- [ ] Click a host → a tab opens, status `connecting` → `connected`.
- [ ] `motd`/prompt output shows, input echo is correct.
- [ ] The `[host key SHA256:…]` line appears on first connect, and
  `host_key_fingerprint` is saved into the vault.
- [ ] The second connection no longer prints the host key (already pinned).
- [ ] Resizing the window → `ssh_resize` recomputes (programs like `vim`
  adapt).
- [ ] `top`, `vim`, 256/truecolor colours render correctly.
- [ ] Closing a tab terminates the session (check `ps` on the server).

### AI chat & local agents

- [ ] The gear button opens Settings directly to the AI section.
- [ ] The OpenRouter keys link opens `https://openrouter.ai/keys` in one click.
- [ ] After saving a key, IPC responses expose only `__RTERM_SEALED__`.
- [ ] **Test connection** reports `Connected — AI replied: Hello World!`.
- [ ] The `< >` button opens the chat drawer; chat works after a soft reload.
- [ ] Launching an installed agent writes a 0600 config under
  `~/.ruterm/agents/<id>/` and the loopback MCP bridge answers.

### File security

```bash
cd ~/Library/Application\ Support/app.rterm
jq '.vault.hosts[0] | {label, address, username, auth}' vault.json
```

- [ ] `label`, `address`, `username`, `tags` are readable in plaintext.
- [ ] `auth.Password.password` is shaped `enc:v1:<nonce>:<ciphertext>`.
- [ ] `kdf.alg` = `argon2id`; `canary` is also `enc:v1:…`.
- [ ] `jq '.vault.hosts[0].auth' vault.json` does not leak the password.
- [ ] Wrong PIN → clear error; the file is unchanged.
- [ ] `vault.json.bak` exists after the second save.
- [ ] `security find-generic-password -s app.rterm -a vault-key` shows the
      keychain item only when **Remember key** is enabled.

### After unlock

- [ ] Restart with **Remember key** on → the vault opens without the PIN.
- [ ] **Lock vault** clears the in-memory key and closes live SSH tabs.
- [ ] Settings shows the vault location, device ID, and version.

## 4. Reset

```bash
# local (vault + settings)
rm -rf ~/Library/Application\ Support/app.rterm

# keychain (only if Remember key was enabled)
security delete-generic-password -s app.rterm -a vault-key 2>/dev/null
```

## 5. Regressions to watch

- Never store a plaintext password/private key in `vault.json`.
- `seal_str` must be idempotent: values already marked `enc:v1:` are not sealed
  twice.
- `ssh_open` must accept the `session_id` from the UI; do not go back to the
  "Rust picks the id" pattern — the frontend listener would register too late.
- File writes must remain atomic (tmp + fsync + rename) and keep the `.bak`.
- The raw OpenRouter key must never cross IPC; only `__RTERM_SEALED__` is safe.
- `mcp::Bridge` must stay bound to loopback with a per-launch token; do not
  confuse it with the removed cloud bridge.
