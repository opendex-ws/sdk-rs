pub use crate::prelude::*;

/// Signed withdrawal coupon data for a withdrawal redeemed separately on-chain.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct V2WithdrawResponse {
    /// Address of the wallet that receives the withdrawal.
    pub address: Address,
    /// Withdrawal amount in the token's smallest units. Convert it with the token's decimals.
    pub amount: DecimalNumber,
    /// 32-byte hash of the coupon body, as an array of bytes.
    #[serde(rename = "couponHash")]
    pub coupon_hash: Vec<i64>,
    /// Unix seconds after which the coupon expires.
    pub deadline: i64,
    /// Recovery ID for the signature. `0` can also mean a reused coupon stored none.
    #[serde(rename = "recoveryId")]
    pub recovery_id: i64,
    /// Signature authorizing the withdrawal, as an array of bytes. 65 bytes on EVM, 64 on Solana.
    pub signature: Vec<i64>,
    /// Address of the token the coupon authorizes transferring.
    pub token: Address,
}

impl V2WithdrawResponse {
    pub fn builder() -> V2WithdrawResponseBuilder {
        <V2WithdrawResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2WithdrawResponseBuilder {
    address: Option<Address>,
    amount: Option<DecimalNumber>,
    coupon_hash: Option<Vec<i64>>,
    deadline: Option<i64>,
    recovery_id: Option<i64>,
    signature: Option<Vec<i64>>,
    token: Option<Address>,
}

impl V2WithdrawResponseBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn amount(mut self, value: DecimalNumber) -> Self {
        self.amount = Some(value);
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

    pub fn signature(mut self, value: Vec<i64>) -> Self {
        self.signature = Some(value);
        self
    }

    pub fn token(mut self, value: Address) -> Self {
        self.token = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2WithdrawResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](V2WithdrawResponseBuilder::address)
    /// - [`amount`](V2WithdrawResponseBuilder::amount)
    /// - [`coupon_hash`](V2WithdrawResponseBuilder::coupon_hash)
    /// - [`deadline`](V2WithdrawResponseBuilder::deadline)
    /// - [`recovery_id`](V2WithdrawResponseBuilder::recovery_id)
    /// - [`signature`](V2WithdrawResponseBuilder::signature)
    /// - [`token`](V2WithdrawResponseBuilder::token)
    pub fn build(self) -> Result<V2WithdrawResponse, BuildError> {
        Ok(V2WithdrawResponse {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            coupon_hash: self
                .coupon_hash
                .ok_or_else(|| BuildError::missing_field("coupon_hash"))?,
            deadline: self
                .deadline
                .ok_or_else(|| BuildError::missing_field("deadline"))?,
            recovery_id: self
                .recovery_id
                .ok_or_else(|| BuildError::missing_field("recovery_id"))?,
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
