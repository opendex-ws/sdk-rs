pub use crate::prelude::*;

/// The page-source path to replace. Otherwise, the server returns an error instead of `source_updated`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTopGainersCommandSource {
    #[serde(rename = "topGainers")]
    TopGainers,
}
impl fmt::Display for WsUpdateSourceTopGainersCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TopGainers => "topGainers",
        };
        write!(f, "{}", s)
    }
}
