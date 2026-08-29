use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use digifold_core::electrum::ElectrumClient;
use digifold_core::gpe::{encode_pay_qr, parse_pay_qr, Invoice, InvoiceStatus, Receipt};
use digifold_core::keys::{derive_receive, mnemonic_new, pubkey_hex, seed_from_mnemonic};
use digifold_core::rpc::{NodeClient, RpcConfig};
use digifold_core::script::vault_address;
use digifold_core::store::{default_wallet_path, load_mnemonic, save_mnemonic};
use digifold_core::Network;
use hex::FromHex;

#[derive(Parser)]
#[command(name = "digifold", about = "Dogecoin wallet. Keys on this PC. Node is Core Pro.")]
struct Cli {
    #[arg(long)]
    testnet: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create an encrypted HD wallet (12 words).
    New,
    /// Show receive address m/44'/3'/0'/0/index
    Address {
        #[arg(long, default_value_t = 0)]
        index: u32,
    },
    /// Probe local dogecoind (getblockchaininfo).
    Node,
    /// Look up an address on public Electrum (no keys).
    Watch {
        address: String,
    },
    /// Parse or emit a GPE pay QR (receipt layer, not L1 final).
    Invoice {
        #[arg(long)]
        qr: Option<String>,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        koinu: Option<u64>,
    },
    /// Print a P2SH+CLTV vault address (do not deposit until both branches sign).
    VaultPreview {
        #[arg(long)]
        gpe_pubkey: String,
        #[arg(long)]
        locktime: u32,
        #[arg(long, default_value_t = 0)]
        index: u32,
    },
}

fn passphrase() -> Result<String> {
    if let Ok(p) = std::env::var("DIGIFOLD_PASS") {
        if !p.is_empty() {
            return Ok(p);
        }
    }
    let p = rpassword::prompt_password("wallet passphrase: ")?;
    if p.is_empty() {
        bail!("passphrase required");
    }
    Ok(p)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let net = if cli.testnet {
        Network::Test
    } else {
        Network::Main
    };
    let path = default_wallet_path();

    match cli.cmd {
        Cmd::New => {
            if path.exists() {
                bail!("wallet already exists at {}", path.display());
            }
            let pass = passphrase()?;
            if std::env::var("DIGIFOLD_PASS").is_err() {
                let confirm = rpassword::prompt_password("repeat passphrase: ")?;
                if pass != confirm {
                    bail!("passphrase mismatch");
                }
            }
            let mnemonic = mnemonic_new(12).map_err(|e| anyhow::anyhow!("{e}"))?;
            save_mnemonic(&path, &mnemonic, net, &pass).map_err(|e| anyhow::anyhow!("{e}"))?;
            println!("wrote {}", path.display());
            println!("write the 12 words on paper. Digifold will not show them again.");
            println!("{mnemonic}");
            let seed = seed_from_mnemonic(&mnemonic, "").map_err(|e| anyhow::anyhow!("{e}"))?;
            let (_, addr) = derive_receive(net, &seed, 0, 0).map_err(|e| anyhow::anyhow!("{e}"))?;
            println!("first receive: {addr}");
        }
        Cmd::Address { index } => {
            let pass = passphrase()?;
            let (stored_net, mnemonic) =
                load_mnemonic(&path, &pass).map_err(|e| anyhow::anyhow!("{e}"))?;
            let seed = seed_from_mnemonic(&mnemonic, "").map_err(|e| anyhow::anyhow!("{e}"))?;
            let (sk, addr) =
                derive_receive(stored_net, &seed, 0, index).map_err(|e| anyhow::anyhow!("{e}"))?;
            println!("{addr}");
            println!("pubkey {}", pubkey_hex(&sk));
        }
        Cmd::Node => {
            let cfg = RpcConfig::for_network(net);
            let c = NodeClient::new(cfg);
            let info = c.getblockchaininfo().map_err(|e| anyhow::anyhow!("{e}"))?;
            println!("{}", serde_json::to_string_pretty(&info)?);
        }
        Cmd::Watch { address } => {
            let (tip, bal, utxos) = ElectrumClient::default()
                .snapshot(&address)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            println!(
                "height {} ({})  confirmed {:.8}  unconfirmed {:.8}",
                tip.height,
                tip.source,
                bal.confirmed_koinu as f64 / 1e8,
                bal.unconfirmed_koinu as f64 / 1e8
            );
            for u in utxos {
                println!(
                    "  {} :{}  {:.8} DOGE  height {}",
                    u.txid,
                    u.vout,
                    u.value_koinu as f64 / 1e8,
                    u.height
                );
            }
        }
        Cmd::Invoice { qr, id, koinu } => {
            if let Some(q) = qr {
                let inv = parse_pay_qr(&q).context("not a digifold://pay QR")?;
                let rec = Receipt::for_invoice(&inv, 0);
                println!("invoice {}  {} koinu  {:?}", inv.id, inv.amount_koinu, inv.status);
                println!("receipt final_on_l1={}", rec.final_on_l1);
            } else {
                let inv = Invoice {
                    id: id.context("--id required")?,
                    amount_koinu: koinu.context("--koinu required")?,
                    merchant_id: None,
                    memo: None,
                    status: InvoiceStatus::Pending,
                };
                println!("{}", encode_pay_qr(&inv));
            }
        }
        Cmd::VaultPreview {
            gpe_pubkey,
            locktime,
            index,
        } => {
            let pass = passphrase()?;
            let (stored_net, mnemonic) =
                load_mnemonic(&path, &pass).map_err(|e| anyhow::anyhow!("{e}"))?;
            let seed = seed_from_mnemonic(&mnemonic, "").map_err(|e| anyhow::anyhow!("{e}"))?;
            let (sk, _) =
                derive_receive(stored_net, &seed, 0, index).map_err(|e| anyhow::anyhow!("{e}"))?;
            let user = hex::decode(pubkey_hex(&sk))?;
            let gpe = Vec::from_hex(gpe_pubkey.trim()).context("gpe_pubkey hex")?;
            let addr = vault_address(stored_net, &user, &gpe, locktime);
            println!("{addr}");
            println!("do not deposit: timeout/IF signing is not wired yet");
        }
    }
    Ok(())
}
