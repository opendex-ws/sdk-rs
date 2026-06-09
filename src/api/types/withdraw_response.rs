pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WithdrawResponse {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub amount: StringEncodedDecimal,
    #[serde(rename = "couponHash")]
    #[serde(default)]
    pub coupon_hash: Vec<i64>,
    #[serde(default)]
    pub deadline: i64,
    #[serde(rename = "recoveryId")]
    #[serde(default)]
    pub recovery_id: i64,
    #[serde(default)]
    pub signature: Vec<i64>,
    #[serde(default)]
    pub token: Address,
}

impl WithdrawResponse {
    pub fn builder() -> WithdrawResponseBuilder {
        <WithdrawResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawResponseBuilder {
    address: Option<Address>,
    amount: Option<StringEncodedDecimal>,
    coupon_hash: Option<Vec<i64>>,
    deadline: Option<i64>,
    recovery_id: Option<i64>,
    signature: Option<Vec<i64>>,
    token: Option<Address>,
}

impl WithdrawResponseBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn amount(mut self, value: StringEncodedDecimal) -> Self {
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

    /// Consumes the builder and constructs a [`WithdrawResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WithdrawResponseBuilder::address)
    /// - [`amount`](WithdrawResponseBuilder::amount)
    /// - [`coupon_hash`](WithdrawResponseBuilder::coupon_hash)
    /// - [`deadline`](WithdrawResponseBuilder::deadline)
    /// - [`recovery_id`](WithdrawResponseBuilder::recovery_id)
    /// - [`signature`](WithdrawResponseBuilder::signature)
    /// - [`token`](WithdrawResponseBuilder::token)
    pub fn build(self) -> Result<WithdrawResponse, BuildError> {
        Ok(WithdrawResponse {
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
