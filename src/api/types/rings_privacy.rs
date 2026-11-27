pub use crate::prelude::*;

/// How much of the period's activity is traceable from public chain data.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsPrivacy {
    #[serde(rename = "depositedUsd")]
    pub deposited_usd: String,
    #[serde(rename = "feesSol")]
    pub fees_sol: String,
    /// Median seconds from a wallet's last deposit to its same-wallet withdrawal.
    #[serde(rename = "medianRoundTripSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub median_round_trip_seconds: Option<i64>,
    /// User transactions whose fee another wallet paid.
    #[serde(rename = "relayedTxs")]
    pub relayed_txs: i64,
    #[serde(rename = "relayedWallets")]
    pub relayed_wallets: i64,
    pub relayers: i64,
    #[serde(rename = "topRelayers")]
    pub top_relayers: Vec<RingsRelayerRow>,
    pub transfers: i64,
    #[serde(rename = "transfersToSelf")]
    pub transfers_to_self: i64,
    /// Private transfers whose receiver is a visible wallet.
    #[serde(rename = "transfersVisible")]
    pub transfers_visible: i64,
    /// User transactions (deposits, private transfers, sign-ups).
    #[serde(rename = "userTxs")]
    pub user_txs: i64,
    pub withdrawals: i64,
    /// Withdrawals matched to a deposit by amount and timing (likely links).
    #[serde(rename = "withdrawalsLinked")]
    pub withdrawals_linked: i64,
    /// Withdrawals to a wallet that deposited the same token earlier.
    #[serde(rename = "withdrawalsSameWallet")]
    pub withdrawals_same_wallet: i64,
    /// Withdrawals in either group.
    #[serde(rename = "withdrawalsTraceable")]
    pub withdrawals_traceable: i64,
    #[serde(rename = "withdrawnUsd")]
    pub withdrawn_usd: String,
}

impl RingsPrivacy {
    pub fn builder() -> RingsPrivacyBuilder {
        <RingsPrivacyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsPrivacyBuilder {
    deposited_usd: Option<String>,
    fees_sol: Option<String>,
    median_round_trip_seconds: Option<i64>,
    relayed_txs: Option<i64>,
    relayed_wallets: Option<i64>,
    relayers: Option<i64>,
    top_relayers: Option<Vec<RingsRelayerRow>>,
    transfers: Option<i64>,
    transfers_to_self: Option<i64>,
    transfers_visible: Option<i64>,
    user_txs: Option<i64>,
    withdrawals: Option<i64>,
    withdrawals_linked: Option<i64>,
    withdrawals_same_wallet: Option<i64>,
    withdrawals_traceable: Option<i64>,
    withdrawn_usd: Option<String>,
}

impl RingsPrivacyBuilder {
    pub fn deposited_usd(mut self, value: impl Into<String>) -> Self {
        self.deposited_usd = Some(value.into());
        self
    }

    pub fn fees_sol(mut self, value: impl Into<String>) -> Self {
        self.fees_sol = Some(value.into());
        self
    }

    pub fn median_round_trip_seconds(mut self, value: i64) -> Self {
        self.median_round_trip_seconds = Some(value);
        self
    }

    pub fn relayed_txs(mut self, value: i64) -> Self {
        self.relayed_txs = Some(value);
        self
    }

    pub fn relayed_wallets(mut self, value: i64) -> Self {
        self.relayed_wallets = Some(value);
        self
    }

    pub fn relayers(mut self, value: i64) -> Self {
        self.relayers = Some(value);
        self
    }

    pub fn top_relayers(mut self, value: Vec<RingsRelayerRow>) -> Self {
        self.top_relayers = Some(value);
        self
    }

    pub fn transfers(mut self, value: i64) -> Self {
        self.transfers = Some(value);
        self
    }

    pub fn transfers_to_self(mut self, value: i64) -> Self {
        self.transfers_to_self = Some(value);
        self
    }

    pub fn transfers_visible(mut self, value: i64) -> Self {
        self.transfers_visible = Some(value);
        self
    }

    pub fn user_txs(mut self, value: i64) -> Self {
        self.user_txs = Some(value);
        self
    }

    pub fn withdrawals(mut self, value: i64) -> Self {
        self.withdrawals = Some(value);
        self
    }

    pub fn withdrawals_linked(mut self, value: i64) -> Self {
        self.withdrawals_linked = Some(value);
        self
    }

    pub fn withdrawals_same_wallet(mut self, value: i64) -> Self {
        self.withdrawals_same_wallet = Some(value);
        self
    }

    pub fn withdrawals_traceable(mut self, value: i64) -> Self {
        self.withdrawals_traceable = Some(value);
        self
    }

    pub fn withdrawn_usd(mut self, value: impl Into<String>) -> Self {
        self.withdrawn_usd = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsPrivacy`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deposited_usd`](RingsPrivacyBuilder::deposited_usd)
    /// - [`fees_sol`](RingsPrivacyBuilder::fees_sol)
    /// - [`relayed_txs`](RingsPrivacyBuilder::relayed_txs)
    /// - [`relayed_wallets`](RingsPrivacyBuilder::relayed_wallets)
    /// - [`relayers`](RingsPrivacyBuilder::relayers)
    /// - [`top_relayers`](RingsPrivacyBuilder::top_relayers)
    /// - [`transfers`](RingsPrivacyBuilder::transfers)
    /// - [`transfers_to_self`](RingsPrivacyBuilder::transfers_to_self)
    /// - [`transfers_visible`](RingsPrivacyBuilder::transfers_visible)
    /// - [`user_txs`](RingsPrivacyBuilder::user_txs)
    /// - [`withdrawals`](RingsPrivacyBuilder::withdrawals)
    /// - [`withdrawals_linked`](RingsPrivacyBuilder::withdrawals_linked)
    /// - [`withdrawals_same_wallet`](RingsPrivacyBuilder::withdrawals_same_wallet)
    /// - [`withdrawals_traceable`](RingsPrivacyBuilder::withdrawals_traceable)
    /// - [`withdrawn_usd`](RingsPrivacyBuilder::withdrawn_usd)
    pub fn build(self) -> Result<RingsPrivacy, BuildError> {
        Ok(RingsPrivacy {
            deposited_usd: self.deposited_usd.ok_or_else(|| BuildError::missing_field("deposited_usd"))?,
            fees_sol: self.fees_sol.ok_or_else(|| BuildError::missing_field("fees_sol"))?,
            median_round_trip_seconds: self.median_round_trip_seconds,
            relayed_txs: self.relayed_txs.ok_or_else(|| BuildError::missing_field("relayed_txs"))?,
            relayed_wallets: self.relayed_wallets.ok_or_else(|| BuildError::missing_field("relayed_wallets"))?,
            relayers: self.relayers.ok_or_else(|| BuildError::missing_field("relayers"))?,
            top_relayers: self.top_relayers.ok_or_else(|| BuildError::missing_field("top_relayers"))?,
            transfers: self.transfers.ok_or_else(|| BuildError::missing_field("transfers"))?,
            transfers_to_self: self.transfers_to_self.ok_or_else(|| BuildError::missing_field("transfers_to_self"))?,
            transfers_visible: self.transfers_visible.ok_or_else(|| BuildError::missing_field("transfers_visible"))?,
            user_txs: self.user_txs.ok_or_else(|| BuildError::missing_field("user_txs"))?,
            withdrawals: self.withdrawals.ok_or_else(|| BuildError::missing_field("withdrawals"))?,
            withdrawals_linked: self.withdrawals_linked.ok_or_else(|| BuildError::missing_field("withdrawals_linked"))?,
            withdrawals_same_wallet: self.withdrawals_same_wallet.ok_or_else(|| BuildError::missing_field("withdrawals_same_wallet"))?,
            withdrawals_traceable: self.withdrawals_traceable.ok_or_else(|| BuildError::missing_field("withdrawals_traceable"))?,
            withdrawn_usd: self.withdrawn_usd.ok_or_else(|| BuildError::missing_field("withdrawn_usd"))?,
        })
    }
}
