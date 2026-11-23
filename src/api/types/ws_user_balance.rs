pub use crate::prelude::*;

/// WebSocket user-balance message containing the current wallet snapshot and a single-wallet balance update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserBalance {
    /// The balance change that triggered this message.
    #[serde(rename = "balanceUpdate")]
    pub balance_update: UserWalletBalanceUpdate,
    /// Full wallet projection after this update.
    pub wallets: UserWalletsResponse,
}

impl WsUserBalance {
    pub fn builder() -> WsUserBalanceBuilder {
        <WsUserBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserBalanceBuilder {
    balance_update: Option<UserWalletBalanceUpdate>,
    wallets: Option<UserWalletsResponse>,
}

impl WsUserBalanceBuilder {
    pub fn balance_update(mut self, value: UserWalletBalanceUpdate) -> Self {
        self.balance_update = Some(value);
        self
    }

    pub fn wallets(mut self, value: UserWalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUserBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance_update`](WsUserBalanceBuilder::balance_update)
    /// - [`wallets`](WsUserBalanceBuilder::wallets)
    pub fn build(self) -> Result<WsUserBalance, BuildError> {
        Ok(WsUserBalance {
            balance_update: self
                .balance_update
                .ok_or_else(|| BuildError::missing_field("balance_update"))?,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
