pub use crate::prelude::*;

/// The viewer's own swap, rendered as a chart marker.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerUserSwap {
    /// Age in seconds at serialization time.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// Fees paid on the swap.
    pub fees: ChartMarkerUserSwapFees,
    /// The `UserSwap` id this marker came from.
    /// Not derived from a transaction hash. The engine submits several
    /// differently-priced attempts and confirms on a pre-confirmation hash that
    /// finalize then replaces, so an id built from it changed under the client
    /// and the same swap drew twice after a reload.
    pub id: String,
    /// Address of the pair the swap happened on.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Whether the swap was a buy or a sell.
    pub side: ChartMarkerUserSwapSide,
    /// Unix epoch milliseconds.
    pub timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
    /// What the swap was worth, by amount, price, and market cap.
    pub value: TradeSwapValue,
    /// Address of the wallet that made the swap.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl ChartMarkerUserSwap {
    pub fn builder() -> ChartMarkerUserSwapBuilder {
        <ChartMarkerUserSwapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerUserSwapBuilder {
    age_seconds: Option<i64>,
    fees: Option<ChartMarkerUserSwapFees>,
    id: Option<String>,
    pair_address: Option<String>,
    side: Option<ChartMarkerUserSwapSide>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
    value: Option<TradeSwapValue>,
    wallet_address: Option<Address>,
}

impl ChartMarkerUserSwapBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn fees(mut self, value: ChartMarkerUserSwapFees) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn side(mut self, value: ChartMarkerUserSwapSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    pub fn value(mut self, value: TradeSwapValue) -> Self {
        self.value = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerUserSwap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](ChartMarkerUserSwapBuilder::age_seconds)
    /// - [`fees`](ChartMarkerUserSwapBuilder::fees)
    /// - [`id`](ChartMarkerUserSwapBuilder::id)
    /// - [`pair_address`](ChartMarkerUserSwapBuilder::pair_address)
    /// - [`side`](ChartMarkerUserSwapBuilder::side)
    /// - [`timestamp`](ChartMarkerUserSwapBuilder::timestamp)
    /// - [`timestamp_str`](ChartMarkerUserSwapBuilder::timestamp_str)
    /// - [`value`](ChartMarkerUserSwapBuilder::value)
    /// - [`wallet_address`](ChartMarkerUserSwapBuilder::wallet_address)
    pub fn build(self) -> Result<ChartMarkerUserSwap, BuildError> {
        Ok(ChartMarkerUserSwap {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
