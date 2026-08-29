/// Dogecoin networks Digifold talks to (same as Core `-testnet` / main).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Main,
    Test,
}

impl Network {
    pub fn p2pkh_version(self) -> u8 {
        match self {
            Network::Main => 0x1e,
            Network::Test => 0x71,
        }
    }

    pub fn p2sh_version(self) -> u8 {
        match self {
            Network::Main => 0x16,
            Network::Test => 0xc4,
        }
    }

    pub fn bip44_coin(self) -> u32 {
        match self {
            Network::Main => 3,
            Network::Test => 3,
        }
    }

    pub fn rpc_port(self) -> u16 {
        match self {
            Network::Main => 22555,
            Network::Test => 44555,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Network::Main => "main",
            Network::Test => "test",
        }
    }
}
