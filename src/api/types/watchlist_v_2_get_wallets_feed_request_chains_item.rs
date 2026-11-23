pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum GetWalletsFeedRequestChainsItem {
    #[serde(rename = "SOL")]
    Sol,
}
impl fmt::Display for GetWalletsFeedRequestChainsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Sol => "SOL",
        };
        write!(f, "{}", s)
    }
}
