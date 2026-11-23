pub use crate::prelude::*;

/// Signed reward coupon for an affiliate or cashback withdrawal, including the recipient, reward token, amount, expiry, hash, and signature data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RewardsClaimedConfirmed {
    /// Address of the wallet that receives the reward.
    pub address: String,
    /// Reward amount in the token's smallest units. Convert it with the token's decimals.
    #[serde(with = "crate::core::number_serializers")]
    pub amount: f64,
    /// Chain the reward was claimed on.
    pub chain: RewardsClaimedConfirmedChain,
    /// 32-byte hash of the coupon body, as an array of bytes.
    #[serde(rename = "couponHash")]
    pub coupon_hash: Vec<i64>,
    /// Unix seconds after which the coupon expires.
    pub deadline: i64,
    /// Recovery ID for the signature.
    #[serde(rename = "recoveryId")]
    pub recovery_id: i64,
    /// Type of reward being claimed: `AFFILIATE` or `CASHBACK`.
    #[serde(rename = "rewardType")]
    pub reward_type: RewardsClaimedConfirmedRewardType,
    /// Coupon signature, as an array of bytes. 65 bytes on EVM, 64 on Solana.
    pub signature: Vec<i64>,
    /// Address of the token the reward is paid in. Affiliate rewards use the chain's fee-balance token, cashback its peg token.
    pub token: String,
}

impl RewardsClaimedConfirmed {
    pub fn builder() -> RewardsClaimedConfirmedBuilder {
        <RewardsClaimedConfirmedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RewardsClaimedConfirmedBuilder {
    address: Option<String>,
    amount: Option<f64>,
    chain: Option<RewardsClaimedConfirmedChain>,
    coupon_hash: Option<Vec<i64>>,
    deadline: Option<i64>,
    recovery_id: Option<i64>,
    reward_type: Option<RewardsClaimedConfirmedRewardType>,
    signature: Option<Vec<i64>>,
    token: Option<String>,
}

impl RewardsClaimedConfirmedBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn chain(mut self, value: RewardsClaimedConfirmedChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn coupon_hash(mut self, value: Vec<i64>) -> Self {
        self.coupon_hash = Some(value);
        self
    }

    pub fn deadline(mut self, value: i64) -> Self {
        self.deadline = Some(value);
        self
    }

    pub fn recovery_id(mut self, value: i64) -> Self {
        self.recovery_id = Some(value);
        self
    }

    pub fn reward_type(mut self, value: RewardsClaimedConfirmedRewardType) -> Self {
        self.reward_type = Some(value);
        self
    }

    pub fn signature(mut self, value: Vec<i64>) -> Self {
        self.signature = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RewardsClaimedConfirmed`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](RewardsClaimedConfirmedBuilder::address)
    /// - [`amount`](RewardsClaimedConfirmedBuilder::amount)
    /// - [`chain`](RewardsClaimedConfirmedBuilder::chain)
    /// - [`coupon_hash`](RewardsClaimedConfirmedBuilder::coupon_hash)
    /// - [`deadline`](RewardsClaimedConfirmedBuilder::deadline)
    /// - [`recovery_id`](RewardsClaimedConfirmedBuilder::recovery_id)
    /// - [`reward_type`](RewardsClaimedConfirmedBuilder::reward_type)
    /// - [`signature`](RewardsClaimedConfirmedBuilder::signature)
    /// - [`token`](RewardsClaimedConfirmedBuilder::token)
    pub fn build(self) -> Result<RewardsClaimedConfirmed, BuildError> {
        Ok(RewardsClaimedConfirmed {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            coupon_hash: self
                .coupon_hash
                .ok_or_else(|| BuildError::missing_field("coupon_hash"))?,
            deadline: self
                .deadline
                .ok_or_else(|| BuildError::missing_field("deadline"))?,
            recovery_id: self
                .recovery_id
                .ok_or_else(|| BuildError::missing_field("recovery_id"))?,
            reward_type: self
                .reward_type
                .ok_or_else(|| BuildError::missing_field("reward_type"))?,
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
