pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BotSourceIdentityTwoType {
    #[serde(rename = "TG")]
    Tg,
}
impl fmt::Display for BotSourceIdentityTwoType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Tg => "TG",
        };
        write!(f, "{}", s)
    }
}
