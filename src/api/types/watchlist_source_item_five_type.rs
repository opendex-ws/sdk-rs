pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceItemFiveType {
    #[serde(rename = "THESIS")]
    Thesis,
}
impl fmt::Display for WatchlistSourceItemFiveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Thesis => "THESIS",
        };
        write!(f, "{}", s)
    }
}
