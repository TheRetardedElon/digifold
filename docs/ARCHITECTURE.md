# Digifold architecture

Canonical long form: `hub/index.html` (DocHub). This file is the crate map.

```
  [ user device ]
        |
   Digifold (keys in wallet.bin)
        |
        +-- default: public Electrum (TLS)  →  full nodes  →  L1
        |
        +-- optional: localhost JSON-RPC :22555  →  this PC's dogecoind  →  L1
        |
   GPE platform (invoices / receipts)  -- HTTP, no private keys
```

- **One chain.** Digifold does not validate blocks. Public full nodes do. Local Core is optional.
- **One keystore.** BIP39 mnemonic → BIP32 `m/44'/3'/account'/change/index` (Dogecoin coin type `3`).
- **Receive default:** P2PKH. P2SH+CLTV vault is a later address type; both script branches must sign on this device.
- **Broadcast:** Electrum `blockchain.transaction.broadcast`, or optional Core `sendrawtransaction`. GUI Send is not wired until coin select + P2PKH sign exist.
- **Desktop now, mobile later:** same `digifold-core` crate; thin UI per OS.
- **Ledger-first.** Store, spend, A→B. No meme feed. No social graph.
- **Two balances, one chain:** on-chain (P2PKH / later vault) vs GPE receipt (not final, not an L2).
- **Sync (default): public Electrum.** No local `dogecoind`. Digifold asks for UTXOs / broadcasts signed hex. The wallet is the source of truth for keys; L1 is the source of truth for coins.
- **Sync (optional): Core Pro on this PC** for operators who already run a node. Broadcast can use RPC; keys still never go to the node. Balance/UTXO still Light until watch-only import.
- **Native P2P SPV** (talk to `:22556`, headers, bloom) is later. Dogecoin **AuxPoW** means you cannot treat headers as Bitcoin’s 80-byte-only proof. Don’t ship a fake header chain.
- Digifold never runs `ConnectBlock`. Consensus stays in the network’s full nodes.
- **State:** encrypted wallet file now; SQLite UTXO/history later — never the node’s MDBX/LevelDB.
- **CPFP:** ops unstick for a stuck L1 send, not the retail product.

`ChainSource` trait: `tip`, `balance`, `utxos`, `broadcast`.

Stock Core RPC used if LocalCore is on: `getblockchaininfo`, `sendrawtransaction`.
Digifold does **not** rely on the node’s `wallet.dat` for user funds. The node may `importaddress` (watch-only) later so a local daemon can see deposits.

## Roles

| Role | Process |
|---|---|
| Wallet | `digifold` / `digifold-gui` |
| Index (default) | Public Electrum-DOGE |
| Node (optional) | `dogecoind` (Core Pro on this PC) |
| Retail ledger | GoPastEarth invoice service |
