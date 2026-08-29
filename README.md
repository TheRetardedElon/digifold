# Digifold

Dogecoin wallet for desktop first (mobile later). A wallet / ledger: store, spend, A→B. Keys stay on the device. Coins live on public Dogecoin L1. An **invoice** is a payment request (your address + amount), not a faster block and not an L2.

This is a new project. It is not a rebrand of anyone else’s wallet.

## What it is

| Piece | Role |
|---|---|
| **Digifold** | HD keys, P2PKH receive, later P2SH+CLTV vault signing |
| **Electrum (default)** | Light index: UTXOs + broadcast. No local chain download. |
| **dogecoind (optional)** | If Core Pro is already on this PC: tip + `sendrawtransaction`. |
| **Invoice** | BIP21 payment request (`dogecoin:…?amount=`). Optional storefront URI. Never holds keys. |

Consensus (AuxPoW, subsidy, scripts) is not modified here. A Dogecoin transaction is a transaction. An invoice is a **payment request**, not L1 until they pay it.

## PC (now)

Rust workspace:

```
crates/digifold-core   library (keys, address, Electrum, RPC, GPE types)
crates/digifold-cli    command line
crates/digifold-gui    desktop app
```

```
cargo run -p digifold-gui
```

Windows installer (per-user, no admin; does not touch your keys):

```
powershell -ExecutionPolicy Bypass -File packaging/windows/build-installer.ps1
```

Output: `dist/digifold-0.1.0-win64-setup.exe`

CLI is still there (`digifold-cli`) for scripts. The desktop app is the wallet.

Default wallet file: `%APPDATA%\Digifold\wallet.bin` (passphrase-encrypted).
**Default sync: Light (public Electrum)** — no blockchain download, no local daemon.
Optional: “This PC (Core Pro)” if you already run `dogecoind`.

**Receive works today** (anyone pays your `D…` address; Light shows it).
**Send is not wired** (coin select + P2PKH sign next).

## Not in v0

- Spend from the GUI
- Mobile UI
- Spending from the vault template (paper until both script branches sign)
- Uploading keys to GPE
- A second consensus engine
- Native AuxPoW SPV

**DocHub (full topology / receive / send / ports):** open `hub/index.html` in a browser.

See also `docs/ARCHITECTURE.md` and `docs/GPE.md`.

This repository never contains wallet files, mnemonics, passphrases, or RPC cookies. Those live only in `%APPDATA%\Digifold` on your PC.
