use hmac::{Hmac, Mac};
use secp256k1::{PublicKey, Scalar, Secp256k1, SecretKey};
use sha2::Sha512;
use zeroize::Zeroize;

use crate::address::p2pkh_from_pubkey;
use crate::error::{Error, Result};
use crate::network::Network;

type HmacSha512 = Hmac<Sha512>;

const HARDEN: u32 = 0x8000_0000;

#[derive(Clone)]
pub struct ExtPriv {
    pub key: SecretKey,
    pub chain: [u8; 32],
}

impl Drop for ExtPriv {
    fn drop(&mut self) {
        self.chain.zeroize();
    }
}

pub fn mnemonic_new(words: usize) -> Result<String> {
    let m = match words {
        12 => bip39::Mnemonic::generate(12).map_err(|e| Error::Msg(e.to_string()))?,
        24 => bip39::Mnemonic::generate(24).map_err(|e| Error::Msg(e.to_string()))?,
        n => return Err(Error::Msg(format!("words must be 12 or 24, got {n}"))),
    };
    Ok(m.to_string())
}

pub fn seed_from_mnemonic(mnemonic: &str, passphrase: &str) -> Result<[u8; 64]> {
    let m = bip39::Mnemonic::parse_normalized(mnemonic).map_err(|e| Error::Msg(e.to_string()))?;
    Ok(m.to_seed(passphrase))
}

fn hmac_sha512(key: &[u8], data: &[u8]) -> [u8; 64] {
    let mut mac = HmacSha512::new_from_slice(key).expect("hmac key");
    mac.update(data);
    let bytes = mac.finalize().into_bytes();
    let mut out = [0u8; 64];
    out.copy_from_slice(&bytes);
    out
}

pub fn master_from_seed(seed: &[u8]) -> Result<ExtPriv> {
    let i = hmac_sha512(b"Bitcoin seed", seed);
    let sk = SecretKey::from_slice(&i[..32]).map_err(|_| Error::Crypto)?;
    let mut chain = [0u8; 32];
    chain.copy_from_slice(&i[32..]);
    Ok(ExtPriv { key: sk, chain })
}

fn ckd_priv(parent: &ExtPriv, index: u32) -> Result<ExtPriv> {
    let secp = Secp256k1::new();
    let mut data = Vec::with_capacity(37);
    if index & HARDEN != 0 {
        data.push(0);
        data.extend_from_slice(&parent.key.secret_bytes());
    } else {
        let pk = PublicKey::from_secret_key(&secp, &parent.key);
        data.extend_from_slice(&pk.serialize());
    }
    data.extend_from_slice(&index.to_be_bytes());
    let i = hmac_sha512(&parent.chain, &data);
    let mut il = [0u8; 32];
    il.copy_from_slice(&i[..32]);
    let tweak = Scalar::from_be_bytes(il).map_err(|_| Error::Crypto)?;
    let child = parent.key.add_tweak(&tweak).map_err(|_| Error::Crypto)?;
    let mut chain = [0u8; 32];
    chain.copy_from_slice(&i[32..]);
    Ok(ExtPriv { key: child, chain })
}

fn derive_path(master: &ExtPriv, path: &[u32]) -> Result<ExtPriv> {
    let mut n = master.clone();
    for i in path {
        n = ckd_priv(&n, *i)?;
    }
    Ok(n)
}

/// BIP44: m/44'/3'/account'/change/index  (coin type 3 = Dogecoin)
pub fn derive_receive(network: Network, seed: &[u8], account: u32, index: u32) -> Result<(SecretKey, String)> {
    let master = master_from_seed(seed)?;
    let path = [
        44 | HARDEN,
        network.bip44_coin() | HARDEN,
        account | HARDEN,
        0,
        index,
    ];
    let x = derive_path(&master, &path)?;
    let secp = Secp256k1::new();
    let pk = PublicKey::from_secret_key(&secp, &x.key);
    let addr = p2pkh_from_pubkey(network, &pk.serialize());
    Ok((x.key, addr))
}

pub fn pubkey_hex(sk: &SecretKey) -> String {
    let secp = Secp256k1::new();
    let pk = PublicKey::from_secret_key(&secp, sk);
    hex::encode(pk.serialize())
}
