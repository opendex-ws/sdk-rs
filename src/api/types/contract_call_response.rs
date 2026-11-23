pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ContractCallResponse {
    pub signature: String,
    pub status: WalletWithdrawConfirmStatus,
}

impl ContractCallResponse {
    pub fn builder() -> ContractCallResponseBuilder {
        <ContractCallResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContractCallResponseBuilder {
    signature: Option<String>,
    status: Option<WalletWithdrawConfirmStatus>,
}

impl ContractCallResponseBuilder {
    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn status(mut self, value: WalletWithdrawConfirmStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ContractCallResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`signature`](ContractCallResponseBuilder::signature)
    /// - [`status`](ContractCallResponseBuilder::status)
    pub fn build(self) -> Result<ContractCallResponse, BuildError> {
        Ok(ContractCallResponse {
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
