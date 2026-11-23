pub use crate::prelude::*;

/// Per-chain bot settings for an authorized wallet slot, including buy and trade settings and optional source-based buy and sell rules for WALLET sources.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BotChainConfigRequest {
    /// Buy sizing and entry strategy. Non-wallet bots must set `amount`; wallet bots need exactly one of `amount` and `sourceStrategy.buy`.
    pub buy: BotBuyCoreRequest,
    /// How the bot sizes its trades from the source wallet's own trades. Wallet-source bots only, and it cannot be empty.
    #[serde(rename = "sourceStrategy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_strategy: Option<BotSourceStrategy>,
    /// Gas, slippage, anti-MEV, and sell target settings for this chain.
    pub trade: TradeSettings,
    /// Trading slot the bot executes from. It must be a slot the authenticated user is authorized for.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl BotChainConfigRequest {
    pub fn builder() -> BotChainConfigRequestBuilder {
        <BotChainConfigRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotChainConfigRequestBuilder {
    buy: Option<BotBuyCoreRequest>,
    source_strategy: Option<BotSourceStrategy>,
    trade: Option<TradeSettings>,
    wallet_address: Option<Address>,
}

impl BotChainConfigRequestBuilder {
    pub fn buy(mut self, value: BotBuyCoreRequest) -> Self {
        self.buy = Some(value);
        self
    }

    pub fn source_strategy(mut self, value: BotSourceStrategy) -> Self {
        self.source_strategy = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeSettings) -> Self {
        self.trade = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotChainConfigRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy`](BotChainConfigRequestBuilder::buy)
    /// - [`trade`](BotChainConfigRequestBuilder::trade)
    /// - [`wallet_address`](BotChainConfigRequestBuilder::wallet_address)
    pub fn build(self) -> Result<BotChainConfigRequest, BuildError> {
        Ok(BotChainConfigRequest {
            buy: self.buy.ok_or_else(|| BuildError::missing_field("buy"))?,
            source_strategy: self.source_strategy,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
