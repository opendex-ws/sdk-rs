pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BotSourceIdentityOneType {
    #[serde(rename = "CALLER")]
    Caller,
}
impl fmt::Display for BotSourceIdentityOneType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Caller => "CALLER",
        };
        write!(f, "{}", s)
    }
}
