pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsCopyTradeTokenCallSenderMeta {
    #[serde(default)]
    pub amount: StringEncodedDecimal,
    #[serde(rename = "amountUsd")]
    #[serde(default)]
    pub amount_usd: StringEncodedDecimal,
    #[serde(rename = "copiedWalletAddress")]
    #[serde(default)]
    pub copied_wallet_address: Address,
    #[serde(rename = "copyWalletListId")]
    #[serde(default)]
    pub copy_wallet_list_id: String,
    #[serde(rename = "swapType")]
    pub swap_type: SwapType,
    #[serde(rename = "tokenAmount")]
    #[serde(default)]
    pub token_amount: StringEncodedDecimal,
    #[serde(rename = "walletName")]
    #[serde(default)]
    pub wallet_name: String,
}

impl WsCopyTradeTokenCallSenderMeta {
    pub fn builder() -> WsCopyTradeTokenCallSenderMetaBuilder {
        <WsCopyTradeTokenCallSenderMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsCopyTradeTokenCallSenderMetaBuilder {
    amount: Option<StringEncodedDecimal>,
    amount_usd: Option<StringEncodedDecimal>,
    copied_wallet_address: Option<Address>,
    copy_wallet_list_id: Option<String>,
    swap_type: Option<SwapType>,
    token_amount: Option<StringEncodedDecimal>,
    wallet_name: Option<String>,
}

impl WsCopyTradeTokenCallSenderMetaBuilder {
    pub fn amount(mut self, value: StringEncodedDecimal) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn amount_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_usd = Some(value);
        self
    }

    pub fn copied_wallet_address(mut self, value: Address) -> Self {
        self.copied_wallet_address = Some(value);
        self
    }

    pub fn copy_wallet_list_id(mut self, value: impl Into<String>) -> Self {
        self.copy_wallet_list_id = Some(value.into());
        self
    }

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    pub fn token_amount(mut self, value: StringEncodedDecimal) -> Self {
        self.token_amount = Some(value);
        self
    }

    pub fn wallet_name(mut self, value: impl Into<String>) -> Self {
        self.wallet_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsCopyTradeTokenCallSenderMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](WsCopyTradeTokenCallSenderMetaBuilder::amount)
    /// - [`amount_usd`](WsCopyTradeTokenCallSenderMetaBuilder::amount_usd)
    /// - [`copied_wallet_address`](WsCopyTradeTokenCallSenderMetaBuilder::copied_wallet_address)
    /// - [`copy_wallet_list_id`](WsCopyTradeTokenCallSenderMetaBuilder::copy_wallet_list_id)
    /// - [`swap_type`](WsCopyTradeTokenCallSenderMetaBuilder::swap_type)
    /// - [`token_amount`](WsCopyTradeTokenCallSenderMetaBuilder::token_amount)
    /// - [`wallet_name`](WsCopyTradeTokenCallSenderMetaBuilder::wallet_name)
    pub fn build(self) -> Result<WsCopyTradeTokenCallSenderMeta, BuildError> {
        Ok(WsCopyTradeTokenCallSenderMeta {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            copied_wallet_address: self
                .copied_wallet_address
                .ok_or_else(|| BuildError::missing_field("copied_wallet_address"))?,
            copy_wallet_list_id: self
                .copy_wallet_list_id
                .ok_or_else(|| BuildError::missing_field("copy_wallet_list_id"))?,
            swap_type: self
                .swap_type
                .ok_or_else(|| BuildError::missing_field("swap_type"))?,
            token_amount: self
                .token_amount
                .ok_or_else(|| BuildError::missing_field("token_amount"))?,
            wallet_name: self
                .wallet_name
                .ok_or_else(|| BuildError::missing_field("wallet_name"))?,
        })
    }
}
