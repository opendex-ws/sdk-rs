pub use crate::prelude::*;

/// Pump.fun token metadata with Mayhem, agent, and holder-reward classification flags and a cashback percentage.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketPumpfun {
    /// Cashback rate the token earns.
    #[serde(rename = "cashbackPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub cashback_pct: f64,
    /// Creator-fee destinations when the token has a Pump.fun fee-sharing config.
    #[serde(rename = "feeSharing")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_sharing: Option<TokenMarketPumpfunFeeSharing>,
    /// Whether the token is a Pump.fun Agent token.
    #[serde(rename = "isAgent")]
    pub is_agent: bool,
    /// True when the token graduated from the pump.fun bonding curve to PumpSwap and was not a mayhem-mode launch. A token still on the curve is never boosted, even at 100% progress: boost describes the destination pool. Mayhem state carries across migration, so `isMayhem` and `isBoost` are never both `true`.
    #[serde(rename = "isBoost")]
    pub is_boost: bool,
    /// Whether the token is a Pump.fun holder-rewards token.
    #[serde(rename = "isHolderReward")]
    pub is_holder_reward: bool,
    /// Whether the token is a Pump.fun Mayhem token.
    #[serde(rename = "isMayhem")]
    pub is_mayhem: bool,
}

impl TokenMarketPumpfun {
    pub fn builder() -> TokenMarketPumpfunBuilder {
        <TokenMarketPumpfunBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketPumpfunBuilder {
    cashback_pct: Option<f64>,
    fee_sharing: Option<TokenMarketPumpfunFeeSharing>,
    is_agent: Option<bool>,
    is_boost: Option<bool>,
    is_holder_reward: Option<bool>,
    is_mayhem: Option<bool>,
}

impl TokenMarketPumpfunBuilder {
    pub fn cashback_pct(mut self, value: f64) -> Self {
        self.cashback_pct = Some(value);
        self
    }

    pub fn fee_sharing(mut self, value: TokenMarketPumpfunFeeSharing) -> Self {
        self.fee_sharing = Some(value);
        self
    }

    pub fn is_agent(mut self, value: bool) -> Self {
        self.is_agent = Some(value);
        self
    }

    pub fn is_boost(mut self, value: bool) -> Self {
        self.is_boost = Some(value);
        self
    }

    pub fn is_holder_reward(mut self, value: bool) -> Self {
        self.is_holder_reward = Some(value);
        self
    }

    pub fn is_mayhem(mut self, value: bool) -> Self {
        self.is_mayhem = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketPumpfun`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cashback_pct`](TokenMarketPumpfunBuilder::cashback_pct)
    /// - [`is_agent`](TokenMarketPumpfunBuilder::is_agent)
    /// - [`is_boost`](TokenMarketPumpfunBuilder::is_boost)
    /// - [`is_holder_reward`](TokenMarketPumpfunBuilder::is_holder_reward)
    /// - [`is_mayhem`](TokenMarketPumpfunBuilder::is_mayhem)
    pub fn build(self) -> Result<TokenMarketPumpfun, BuildError> {
        Ok(TokenMarketPumpfun {
            cashback_pct: self
                .cashback_pct
                .ok_or_else(|| BuildError::missing_field("cashback_pct"))?,
            fee_sharing: self.fee_sharing,
            is_agent: self
                .is_agent
                .ok_or_else(|| BuildError::missing_field("is_agent"))?,
            is_boost: self
                .is_boost
                .ok_or_else(|| BuildError::missing_field("is_boost"))?,
            is_holder_reward: self
                .is_holder_reward
                .ok_or_else(|| BuildError::missing_field("is_holder_reward"))?,
            is_mayhem: self
                .is_mayhem
                .ok_or_else(|| BuildError::missing_field("is_mayhem"))?,
        })
    }
}
