pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ChartMarkerOneKind {
    #[serde(rename = "DEV")]
    Dev,
}
impl fmt::Display for ChartMarkerOneKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Dev => "DEV",
        };
        write!(f, "{}", s)
    }
}
