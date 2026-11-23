pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OwnerApproval {
    pub message: String,
    pub ts: i64,
    #[serde(rename = "validUntil")]
    pub valid_until: i64,
}

impl OwnerApproval {
    pub fn builder() -> OwnerApprovalBuilder {
        <OwnerApprovalBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OwnerApprovalBuilder {
    message: Option<String>,
    ts: Option<i64>,
    valid_until: Option<i64>,
}

impl OwnerApprovalBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn ts(mut self, value: i64) -> Self {
        self.ts = Some(value);
        self
    }

    pub fn valid_until(mut self, value: i64) -> Self {
        self.valid_until = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OwnerApproval`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](OwnerApprovalBuilder::message)
    /// - [`ts`](OwnerApprovalBuilder::ts)
    /// - [`valid_until`](OwnerApprovalBuilder::valid_until)
    pub fn build(self) -> Result<OwnerApproval, BuildError> {
        Ok(OwnerApproval {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            ts: self.ts.ok_or_else(|| BuildError::missing_field("ts"))?,
            valid_until: self
                .valid_until
                .ok_or_else(|| BuildError::missing_field("valid_until"))?,
        })
    }
}
