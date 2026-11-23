pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BotSourceIdentityFourType {
    #[serde(rename = "WALLET")]
    Wallet,
}
impl fmt::Display for BotSourceIdentityFourType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Wallet => "WALLET",
        };
        write!(f, "{}", s)
    }
}
