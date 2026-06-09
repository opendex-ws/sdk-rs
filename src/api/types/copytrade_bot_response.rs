pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CopytradeBotResponse {
    pub amount: V2CopyTradeAmountType,
    pub chain: SupportedChainName,
    #[serde(rename = "copyWallet")]
    #[serde(default)]
    pub copy_wallet: CopyWalletInfo,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
    pub position: PositionResponse,
    /// Number of open positions created by this bot.
    #[serde(rename = "positionCount")]
    #[serde(default)]
    pub position_count: i64,
    /// Total USD value of open positions (4 dp).
    #[serde(rename = "positionValueUsd")]
    #[serde(default)]
    pub position_value_usd: StringEncodedDecimal,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
}

impl CopytradeBotResponse {
    pub fn builder() -> CopytradeBotResponseBuilder {
        <CopytradeBotResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CopytradeBotResponseBuilder {
    amount: Option<V2CopyTradeAmountType>,
    chain: Option<SupportedChainName>,
    copy_wallet: Option<CopyWalletInfo>,
    created_at: Option<DateTime<FixedOffset>>,
    id: Option<String>,
    is_active: Option<bool>,
    position: Option<PositionResponse>,
    position_count: Option<i64>,
    position_value_usd: Option<StringEncodedDecimal>,
    wallet_address: Option<Address>,
}

impl CopytradeBotResponseBuilder {
    pub fn amount(mut self, value: V2CopyTradeAmountType) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn copy_wallet(mut self, value: CopyWalletInfo) -> Self {
        self.copy_wallet = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn position(mut self, value: PositionResponse) -> Self {
        self.position = Some(value);
        self
    }

    pub fn position_count(mut self, value: i64) -> Self {
        self.position_count = Some(value);
        self
    }

    pub fn position_value_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.position_value_usd = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CopytradeBotResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](CopytradeBotResponseBuilder::amount)
    /// - [`chain`](CopytradeBotResponseBuilder::chain)
    /// - [`copy_wallet`](CopytradeBotResponseBuilder::copy_wallet)
    /// - [`created_at`](CopytradeBotResponseBuilder::created_at)
    /// - [`id`](CopytradeBotResponseBuilder::id)
    /// - [`is_active`](CopytradeBotResponseBuilder::is_active)
    /// - [`position`](CopytradeBotResponseBuilder::position)
    /// - [`position_count`](CopytradeBotResponseBuilder::position_count)
    /// - [`position_value_usd`](CopytradeBotResponseBuilder::position_value_usd)
    /// - [`wallet_address`](CopytradeBotResponseBuilder::wallet_address)
    pub fn build(self) -> Result<CopytradeBotResponse, BuildError> {
        Ok(CopytradeBotResponse {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            copy_wallet: self
                .copy_wallet
                .ok_or_else(|| BuildError::missing_field("copy_wallet"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
            position: self
                .position
                .ok_or_else(|| BuildError::missing_field("position"))?,
            position_count: self
                .position_count
                .ok_or_else(|| BuildError::missing_field("position_count"))?,
            position_value_usd: self
                .position_value_usd
                .ok_or_else(|| BuildError::missing_field("position_value_usd"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
