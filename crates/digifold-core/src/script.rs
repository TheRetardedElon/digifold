//! Standard P2SH + CLTV vault (BIP65). No CSV. Not enabled for deposits until
//! this crate signs both branches.

use crate::address::p2sh_from_script;
use crate::network::Network;

const OP_IF: u8 = 0x63;
const OP_ELSE: u8 = 0x67;
const OP_ENDIF: u8 = 0x68;
const OP_DROP: u8 = 0x75;
const OP_CHECKSIG: u8 = 0xac;
const OP_CHECKMULTISIG: u8 = 0xae;
const OP_CLTV: u8 = 0xb1;
const OP_2: u8 = 0x52;

fn push_bytes(script: &mut Vec<u8>, data: &[u8]) {
    let n = data.len();
    if n < 0x4c {
        script.push(n as u8);
    } else if n <= 0xff {
        script.push(0x4c);
        script.push(n as u8);
    } else {
        script.push(0x4d);
        script.push((n & 0xff) as u8);
        script.push((n >> 8) as u8);
    }
    script.extend_from_slice(data);
}

fn push_u32_scriptnum(script: &mut Vec<u8>, v: u32) {
    if v == 0 {
        script.push(0x00);
        return;
    }
    let mut buf = v.to_le_bytes().to_vec();
    while buf.len() > 1 && buf[buf.len() - 1] == 0 {
        buf.pop();
    }
    if buf.last().copied().unwrap_or(0) & 0x80 != 0 {
        buf.push(0);
    }
    push_bytes(script, &buf);
}

/// Redeem script:
/// IF  2 <user> <gpe> 2 CHECKMULTISIG
/// ELSE <locktime> CLTV DROP <user> CHECKSIG
/// ENDIF
pub fn vault_redeem_script(user_pubkey: &[u8], gpe_pubkey: &[u8], locktime: u32) -> Vec<u8> {
    let mut s = Vec::new();
    s.push(OP_IF);
    s.push(OP_2);
    push_bytes(&mut s, user_pubkey);
    push_bytes(&mut s, gpe_pubkey);
    s.push(OP_2);
    s.push(OP_CHECKMULTISIG);
    s.push(OP_ELSE);
    push_u32_scriptnum(&mut s, locktime);
    s.push(OP_CLTV);
    s.push(OP_DROP);
    push_bytes(&mut s, user_pubkey);
    s.push(OP_CHECKSIG);
    s.push(OP_ENDIF);
    s
}

pub fn vault_address(network: Network, user_pubkey: &[u8], gpe_pubkey: &[u8], locktime: u32) -> String {
    let redeem = vault_redeem_script(user_pubkey, gpe_pubkey, locktime);
    p2sh_from_script(network, &redeem)
}
