pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum MarketplaceConflictCode {
    #[serde(rename = "BOT_ALREADY_EXISTS")]
    BotAlreadyExists,
}
impl fmt::Display for MarketplaceConflictCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotAlreadyExists => "BOT_ALREADY_EXISTS",
        };
        write!(f, "{}", s)
    }
}
