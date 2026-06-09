pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerStatsResponse {
    #[serde(rename = "cashbackUsd")]
    #[serde(default)]
    pub cashback_usd: StringEncodedDecimal,
    #[serde(rename = "creatorFeeUsd")]
    #[serde(default)]
    pub creator_fee_usd: StringEncodedDecimal,
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: StringEncodedDecimal,
    #[serde(rename = "globalFees")]
    #[serde(default)]
    pub global_fees: StringEncodedDecimal,
    #[serde(rename = "mevFeeUsd")]
    #[serde(default)]
    pub mev_fee_usd: StringEncodedDecimal,
    #[serde(rename = "platformFeeUsd")]
    #[serde(default)]
    pub platform_fee_usd: StringEncodedDecimal,
    #[serde(default)]
    pub transactions: i64,
    #[serde(default)]
    pub volume: StringEncodedDecimal,
}

impl ScannerStatsResponse {
    pub fn builder() -> ScannerStatsResponseBuilder {
        <ScannerStatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerStatsResponseBuilder {
    cashback_usd: Option<StringEncodedDecimal>,
    creator_fee_usd: Option<StringEncodedDecimal>,
    gas_fee_usd: Option<StringEncodedDecimal>,
    global_fees: Option<StringEncodedDecimal>,
    mev_fee_usd: Option<StringEncodedDecimal>,
    platform_fee_usd: Option<StringEncodedDecimal>,
    transactions: Option<i64>,
    volume: Option<StringEncodedDecimal>,
}

impl ScannerStatsResponseBuilder {
    pub fn cashback_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.cashback_usd = Some(value);
        self
    }

    pub fn creator_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.creator_fee_usd = Some(value);
        self
    }

    pub fn gas_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    pub fn global_fees(mut self, value: StringEncodedDecimal) -> Self {
        self.global_fees = Some(value);
        self
    }

    pub fn mev_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.mev_fee_usd = Some(value);
        self
    }

    pub fn platform_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.platform_fee_usd = Some(value);
        self
    }

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume(mut self, value: StringEncodedDecimal) -> Self {
        self.volume = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerStatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cashback_usd`](ScannerStatsResponseBuilder::cashback_usd)
    /// - [`creator_fee_usd`](ScannerStatsResponseBuilder::creator_fee_usd)
    /// - [`gas_fee_usd`](ScannerStatsResponseBuilder::gas_fee_usd)
    /// - [`global_fees`](ScannerStatsResponseBuilder::global_fees)
    /// - [`mev_fee_usd`](ScannerStatsResponseBuilder::mev_fee_usd)
    /// - [`platform_fee_usd`](ScannerStatsResponseBuilder::platform_fee_usd)
    /// - [`transactions`](ScannerStatsResponseBuilder::transactions)
    /// - [`volume`](ScannerStatsResponseBuilder::volume)
    pub fn build(self) -> Result<ScannerStatsResponse, BuildError> {
        Ok(ScannerStatsResponse {
            cashback_usd: self
                .cashback_usd
                .ok_or_else(|| BuildError::missing_field("cashback_usd"))?,
            creator_fee_usd: self
                .creator_fee_usd
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            global_fees: self
                .global_fees
                .ok_or_else(|| BuildError::missing_field("global_fees"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
            platform_fee_usd: self
                .platform_fee_usd
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd"))?,
            transactions: self
                .transactions
                .ok_or_else(|| BuildError::missing_field("transactions"))?,
            volume: self
                .volume
                .ok_or_else(|| BuildError::missing_field("volume"))?,
        })
    }
}
