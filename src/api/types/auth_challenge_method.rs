pub use crate::prelude::*;

/// Authentication challenge method. The only supported value is `web3`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AuthChallengeMethod {
    #[serde(rename = "web3")]
    Web3,
}
impl fmt::Display for AuthChallengeMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Web3 => "web3",
        };
        write!(f, "{}", s)
    }
}
