pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ChartMarkerFiveKind {
    #[serde(rename = "TWEET")]
    Tweet,
}
impl fmt::Display for ChartMarkerFiveKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Tweet => "TWEET",
        };
        write!(f, "{}", s)
    }
}
