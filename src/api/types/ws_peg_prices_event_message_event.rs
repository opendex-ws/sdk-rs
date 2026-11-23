pub use crate::prelude::*;

/// Event type. Always `PEG_PRICES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsPegPricesEventMessageEvent {
    #[serde(rename = "PEG_PRICES")]
    PegPrices,
}
impl fmt::Display for WsPegPricesEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PegPrices => "PEG_PRICES",
        };
        write!(f, "{}", s)
    }
}
