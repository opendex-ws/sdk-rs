pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum V2TradeUpdate {
    #[serde(rename = "swap_submitted")]
    #[non_exhaustive]
    SwapSubmitted {
        #[serde(rename = "tradeIds")]
        #[serde(default)]
        trade_ids: Vec<i64>,
    },

    #[serde(rename = "swap_confirmed")]
    #[non_exhaustive]
    SwapConfirmed {
        #[serde(rename = "amountPeg")]
        #[serde(default)]
        amount_peg: StringEncodedDecimal,
        #[serde(rename = "amountToken")]
        #[serde(default)]
        amount_token: StringEncodedDecimal,
        chain: SupportedChainName,
        #[serde(rename = "swapType")]
        swap_type: SwapType,
        #[serde(rename = "tokenAddress")]
        #[serde(default)]
        token_address: String,
        #[serde(rename = "tradeIds")]
        #[serde(default)]
        trade_ids: Vec<i64>,
        #[serde(rename = "txHash")]
        #[serde(default)]
        tx_hash: String,
        #[serde(rename = "walletAddress")]
        #[serde(default)]
        wallet_address: String,
    },

    #[serde(rename = "swap_finalized")]
    #[non_exhaustive]
    SwapFinalized {
        #[serde(rename = "tradeId")]
        #[serde(default)]
        trade_id: i64,
    },

    #[serde(rename = "swap_failed")]
    #[non_exhaustive]
    SwapFailed {
        chain: SupportedChainName,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
        #[serde(rename = "swapType")]
        swap_type: SwapType,
        #[serde(rename = "tokenAddress")]
        #[serde(default)]
        token_address: String,
        #[serde(rename = "tradeIds")]
        #[serde(default)]
        trade_ids: Vec<i64>,
        #[serde(rename = "walletAddress")]
        #[serde(default)]
        wallet_address: String,
    },

    #[serde(rename = "cancel_confirmed")]
    #[non_exhaustive]
    CancelConfirmed {
        #[serde(rename = "tradeId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        trade_id: Option<i64>,
    },

    #[serde(rename = "snipe_created")]
    #[non_exhaustive]
    SnipeCreated {
        #[serde(rename = "tradeId")]
        #[serde(default)]
        trade_id: i64,
    },

    #[serde(rename = "limit_buy_created")]
    #[non_exhaustive]
    LimitBuyCreated {
        #[serde(rename = "tradeId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        trade_id: Option<i64>,
    },

    #[serde(rename = "position_updated")]
    #[non_exhaustive]
    PositionUpdated {
        #[serde(rename = "tradeId")]
        #[serde(default)]
        trade_id: i64,
    },

    #[serde(rename = "cancel_error")]
    #[non_exhaustive]
    CancelError {
        #[serde(default)]
        message: String,
    },

    #[serde(rename = "position_update_error")]
    #[non_exhaustive]
    PositionUpdateError {
        #[serde(default)]
        message: String,
    },

    #[serde(rename = "error")]
    #[non_exhaustive]
    Error {
        #[serde(default)]
        message: String,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl V2TradeUpdate {
    pub fn swap_submitted(trade_ids: Vec<i64>) -> Self {
        Self::SwapSubmitted { trade_ids }
    }

    pub fn swap_confirmed(
        amount_peg: StringEncodedDecimal,
        amount_token: StringEncodedDecimal,
        chain: SupportedChainName,
        swap_type: SwapType,
        token_address: String,
        trade_ids: Vec<i64>,
        tx_hash: String,
        wallet_address: String,
    ) -> Self {
        Self::SwapConfirmed {
            amount_peg,
            amount_token,
            chain,
            swap_type,
            token_address,
            trade_ids,
            tx_hash,
            wallet_address,
        }
    }

    pub fn swap_finalized(trade_id: i64) -> Self {
        Self::SwapFinalized { trade_id }
    }

    pub fn swap_failed(
        chain: SupportedChainName,
        swap_type: SwapType,
        token_address: String,
        trade_ids: Vec<i64>,
        wallet_address: String,
    ) -> Self {
        Self::SwapFailed {
            chain,
            error: None,
            swap_type,
            token_address,
            trade_ids,
            wallet_address,
        }
    }

    pub fn cancel_confirmed() -> Self {
        Self::CancelConfirmed { trade_id: None }
    }

    pub fn snipe_created(trade_id: i64) -> Self {
        Self::SnipeCreated { trade_id }
    }

    pub fn limit_buy_created() -> Self {
        Self::LimitBuyCreated { trade_id: None }
    }

    pub fn position_updated(trade_id: i64) -> Self {
        Self::PositionUpdated { trade_id }
    }

    pub fn cancel_error(message: String) -> Self {
        Self::CancelError { message }
    }

    pub fn position_update_error(message: String) -> Self {
        Self::PositionUpdateError { message }
    }

    pub fn error(message: String) -> Self {
        Self::Error { message }
    }

    pub fn swap_failed_with_error(
        chain: SupportedChainName,
        error: String,
        swap_type: SwapType,
        token_address: String,
        trade_ids: Vec<i64>,
        wallet_address: String,
    ) -> Self {
        Self::SwapFailed {
            chain,
            error: Some(error),
            swap_type,
            token_address,
            trade_ids,
            wallet_address,
        }
    }

    pub fn cancel_confirmed_with_trade_id(trade_id: i64) -> Self {
        Self::CancelConfirmed {
            trade_id: Some(trade_id),
        }
    }

    pub fn limit_buy_created_with_trade_id(trade_id: i64) -> Self {
        Self::LimitBuyCreated {
            trade_id: Some(trade_id),
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
