pub use crate::prelude::*;

/// WebSocket topic for native-token price updates. Always `peg-prices`; use this literal when subscribing and to identify incoming `PEG_PRICES` broadcast frames, which carry the native-price response payload.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastPegPricesEventTopic {
    #[serde(rename = "peg-prices")]
    PegPrices,
}
impl fmt::Display for WsBroadcastPegPricesEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PegPrices => "peg-prices",
        };
        write!(f, "{}", s)
    }
}
