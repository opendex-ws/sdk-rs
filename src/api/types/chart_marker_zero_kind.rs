pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ChartMarkerZeroKind {
    #[serde(rename = "KOL")]
    Kol,
}
impl fmt::Display for ChartMarkerZeroKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Kol => "KOL",
        };
        write!(f, "{}", s)
    }
}
