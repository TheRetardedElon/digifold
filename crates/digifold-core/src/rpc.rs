//! Localhost JSON-RPC to Core Pro `dogecoind`. Stock methods only.

use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

use crate::backend::{Balance, ChainSource, Tip, Utxo};
use crate::error::{Error, Result};
use crate::network::Network;

#[derive(Clone, Debug)]
pub struct RpcConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
}

impl RpcConfig {
    pub fn mainnet_local() -> Self {
        Self::for_network(Network::Main)
    }

    pub fn for_network(net: Network) -> Self {
        let (user, password) = load_cookie(net)
            .or_else(|| load_conf_rpc(net))
            .unwrap_or_default();
        RpcConfig {
            host: "127.0.0.1".into(),
            port: net.rpc_port(),
            user,
            password,
        }
    }
}

fn cookie_path(net: Network) -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    let mut p = PathBuf::from(appdata);
    p.push("Dogecoin");
    match net {
        Network::Main => p.push(".cookie"),
        Network::Test => {
            p.push("testnet3");
            p.push(".cookie");
        }
    }
    Some(p)
}

fn load_cookie(net: Network) -> Option<(String, String)> {
    let p = cookie_path(net)?;
    let s = fs::read_to_string(p).ok()?;
    let (u, pw) = s.trim().split_once(':')?;
    Some((u.to_string(), pw.to_string()))
}

fn datadir(net: Network) -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    let mut p = PathBuf::from(appdata);
    p.push("Dogecoin");
    if net == Network::Test {
        p.push("testnet3");
    }
    Some(p)
}

fn load_conf_rpc(net: Network) -> Option<(String, String)> {
    let mut p = datadir(net)?;
    p.push("dogecoin.conf");
    let s = fs::read_to_string(p).ok()?;
    let mut user = None;
    let mut password = None;
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(v) = line.strip_prefix("rpcuser=") {
            user = Some(v.trim().to_string());
        }
        if let Some(v) = line.strip_prefix("rpcpassword=") {
            password = Some(v.trim().to_string());
        }
    }
    Some((user?, password?))
}

pub struct NodeClient {
    pub cfg: RpcConfig,
}

impl NodeClient {
    pub fn new(cfg: RpcConfig) -> Self {
        NodeClient { cfg }
    }

    pub fn call(&self, method: &str, params: Value) -> Result<Value> {
        if self.cfg.user.is_empty() {
            return Err(Error::Rpc(
                "no RPC cookie/credentials (is dogecoind running?)".into(),
            ));
        }
        let url = format!("http://{}:{}/", self.cfg.host, self.cfg.port);
        let body = json!({
            "jsonrpc": "1.0",
            "id": "digifold",
            "method": method,
            "params": params,
        });
        let basic = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            format!("{}:{}", self.cfg.user, self.cfg.password),
        );
        let resp = ureq::post(&url)
            .set("Authorization", &format!("Basic {basic}"))
            .set("Content-Type", "application/json")
            .send_json(body)
            .map_err(|e: ureq::Error| Error::Rpc(e.to_string()))?;
        let v: Value = resp
            .into_json()
            .map_err(|e: std::io::Error| Error::Rpc(e.to_string()))?;
        if let Some(err) = v.get("error") {
            if !err.is_null() {
                return Err(Error::Rpc(err.to_string()));
            }
        }
        Ok(v.get("result").cloned().unwrap_or(Value::Null))
    }

    pub fn getblockchaininfo(&self) -> Result<Value> {
        self.call("getblockchaininfo", json!([]))
    }

    pub fn sendrawtransaction(&self, hex: &str) -> Result<String> {
        let r = self.call("sendrawtransaction", json!([hex]))?;
        r.as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| Error::Rpc("bad sendrawtransaction result".into()))
    }
}

impl ChainSource for NodeClient {
    fn tip(&self) -> Result<Tip> {
        let v = self.getblockchaininfo()?;
        Ok(Tip {
            height: v.get("blocks").and_then(|x| x.as_i64()).unwrap_or(-1),
            source: "local dogecoind".into(),
        })
    }

    fn balance(&self, _address: &str) -> Result<Balance> {
        Err(Error::Rpc(
            "local core has no watch of Digifold keys — use Light, or importaddress later".into(),
        ))
    }

    fn utxos(&self, _address: &str) -> Result<Vec<Utxo>> {
        Err(Error::Rpc(
            "local core UTXO scan not used — Light backend lists coins for this wallet".into(),
        ))
    }

    fn broadcast(&self, raw_tx_hex: &str) -> Result<String> {
        self.sendrawtransaction(raw_tx_hex)
    }
}
