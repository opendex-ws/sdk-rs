pub use crate::prelude::*;

/// Source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTopTradersCommandSource {
    #[serde(rename = "topTraders")]
    TopTraders,
}
impl fmt::Display for WsUpdateSourceTopTradersCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TopTraders => "topTraders",
        };
        write!(f, "{}", s)
    }
}
