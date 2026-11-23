pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BotSourceIdentityThreeType {
    #[serde(rename = "LIST")]
    List,
}
impl fmt::Display for BotSourceIdentityThreeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::List => "LIST",
        };
        write!(f, "{}", s)
    }
}
