pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ChartMarkerSixKind {
    #[serde(rename = "MIGRATION")]
    Migration,
}
impl fmt::Display for ChartMarkerSixKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Migration => "MIGRATION",
        };
        write!(f, "{}", s)
    }
}
