# Digifold × GoPastEarth

A Dogecoin transaction is a transaction. A **sale** is a GPE invoice. Instant is a **receipt**, not an L1 confirmation and **not an L2**. L1 is still about a minute.

Retail POS: scan `digifold://pay?id=&koinu=` locally. Fiat conversion, if any, is GPE’s invoice field — Digifold does not invent a second chain.

## Rules

- User private key never on GPE hosts.
- No GPE bit in the P2P handshake. No user-vs-business type on-chain.
- No new opcodes. No CSV. No L2 claim.
- GPE cannot move vault coins with only its key.
- After locktime the user sweeps alone (CLTV branch).

## Types (this crate)

`Invoice` — id, amount (koinu), status (`pending` | `gpe_accepted` | `l1_confirmed` | `withdrawn`).  
`Receipt` — invoice id, issued-at, **not final**.  
`VaultOpen` — user pubkey, GPE pubkey, locktime, redeem script (given to the user). Watch-only on the node via `importaddress`.

Vault script (not enabled for deposits until the CLI can sign IF and ELSE):

```
OP_IF
  2 <userPubkey> <gpePubkey> 2 OP_CHECKMULTISIG
OP_ELSE
  <locktime> OP_CHECKLOCKTIMEVERIFY OP_DROP
  <userPubkey> OP_CHECKSIG
OP_ENDIF
```

Timeout spends need `nLockTime >= locktime` and `nSequence != 0xffffffff`.

## Mesh

When a second GPE `dogecoind` exists: `addnode` + `whitelist` on **22556**. Reliability, not a faster block.
