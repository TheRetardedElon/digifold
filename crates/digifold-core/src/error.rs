use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Msg(String),
    #[error("wallet locked or missing")]
    Wallet,
    #[error("rpc: {0}")]
    Rpc(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("crypto")]
    Crypto,
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Msg(s)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
