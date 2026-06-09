pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsTop10HoldersMessage {
    pub chain: SupportedChainName,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenDecimals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_decimals: Option<i64>,
    #[serde(rename = "top10Balance")]
    #[serde(default)]
    pub top10balance: String,
    #[serde(rename = "top10Pct")]
    #[serde(default)]
    pub top10pct: StringEncodedDecimal,
}

impl WsTop10HoldersMessage {
    pub fn builder() -> WsTop10HoldersMessageBuilder {
        <WsTop10HoldersMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTop10HoldersMessageBuilder {
    chain: Option<SupportedChainName>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    top10balance: Option<String>,
    top10pct: Option<StringEncodedDecimal>,
}

impl WsTop10HoldersMessageBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_decimals(mut self, value: i64) -> Self {
        self.token_decimals = Some(value);
        self
    }

    pub fn top10balance(mut self, value: impl Into<String>) -> Self {
        self.top10balance = Some(value.into());
        self
    }

    pub fn top10pct(mut self, value: StringEncodedDecimal) -> Self {
        self.top10pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsTop10HoldersMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](WsTop10HoldersMessageBuilder::chain)
    /// - [`token_address`](WsTop10HoldersMessageBuilder::token_address)
    /// - [`top10balance`](WsTop10HoldersMessageBuilder::top10balance)
    /// - [`top10pct`](WsTop10HoldersMessageBuilder::top10pct)
    pub fn build(self) -> Result<WsTop10HoldersMessage, BuildError> {
        Ok(WsTop10HoldersMessage {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_decimals: self.token_decimals,
            top10balance: self
                .top10balance
                .ok_or_else(|| BuildError::missing_field("top10balance"))?,
            top10pct: self
                .top10pct
                .ok_or_else(|| BuildError::missing_field("top10pct"))?,
        })
    }
}
