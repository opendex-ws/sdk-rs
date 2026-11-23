pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ChartMarkerTwoKind {
    #[serde(rename = "USER_SWAP")]
    UserSwap,
}
impl fmt::Display for ChartMarkerTwoKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserSwap => "USER_SWAP",
        };
        write!(f, "{}", s)
    }
}
