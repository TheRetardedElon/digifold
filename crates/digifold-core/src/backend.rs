//! Pluggable chain data. Digifold never needs a local full node.
//! Default: public Electrum. Optional: Core Pro RPC on this PC.

use crate::error::Result;

#[derive(Clone, Debug, Default)]
pub struct Balance {
    pub confirmed_koinu: u64,
    pub unconfirmed_koinu: u64,
}

#[derive(Clone, Debug)]
pub struct Utxo {
    pub txid: String,
    pub vout: u32,
    pub value_koinu: u64,
    pub height: i64,
}

#[derive(Clone, Debug)]
pub struct Tip {
    pub height: i64,
    pub source: String,
}

pub trait ChainSource: Send + Sync {
    fn tip(&self) -> Result<Tip>;
    fn balance(&self, address: &str) -> Result<Balance>;
    fn utxos(&self, address: &str) -> Result<Vec<Utxo>>;
    fn broadcast(&self, raw_tx_hex: &str) -> Result<String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendKind {
    /// Public Electrum — no local node.
    Light,
    /// Optional: this PC's Core Pro daemon.
    LocalCore,
}

impl BackendKind {
    pub fn as_str(self) -> &'static str {
        match self {
            BackendKind::Light => "light",
            BackendKind::LocalCore => "local-core",
        }
    }
}
