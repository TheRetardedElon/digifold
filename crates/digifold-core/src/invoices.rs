//! Local invoice book: payment requests and received coins, with labels.
//! Not a second chain. Labels live on this PC next to the wallet file.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::backend::Utxo;
use crate::error::Result;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceKind {
    Received,
    Request,
}

impl InvoiceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            InvoiceKind::Received => "received",
            InvoiceKind::Request => "request",
        }
    }
}

/// Why this money moved. User-assigned; the chain does not know.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceLabel {
    Unlabeled,
    /// Someone just sent DOGE (gift, reimbursement, “here you go”).
    Transfer,
    /// They paid you for something (sale).
    Sale,
    /// You paid them (outgoing; used when send is wired).
    Purchase,
    Refund,
    Other,
}

impl InvoiceLabel {
    pub const ALL: [InvoiceLabel; 6] = [
        InvoiceLabel::Unlabeled,
        InvoiceLabel::Transfer,
        InvoiceLabel::Sale,
        InvoiceLabel::Purchase,
        InvoiceLabel::Refund,
        InvoiceLabel::Other,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            InvoiceLabel::Unlabeled => "unlabeled",
            InvoiceLabel::Transfer => "transfer",
            InvoiceLabel::Sale => "sale",
            InvoiceLabel::Purchase => "purchase",
            InvoiceLabel::Refund => "refund",
            InvoiceLabel::Other => "other",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvoiceRecord {
    pub id: String,
    pub kind: InvoiceKind,
    pub txid: Option<String>,
    pub vout: Option<u32>,
    pub amount_koinu: u64,
    pub address: String,
    pub label: InvoiceLabel,
    #[serde(default)]
    pub memo: String,
    pub height: i64,
    pub created_unix: u64,
    #[serde(default)]
    pub uri: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InvoiceBook {
    #[serde(default)]
    pub items: Vec<InvoiceRecord>,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn default_invoices_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Digifold").join("invoices.json")
}

impl InvoiceBook {
    pub fn load() -> Self {
        let p = default_invoices_path();
        let Ok(s) = fs::read_to_string(&p) else {
            return Self::default();
        };
        serde_json::from_str(&s).unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let p = default_invoices_path();
        if let Some(dir) = p.parent() {
            fs::create_dir_all(dir)?;
        }
        let s = serde_json::to_string_pretty(self).unwrap_or_else(|_| "{\"items\":[]}".into());
        fs::write(p, s)?;
        Ok(())
    }

    pub fn add_request(
        &mut self,
        address: &str,
        amount_koinu: u64,
        uri: String,
        label: InvoiceLabel,
        memo: String,
    ) -> String {
        let id = format!("req:{}", now_unix());
        self.items.insert(
            0,
            InvoiceRecord {
                id: id.clone(),
                kind: InvoiceKind::Request,
                txid: None,
                vout: None,
                amount_koinu,
                address: address.to_string(),
                label,
                memo,
                height: 0,
                created_unix: now_unix(),
                uri: Some(uri),
            },
        );
        id
    }

    /// Turn new UTXOs into received invoices. Copy label/memo from a matching open request.
    pub fn ingest_received(&mut self, address: &str, utxos: &[Utxo]) -> bool {
        let mut dirty = false;
        for u in utxos {
            let id = format!("recv:{}:{}", u.txid, u.vout);
            if self.items.iter().any(|i| i.id == id) {
                if let Some(it) = self.items.iter_mut().find(|i| i.id == id) {
                    if it.height != u.height {
                        it.height = u.height;
                        dirty = true;
                    }
                }
                continue;
            }
            let mut label = InvoiceLabel::Unlabeled;
            let mut memo = String::new();
            if let Some(req) = self.items.iter_mut().find(|i| {
                i.kind == InvoiceKind::Request
                    && i.txid.is_none()
                    && i.address == address
                    && (i.amount_koinu == 0 || i.amount_koinu == u.value_koinu)
            }) {
                label = req.label;
                memo = req.memo.clone();
                req.txid = Some(u.txid.clone());
                req.vout = Some(u.vout);
                req.height = u.height;
            }
            self.items.insert(
                0,
                InvoiceRecord {
                    id,
                    kind: InvoiceKind::Received,
                    txid: Some(u.txid.clone()),
                    vout: Some(u.vout),
                    amount_koinu: u.value_koinu,
                    address: address.to_string(),
                    label,
                    memo,
                    height: u.height,
                    created_unix: now_unix(),
                    uri: None,
                },
            );
            dirty = true;
        }
        dirty
    }
}
