//! Optional POS / invoice URI (`digifold://pay`). Not required for L1.
//! A sale can be an invoice. Instant is not an L1 confirmation. Never "L2".

use serde::{Deserialize, Serialize};

/// On-device split of what the user can spend. Not two chains.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Balances {
    /// Confirmed (or watch-only) L1 P2PKH / vault deposits.
    pub on_chain_koinu: u64,
    /// Open invoices / payment requests. **Not L1.** Not a second chain.
    pub invoice_koinu: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatus {
    Pending,
    GpeAccepted,
    L1Confirmed,
    Withdrawn,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Invoice {
    pub id: String,
    pub amount_koinu: u64,
    pub merchant_id: Option<String>,
    pub memo: Option<String>,
    pub status: InvoiceStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub invoice_id: String,
    pub issued_at_unix: u64,
    /// Always false until L1 confirms a withdraw/deposit as policy requires.
    pub final_on_l1: bool,
}

impl Receipt {
    pub fn for_invoice(inv: &Invoice, issued_at_unix: u64) -> Self {
        Receipt {
            invoice_id: inv.id.clone(),
            issued_at_unix,
            final_on_l1: matches!(inv.status, InvoiceStatus::L1Confirmed | InvoiceStatus::Withdrawn),
        }
    }
}

/// Local parse of a merchant QR. No private keys leave the device.
/// `digifold://pay?id=&koinu=`  (optional `merchant=`)
pub fn parse_pay_qr(s: &str) -> Option<Invoice> {
    let s = s.trim();
    let rest = s.strip_prefix("digifold://pay?")?;
    let mut id = None;
    let mut koinu = None;
    let mut merchant = None;
    for part in rest.split('&') {
        let (k, v) = part.split_once('=')?;
        match k {
            "id" => id = Some(v.to_string()),
            "koinu" => koinu = v.parse().ok(),
            "merchant" => merchant = Some(v.to_string()),
            _ => {}
        }
    }
    Some(Invoice {
        id: id?,
        amount_koinu: koinu?,
        merchant_id: merchant,
        memo: None,
        status: InvoiceStatus::Pending,
    })
}

pub fn encode_pay_qr(inv: &Invoice) -> String {
    let mut q = format!("digifold://pay?id={}&koinu={}", inv.id, inv.amount_koinu);
    if let Some(m) = &inv.merchant_id {
        q.push_str("&merchant=");
        q.push_str(m);
    }
    q
}
