pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BotSourceIdentityZeroType {
    #[serde(rename = "INTEGRATION")]
    Integration,
}
impl fmt::Display for BotSourceIdentityZeroType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Integration => "INTEGRATION",
        };
        write!(f, "{}", s)
    }
}
