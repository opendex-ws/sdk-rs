pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct V2DefenderConfig {
    #[serde(rename = "defenderBuyMethodIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defender_buy_method_ids: Option<Vec<String>>,
    #[serde(rename = "defenderGasMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defender_gas_multiplier: Option<i64>,
    #[serde(rename = "defenderMaxDevSellOfLiquidityPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defender_max_dev_sell_of_liquidity_percent: Option<HumanPercent>,
    #[serde(rename = "defenderSellMethodIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defender_sell_method_ids: Option<Vec<String>>,
}

impl V2DefenderConfig {
    pub fn builder() -> V2DefenderConfigBuilder {
        <V2DefenderConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2DefenderConfigBuilder {
    defender_buy_method_ids: Option<Vec<String>>,
    defender_gas_multiplier: Option<i64>,
    defender_max_dev_sell_of_liquidity_percent: Option<HumanPercent>,
    defender_sell_method_ids: Option<Vec<String>>,
}

impl V2DefenderConfigBuilder {
    pub fn defender_buy_method_ids(mut self, value: Vec<String>) -> Self {
        self.defender_buy_method_ids = Some(value);
        self
    }

    pub fn defender_gas_multiplier(mut self, value: i64) -> Self {
        self.defender_gas_multiplier = Some(value);
        self
    }

    pub fn defender_max_dev_sell_of_liquidity_percent(mut self, value: HumanPercent) -> Self {
        self.defender_max_dev_sell_of_liquidity_percent = Some(value);
        self
    }

    pub fn defender_sell_method_ids(mut self, value: Vec<String>) -> Self {
        self.defender_sell_method_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2DefenderConfig`].
    pub fn build(self) -> Result<V2DefenderConfig, BuildError> {
        Ok(V2DefenderConfig {
            defender_buy_method_ids: self.defender_buy_method_ids,
            defender_gas_multiplier: self.defender_gas_multiplier,
            defender_max_dev_sell_of_liquidity_percent: self
                .defender_max_dev_sell_of_liquidity_percent,
            defender_sell_method_ids: self.defender_sell_method_ids,
        })
    }
}
