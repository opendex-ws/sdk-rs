pub use crate::prelude::*;

/// Always `PEG_PRICES`; identifies this frame as a native-token price update on the v2 WebSocket.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastPegPricesEventEvent {
    #[serde(rename = "PEG_PRICES")]
    PegPrices,
}
impl fmt::Display for WsBroadcastPegPricesEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PegPrices => "PEG_PRICES",
        };
        write!(f, "{}", s)
    }
}
