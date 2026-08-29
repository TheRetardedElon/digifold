//! Digifold: sovereign Dogecoin wallet. Keys and signing on-device.
//! Chain data is pluggable (Electrum default). Local Core is optional.

pub mod address;
pub mod backend;
pub mod electrum;
pub mod error;
pub mod gpe;
pub mod invoices;
pub mod keys;
pub mod network;
pub mod rpc;
pub mod script;
pub mod store;

pub use address::{encode_dogecoin_uri, parse_dogecoin_uri};
pub use backend::{BackendKind, Balance, ChainSource, Tip, Utxo};
pub use electrum::ElectrumClient;
pub use error::{Error, Result};
pub use gpe::{encode_pay_qr, parse_pay_qr, Balances, Invoice, InvoiceStatus, Receipt};
pub use invoices::{InvoiceBook, InvoiceKind, InvoiceLabel, InvoiceRecord};
pub use network::Network;
pub use rpc::{NodeClient, RpcConfig};
