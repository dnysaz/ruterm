# RuTerm v0.2.0 installers

Use `v0.2.0` — the first **local-only** release: no cloud sync, no Google sign-in,
just an 8-digit local PIN vault. Your SSH vault is one JSON file on your machine;
secrets stay sealed on the device.

Builds are **unsigned**. Verify checksums before running.

## Windows

- `RuTerm_0.2.0_x64-setup.exe` — NSIS installer (recommended)
- `RuTerm_0.2.0_x64_en-US.msi` — MSI installer

## Linux

```bash
sudo apt install ./RuTerm_0.2.0_amd64.deb
# or
sudo dnf install ./RuTerm-0.2.0-1.x86_64.rpm
# or
chmod +x RuTerm_0.2.0_amd64.AppImage && ./RuTerm_0.2.0_amd64.AppImage
```

## macOS

- Apple Silicon / M1–M4: `RuTerm_0.2.0_aarch64.dmg`
- Intel / x86_64: `RuTerm_0.2.0_x64.dmg`

Open the matching DMG and drag RuTerm into Applications. If Gatekeeper blocks
it, right-click → **Open** → **Open**, or after copying:

```bash
xattr -dr com.apple.quarantine /Applications/RuTerm.app
```

## Verify

```bash
cd release-assets/v0.2.0
shasum -a 256 -c SHA256SUMS.all    # macOS
sha256sum -c SHA256SUMS.all        # Linux / Git Bash
```

`SHA256SUMS.all` comes from the GitHub release asset digests and covers every
file here. `SHA256SUMS` is the original CI-generated checksum file.

---

*Nothing here changes how you use RuTerm day to day. If you notice anything
unexpected after updating, please tell us.*
