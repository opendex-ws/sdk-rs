pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PendingSellOriginTypeType {
    #[serde(rename = "UNLINKED")]
    Unlinked,
}
impl fmt::Display for PendingSellOriginTypeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Unlinked => "UNLINKED",
        };
        write!(f, "{}", s)
    }
}
