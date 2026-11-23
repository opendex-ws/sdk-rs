pub use crate::prelude::*;

/// WebSocket subscription topic for peg-price updates. Set this value exactly to `peg-prices`; the same literal identifies the broadcast topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePegPricesCommandTopic {
    #[serde(rename = "peg-prices")]
    PegPrices,
}
impl fmt::Display for WsSubscribePegPricesCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PegPrices => "peg-prices",
        };
        write!(f, "{}", s)
    }
}
