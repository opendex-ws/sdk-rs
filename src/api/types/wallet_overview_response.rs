pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletOverviewResponse {
    #[serde(rename = "buyTransactions")]
    #[serde(default)]
    pub buy_transactions: i64,
    pub chain: SupportedChainName,
    #[serde(default)]
    pub pnl: StringEncodedDecimal,
    #[serde(rename = "sellTransactions")]
    #[serde(default)]
    pub sell_transactions: i64,
    #[serde(rename = "totalCost")]
    #[serde(default)]
    pub total_cost: StringEncodedDecimal,
    #[serde(rename = "totalFees")]
    #[serde(default)]
    pub total_fees: StringEncodedDecimal,
    #[serde(rename = "uniqueTokensBought")]
    #[serde(default)]
    pub unique_tokens_bought: i64,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
    #[serde(rename = "walletBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_balance: Option<StringEncodedDecimal>,
    #[serde(rename = "winRate")]
    #[serde(default)]
    pub win_rate: StringEncodedDecimal,
}

impl WalletOverviewResponse {
    pub fn builder() -> WalletOverviewResponseBuilder {
        <WalletOverviewResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletOverviewResponseBuilder {
    buy_transactions: Option<i64>,
    chain: Option<SupportedChainName>,
    pnl: Option<StringEncodedDecimal>,
    sell_transactions: Option<i64>,
    total_cost: Option<StringEncodedDecimal>,
    total_fees: Option<StringEncodedDecimal>,
    unique_tokens_bought: Option<i64>,
    wallet_address: Option<Address>,
    wallet_balance: Option<StringEncodedDecimal>,
    win_rate: Option<StringEncodedDecimal>,
}

impl WalletOverviewResponseBuilder {
    pub fn buy_transactions(mut self, value: i64) -> Self {
        self.buy_transactions = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn pnl(mut self, value: StringEncodedDecimal) -> Self {
        self.pnl = Some(value);
        self
    }

    pub fn sell_transactions(mut self, value: i64) -> Self {
        self.sell_transactions = Some(value);
        self
    }

    pub fn total_cost(mut self, value: StringEncodedDecimal) -> Self {
        self.total_cost = Some(value);
        self
    }

    pub fn total_fees(mut self, value: StringEncodedDecimal) -> Self {
        self.total_fees = Some(value);
        self
    }

    pub fn unique_tokens_bought(mut self, value: i64) -> Self {
        self.unique_tokens_bought = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    pub fn wallet_balance(mut self, value: StringEncodedDecimal) -> Self {
        self.wallet_balance = Some(value);
        self
    }

    pub fn win_rate(mut self, value: StringEncodedDecimal) -> Self {
        self.win_rate = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletOverviewResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_transactions`](WalletOverviewResponseBuilder::buy_transactions)
    /// - [`chain`](WalletOverviewResponseBuilder::chain)
    /// - [`pnl`](WalletOverviewResponseBuilder::pnl)
    /// - [`sell_transactions`](WalletOverviewResponseBuilder::sell_transactions)
    /// - [`total_cost`](WalletOverviewResponseBuilder::total_cost)
    /// - [`total_fees`](WalletOverviewResponseBuilder::total_fees)
    /// - [`unique_tokens_bought`](WalletOverviewResponseBuilder::unique_tokens_bought)
    /// - [`wallet_address`](WalletOverviewResponseBuilder::wallet_address)
    /// - [`win_rate`](WalletOverviewResponseBuilder::win_rate)
    pub fn build(self) -> Result<WalletOverviewResponse, BuildError> {
        Ok(WalletOverviewResponse {
            buy_transactions: self
                .buy_transactions
                .ok_or_else(|| BuildError::missing_field("buy_transactions"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            pnl: self.pnl.ok_or_else(|| BuildError::missing_field("pnl"))?,
            sell_transactions: self
                .sell_transactions
                .ok_or_else(|| BuildError::missing_field("sell_transactions"))?,
            total_cost: self
                .total_cost
                .ok_or_else(|| BuildError::missing_field("total_cost"))?,
            total_fees: self
                .total_fees
                .ok_or_else(|| BuildError::missing_field("total_fees"))?,
            unique_tokens_bought: self
                .unique_tokens_bought
                .ok_or_else(|| BuildError::missing_field("unique_tokens_bought"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
            wallet_balance: self.wallet_balance,
            win_rate: self
                .win_rate
                .ok_or_else(|| BuildError::missing_field("win_rate"))?,
        })
    }
}
