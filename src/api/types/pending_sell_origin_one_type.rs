pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PendingSellOriginOneType {
    #[serde(rename = "TARGET")]
    Target,
}
impl fmt::Display for PendingSellOriginOneType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Target => "TARGET",
        };
        write!(f, "{}", s)
    }
}
