//! Encrypted mnemonic on disk. Isolated from dogecoind chainstate.

use argon2::Argon2;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use rand::RngCore;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::network::Network;

const MAGIC: &[u8; 8] = b"DGFOLD01";

pub fn default_wallet_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Digifold").join("wallet.bin")
}

fn derive_key(pass: &str, salt: &[u8]) -> Result<[u8; 32]> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(pass.as_bytes(), salt, &mut key)
        .map_err(|_| Error::Crypto)?;
    Ok(key)
}

pub fn save_mnemonic(path: &Path, mnemonic: &str, network: Network, pass: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut salt = [0u8; 16];
    let mut nonce_b = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_b);
    let key = derive_key(pass, &salt)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&key).map_err(|_| Error::Crypto)?;
    let plaintext = format!("{}|{}", network.as_str(), mnemonic);
    let nonce = Nonce::from_slice(&nonce_b);
    let ct = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|_| Error::Crypto)?;
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_b);
    out.extend_from_slice(&ct);
    fs::write(path, out)?;
    Ok(())
}

pub fn load_mnemonic(path: &Path, pass: &str) -> Result<(Network, String)> {
    let raw = fs::read(path)?;
    if raw.len() < 8 + 16 + 12 + 16 || &raw[..8] != MAGIC {
        return Err(Error::Wallet);
    }
    let salt = &raw[8..24];
    let nonce_b = &raw[24..36];
    let ct = &raw[36..];
    let key = derive_key(pass, salt)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&key).map_err(|_| Error::Crypto)?;
    let nonce = Nonce::from_slice(nonce_b);
    let pt = cipher.decrypt(nonce, ct).map_err(|_| Error::Wallet)?;
    let s = String::from_utf8(pt).map_err(|_| Error::Wallet)?;
    let (net, m) = s.split_once('|').ok_or(Error::Wallet)?;
    let network = match net {
        "test" => Network::Test,
        _ => Network::Main,
    };
    Ok((network, m.to_string()))
}
