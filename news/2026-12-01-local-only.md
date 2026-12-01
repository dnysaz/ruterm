# RuTerm is now fully local

No cloud, no account, no sync server — just your SSH vault, your 8-digit PIN and your data on the device you already trust.

## What changed

- The optional sync bridge (Cloudflare Worker + D1), the Google sign-in flow and all cloud sync commands are removed. There is no hosted instance and no second-device copy to set up.
- The vault now uses a local 8-digit PIN. First run asks for **Create PIN** and **Verify PIN**; later launches ask for a single **PIN**. The legacy fallback PIN is gone.
- Reset is local-only and requires typing `RESET` to confirm. It erases the local vault and backup; it cannot touch any remote copy because none is created.

## What didn't change

- Native SSH, SFTP, notes, local terminal and the AI chat / coding agent loop via the loopback MCP bridge all keep working exactly as before. The OpenRouter key remains sealed in your local vault and **Test connection** still proves `Connected — AI replied: Hello World!`.
- Strict CSP, secret redaction, native approvals, TOFU host pinning and reload-proof sessions are all still in place.

## Your upgrade

Existing users keep their vault file and can simply create a new local PIN (or reset). No hosts, identities or notes are migrated from the removed cloud copy — back up `vault.json` before switching builds if you want to carry anything over.
