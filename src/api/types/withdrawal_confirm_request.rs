pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WithdrawalConfirmRequest {
    #[serde(rename = "ownerProof")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_proof: Option<HashMap<String, serde_json::Value>>,
}

impl WithdrawalConfirmRequest {
    pub fn builder() -> WithdrawalConfirmRequestBuilder {
        <WithdrawalConfirmRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawalConfirmRequestBuilder {
    owner_proof: Option<HashMap<String, serde_json::Value>>,
}

impl WithdrawalConfirmRequestBuilder {
    pub fn owner_proof(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.owner_proof = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WithdrawalConfirmRequest`].
    pub fn build(self) -> Result<WithdrawalConfirmRequest, BuildError> {
        Ok(WithdrawalConfirmRequest {
            owner_proof: self.owner_proof,
        })
    }
}
