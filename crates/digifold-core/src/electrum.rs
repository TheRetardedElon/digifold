//! Public Electrum (light). Digifold stays the source of truth; servers only
//! answer UTXOs / broadcast. Not a full node. Not required to run Core.

use native_tls::TlsConnector;
use serde_json::{json, Value};
use std::io::{self, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::address::{decode_p2pkh, electrum_scripthash};
use crate::backend::{Balance, ChainSource, Tip, Utxo};
use crate::error::{Error, Result};

pub struct ElectrumEndpoint {
    pub host: &'static str,
    pub port: u16,
    pub tls: bool,
}

/// Known-good Dogecoin Electrum endpoints (monitored public servers).
pub const MAINNET_SERVERS: &[ElectrumEndpoint] = &[
    ElectrumEndpoint { host: "doge.aftrek.org", port: 50002, tls: true },
    ElectrumEndpoint { host: "electrum1.cipig.net", port: 20060, tls: true },
    ElectrumEndpoint { host: "electrum2.cipig.net", port: 20060, tls: true },
    ElectrumEndpoint { host: "dogecoin.stackwallet.com", port: 50022, tls: true },
    ElectrumEndpoint { host: "doge.aftrek.org", port: 50001, tls: false },
];

pub struct ElectrumClient {
    servers: Vec<ElectrumEndpoint>,
}

impl Default for ElectrumClient {
    fn default() -> Self {
        Self {
            servers: MAINNET_SERVERS
                .iter()
                .map(|e| ElectrumEndpoint {
                    host: e.host,
                    port: e.port,
                    tls: e.tls,
                })
                .collect(),
        }
    }
}

fn connect(ep: &ElectrumEndpoint) -> Result<TcpStream> {
    use std::net::ToSocketAddrs;
    let mut last = Error::Rpc(format!("dns {}:{}", ep.host, ep.port));
    let addrs = (ep.host, ep.port)
        .to_socket_addrs()
        .map_err(|e| Error::Rpc(e.to_string()))?;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
            Ok(s) => return Ok(s),
            Err(e) => last = Error::Rpc(format!("{addr}: {e}")),
        }
    }
    Err(last)
}

fn parse_electrum_value(v: Value) -> Result<Value> {
    if let Some(err) = v.get("error") {
        if !err.is_null() {
            return Err(Error::Rpc(err.to_string()));
        }
    }
    Ok(v.get("result").cloned().unwrap_or(Value::Null))
}

struct LineSock<S: io::Read + Write> {
    s: S,
    buf: Vec<u8>,
}

impl<S: io::Read + Write> LineSock<S> {
    fn new(s: S) -> Self {
        Self { s, buf: Vec::new() }
    }

    fn read_line(&mut self) -> Result<String> {
        loop {
            if let Some(p) = self.buf.iter().position(|&b| b == b'\n') {
                let line = String::from_utf8_lossy(&self.buf[..=p]).into_owned();
                self.buf.drain(..=p);
                return Ok(line);
            }
            let mut tmp = [0u8; 2048];
            let n = self.s.read(&mut tmp).map_err(|e| Error::Rpc(e.to_string()))?;
            if n == 0 {
                return Err(Error::Rpc("electrum eof".into()));
            }
            self.buf.extend_from_slice(&tmp[..n]);
            if self.buf.len() > 1_000_000 {
                return Err(Error::Rpc("electrum line too long".into()));
            }
        }
    }

    fn call(&mut self, id: u64, method: &str, params: Value) -> Result<Value> {
        let req = json!({"id": id, "method": method, "params": params});
        writeln!(self.s, "{req}").map_err(|e| Error::Rpc(e.to_string()))?;
        self.s.flush().map_err(|e| Error::Rpc(e.to_string()))?;
        for _ in 0..12 {
            let line = self.read_line()?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let v: Value = serde_json::from_str(line).map_err(|e| Error::Rpc(e.to_string()))?;
            if v.get("id").and_then(|x| x.as_u64()) == Some(id) {
                return parse_electrum_value(v);
            }
        }
        Err(Error::Rpc(format!("electrum no reply for id {id}")))
    }
}

fn call_batch(ep: &ElectrumEndpoint, reqs: &[(u64, &str, Value)]) -> Result<Vec<Value>> {
    let tcp = connect(ep)?;
    tcp.set_read_timeout(Some(Duration::from_secs(8)))
        .map_err(|e| Error::Rpc(e.to_string()))?;
    tcp.set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| Error::Rpc(e.to_string()))?;
    tcp.set_nodelay(true).ok();

    if ep.tls {
        let connector = TlsConnector::builder()
            .danger_accept_invalid_certs(false)
            .build()
            .map_err(|e| Error::Rpc(e.to_string()))?;
        let tls = connector
            .connect(ep.host, tcp)
            .map_err(|e| Error::Rpc(format!("tls {}:{}: {e}", ep.host, ep.port)))?;
        let mut sock = LineSock::new(tls);
        reqs.iter()
            .map(|(id, method, params)| sock.call(*id, method, params.clone()))
            .collect()
    } else {
        let mut sock = LineSock::new(tcp);
        reqs.iter()
            .map(|(id, method, params)| sock.call(*id, method, params.clone()))
            .collect()
    }
}

fn parse_utxos(v: &Value) -> Vec<Utxo> {
    let arr = v.as_array().cloned().unwrap_or_default();
    arr.iter()
        .filter_map(|u| {
            Some(Utxo {
                txid: u.get("tx_hash")?.as_str()?.to_string(),
                vout: u.get("tx_pos")?.as_u64()? as u32,
                value_koinu: u.get("value")?.as_u64()?,
                height: u.get("height")?.as_i64().unwrap_or(0),
            })
        })
        .collect()
}

fn parse_balance(v: &Value) -> Balance {
    Balance {
        confirmed_koinu: v.get("confirmed").and_then(|x| x.as_u64()).unwrap_or(0),
        unconfirmed_koinu: v.get("unconfirmed").and_then(|x| x.as_u64()).unwrap_or(0),
    }
}

fn parse_tip(v: &Value, src: String) -> Tip {
    Tip {
        height: v.get("height").and_then(|x| x.as_i64()).unwrap_or(-1),
        source: format!("electrum {src}"),
    }
}

impl ElectrumClient {
    fn call_first(&self, reqs: &[(u64, &str, Value)]) -> Result<(Vec<Value>, String)> {
        let mut errors = Vec::new();
        for ep in &self.servers {
            match call_batch(ep, reqs) {
                Ok(v) => return Ok((v, format!("{}:{}", ep.host, ep.port))),
                Err(e) => errors.push(format!("{}:{} {e}", ep.host, ep.port)),
            }
        }
        Err(Error::Rpc(if errors.is_empty() {
            "no electrum server".into()
        } else {
            errors.join(" | ")
        }))
    }

    fn scripthash(addr: &str) -> Result<String> {
        let (_ver, h) = decode_p2pkh(addr).ok_or_else(|| Error::Msg("not a P2PKH address".into()))?;
        Ok(electrum_scripthash(&h))
    }

    /// One TCP/TLS session: tip, and if `address` is set, balance + UTXOs.
    pub fn snapshot(&self, address: &str) -> Result<(Tip, Balance, Vec<Utxo>)> {
        if address.is_empty() {
            let (vs, src) = self.call_first(&[(1, "blockchain.headers.subscribe", json!([]))])?;
            return Ok((parse_tip(&vs[0], src), Balance::default(), Vec::new()));
        }
        let sh = Self::scripthash(address)?;
        let (vs, src) = self.call_first(&[
            (1, "blockchain.headers.subscribe", json!([])),
            (2, "blockchain.scripthash.get_balance", json!([sh.clone()])),
            (3, "blockchain.scripthash.listunspent", json!([sh])),
        ])?;
        Ok((
            parse_tip(&vs[0], src),
            parse_balance(&vs[1]),
            parse_utxos(&vs[2]),
        ))
    }
}

impl ChainSource for ElectrumClient {
    fn tip(&self) -> Result<Tip> {
        let (t, _, _) = self.snapshot("")?;
        Ok(t)
    }

    fn balance(&self, address: &str) -> Result<Balance> {
        let (_, b, _) = self.snapshot(address)?;
        Ok(b)
    }

    fn utxos(&self, address: &str) -> Result<Vec<Utxo>> {
        let (_, _, u) = self.snapshot(address)?;
        Ok(u)
    }

    fn broadcast(&self, raw_tx_hex: &str) -> Result<String> {
        let (vs, _) = self.call_first(&[(1, "blockchain.transaction.broadcast", json!([raw_tx_hex]))])?;
        vs[0]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| Error::Rpc("broadcast: expected txid".into()))
    }
}
