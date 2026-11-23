pub use crate::prelude::*;

/// A conditional-token operation on the deposit wallet.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketPositionRequest {
    /// Read when `amountAtomic` is absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Atomic amount (integer string or number). Required for merge, split, and convert.
    /// A `v2` merge accepts `"max"`: the smaller of the wallet's two outcome balances.
    /// A `v2` redeem without an amount redeems every outcome balance of the wallet.
    #[serde(rename = "amountAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_atomic: Option<String>,
    /// Market condition ID (bytes32). Required for redeem, merge, and split,
    /// and for a `v2` convert. A `v2` condition ID ends with a zero byte.
    #[serde(rename = "conditionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition_id: Option<String>,
    /// Must be the user's deposit wallet.
    #[serde(rename = "depositWallet")]
    pub deposit_wallet: String,
    /// Outcomes to convert, as a bit set. Required for a `v1` convert.
    #[serde(rename = "indexSet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_set: Option<i64>,
    /// Negative-risk market ID (bytes32). Required for a `v1` convert.
    #[serde(rename = "marketId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_id: Option<String>,
    /// Use the negative-risk adapter. Default `false`.
    #[serde(rename = "negRisk")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neg_risk: Option<bool>,
    /// `v2` redeem only: redeem only this outcome (`0` YES, `1` NO). With an
    /// amount, redeem that amount; without one, the wallet's balance.
    #[serde(rename = "outcomeIndex")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<PolymarketPositionVersion>,
}

impl PolymarketPositionRequest {
    pub fn builder() -> PolymarketPositionRequestBuilder {
        <PolymarketPositionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPositionRequestBuilder {
    amount: Option<String>,
    amount_atomic: Option<String>,
    condition_id: Option<String>,
    deposit_wallet: Option<String>,
    index_set: Option<i64>,
    market_id: Option<String>,
    neg_risk: Option<bool>,
    outcome_index: Option<i64>,
    version: Option<PolymarketPositionVersion>,
}

impl PolymarketPositionRequestBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.amount_atomic = Some(value.into());
        self
    }

    pub fn condition_id(mut self, value: impl Into<String>) -> Self {
        self.condition_id = Some(value.into());
        self
    }

    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn index_set(mut self, value: i64) -> Self {
        self.index_set = Some(value);
        self
    }

    pub fn market_id(mut self, value: impl Into<String>) -> Self {
        self.market_id = Some(value.into());
        self
    }

    pub fn neg_risk(mut self, value: bool) -> Self {
        self.neg_risk = Some(value);
        self
    }

    pub fn outcome_index(mut self, value: i64) -> Self {
        self.outcome_index = Some(value);
        self
    }

    pub fn version(mut self, value: PolymarketPositionVersion) -> Self {
        self.version = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPositionRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deposit_wallet`](PolymarketPositionRequestBuilder::deposit_wallet)
    pub fn build(self) -> Result<PolymarketPositionRequest, BuildError> {
        Ok(PolymarketPositionRequest {
            amount: self.amount,
            amount_atomic: self.amount_atomic,
            condition_id: self.condition_id,
            deposit_wallet: self
                .deposit_wallet
                .ok_or_else(|| BuildError::missing_field("deposit_wallet"))?,
            index_set: self.index_set,
            market_id: self.market_id,
            neg_risk: self.neg_risk,
            outcome_index: self.outcome_index,
            version: self.version,
        })
    }
}
