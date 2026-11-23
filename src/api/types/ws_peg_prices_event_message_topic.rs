pub use crate::prelude::*;

/// Peg-price broadcast topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsPegPricesEventMessageTopic {
    #[serde(rename = "peg-prices")]
    PegPrices,
}
impl fmt::Display for WsPegPricesEventMessageTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PegPrices => "peg-prices",
        };
        write!(f, "{}", s)
    }
}
