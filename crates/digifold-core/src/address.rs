use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

use crate::network::Network;

pub fn hash160(data: &[u8]) -> [u8; 20] {
    let sha = Sha256::digest(data);
    let ripe = Ripemd160::digest(sha);
    let mut out = [0u8; 20];
    out.copy_from_slice(&ripe);
    out
}

pub fn double_sha256(data: &[u8]) -> [u8; 32] {
    let first = Sha256::digest(data);
    let second = Sha256::digest(first);
    let mut out = [0u8; 32];
    out.copy_from_slice(&second);
    out
}

pub fn base58check(version: u8, payload: &[u8]) -> String {
    let mut body = Vec::with_capacity(1 + payload.len() + 4);
    body.push(version);
    body.extend_from_slice(payload);
    let sum = double_sha256(&body);
    body.extend_from_slice(&sum[..4]);
    base58::ToBase58::to_base58(body.as_slice())
}

/// P2PKH from a compressed secp256k1 public key (33 bytes).
pub fn p2pkh_from_pubkey(network: Network, pubkey: &[u8]) -> String {
    let h = hash160(pubkey);
    base58check(network.p2pkh_version(), &h)
}

/// P2SH from a redeem script.
pub fn p2sh_from_script(network: Network, redeem: &[u8]) -> String {
    let h = hash160(redeem);
    base58check(network.p2sh_version(), &h)
}

pub fn decode_p2pkh(addr: &str) -> Option<(u8, [u8; 20])> {
    use base58::FromBase58;
    let raw = addr.from_base58().ok()?;
    if raw.len() != 25 {
        return None;
    }
    let sum = double_sha256(&raw[..21]);
    if sum[..4] != raw[21..] {
        return None;
    }
    let mut h = [0u8; 20];
    h.copy_from_slice(&raw[1..21]);
    Some((raw[0], h))
}

/// P2PKH scriptPubKey.
pub fn p2pkh_script(hash160: &[u8; 20]) -> Vec<u8> {
    let mut s = Vec::with_capacity(25);
    s.extend_from_slice(&[0x76, 0xa9, 0x14]);
    s.extend_from_slice(hash160);
    s.extend_from_slice(&[0x88, 0xac]);
    s
}

/// Electrum scripthash: sha256(scriptPubKey), reversed, hex.
pub fn electrum_scripthash(hash160: &[u8; 20]) -> String {
    let script = p2pkh_script(hash160);
    let mut h = Sha256::digest(&script);
    h.reverse();
    hex::encode(h)
}

/// BIP21 payment request. Independent of any retail site.
/// `dogecoin:<address>` or `dogecoin:<address>?amount=<doge>`
pub fn encode_dogecoin_uri(address: &str, amount_doge: Option<f64>) -> String {
    match amount_doge {
        Some(a) if a > 0.0 => {
            let s = format!("{a:.8}");
            let s = s.trim_end_matches('0').trim_end_matches('.');
            format!("dogecoin:{address}?amount={s}")
        }
        _ => format!("dogecoin:{address}"),
    }
}

/// Parse a BIP21 `dogecoin:` URI. Amount is DOGE, not koinu.
pub fn parse_dogecoin_uri(s: &str) -> Option<(String, Option<f64>)> {
    let s = s.trim();
    let rest = s.strip_prefix("dogecoin:")?;
    let (addr, query) = match rest.split_once('?') {
        Some(p) => p,
        None => (rest, ""),
    };
    if addr.is_empty() {
        return None;
    }
    let mut amount = None;
    if !query.is_empty() {
        for part in query.split('&') {
            if let Some(v) = part.strip_prefix("amount=") {
                amount = v.parse().ok();
            }
        }
    }
    Some((addr.to_string(), amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bip21_roundtrip() {
        let u = encode_dogecoin_uri("Dabc", Some(1.5));
        assert_eq!(u, "dogecoin:Dabc?amount=1.5");
        let (a, amt) = parse_dogecoin_uri(&u).unwrap();
        assert_eq!(a, "Dabc");
        assert_eq!(amt, Some(1.5));
        assert_eq!(encode_dogecoin_uri("Dabc", None), "dogecoin:Dabc");
    }
}
