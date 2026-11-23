pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteResponse {
    pub amount: String,
    #[serde(rename = "amountAtomic")]
    pub amount_atomic: String,
    #[serde(rename = "destinationAddress")]
    pub destination_address: String,
    #[serde(rename = "expectedCreditAtomic")]
    pub expected_credit_atomic: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    pub fees: Vec<Fee>,
    #[serde(rename = "minimumCreditAtomic")]
    pub minimum_credit_atomic: String,
    #[serde(rename = "operationId")]
    pub operation_id: String,
    #[serde(rename = "ownerApproval")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_approval: Option<OwnerApproval>,
    #[serde(rename = "requestId")]
    pub request_id: String,
    pub submit: SubmitAction,
    pub version: i64,
    pub withdraw3: Withdraw3Action,
}

impl QuoteResponse {
    pub fn builder() -> QuoteResponseBuilder {
        <QuoteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteResponseBuilder {
    amount: Option<String>,
    amount_atomic: Option<String>,
    destination_address: Option<String>,
    expected_credit_atomic: Option<String>,
    expires_at: Option<i64>,
    fees: Option<Vec<Fee>>,
    minimum_credit_atomic: Option<String>,
    operation_id: Option<String>,
    owner_approval: Option<OwnerApproval>,
    request_id: Option<String>,
    submit: Option<SubmitAction>,
    version: Option<i64>,
    withdraw3: Option<Withdraw3Action>,
}

impl QuoteResponseBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.amount_atomic = Some(value.into());
        self
    }

    pub fn destination_address(mut self, value: impl Into<String>) -> Self {
        self.destination_address = Some(value.into());
        self
    }

    pub fn expected_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.expected_credit_atomic = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: i64) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn fees(mut self, value: Vec<Fee>) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn minimum_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.minimum_credit_atomic = Some(value.into());
        self
    }

    pub fn operation_id(mut self, value: impl Into<String>) -> Self {
        self.operation_id = Some(value.into());
        self
    }

    pub fn owner_approval(mut self, value: OwnerApproval) -> Self {
        self.owner_approval = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn submit(mut self, value: SubmitAction) -> Self {
        self.submit = Some(value);
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }

    pub fn withdraw3(mut self, value: Withdraw3Action) -> Self {
        self.withdraw3 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuoteResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](QuoteResponseBuilder::amount)
    /// - [`amount_atomic`](QuoteResponseBuilder::amount_atomic)
    /// - [`destination_address`](QuoteResponseBuilder::destination_address)
    /// - [`expected_credit_atomic`](QuoteResponseBuilder::expected_credit_atomic)
    /// - [`expires_at`](QuoteResponseBuilder::expires_at)
    /// - [`fees`](QuoteResponseBuilder::fees)
    /// - [`minimum_credit_atomic`](QuoteResponseBuilder::minimum_credit_atomic)
    /// - [`operation_id`](QuoteResponseBuilder::operation_id)
    /// - [`request_id`](QuoteResponseBuilder::request_id)
    /// - [`submit`](QuoteResponseBuilder::submit)
    /// - [`version`](QuoteResponseBuilder::version)
    /// - [`withdraw3`](QuoteResponseBuilder::withdraw3)
    pub fn build(self) -> Result<QuoteResponse, BuildError> {
        Ok(QuoteResponse {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            amount_atomic: self
                .amount_atomic
                .ok_or_else(|| BuildError::missing_field("amount_atomic"))?,
            destination_address: self
                .destination_address
                .ok_or_else(|| BuildError::missing_field("destination_address"))?,
            expected_credit_atomic: self
                .expected_credit_atomic
                .ok_or_else(|| BuildError::missing_field("expected_credit_atomic"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            minimum_credit_atomic: self
                .minimum_credit_atomic
                .ok_or_else(|| BuildError::missing_field("minimum_credit_atomic"))?,
            operation_id: self
                .operation_id
                .ok_or_else(|| BuildError::missing_field("operation_id"))?,
            owner_approval: self.owner_approval,
            request_id: self
                .request_id
                .ok_or_else(|| BuildError::missing_field("request_id"))?,
            submit: self
                .submit
                .ok_or_else(|| BuildError::missing_field("submit"))?,
            version: self
                .version
                .ok_or_else(|| BuildError::missing_field("version"))?,
            withdraw3: self
                .withdraw3
                .ok_or_else(|| BuildError::missing_field("withdraw3"))?,
        })
    }
}
