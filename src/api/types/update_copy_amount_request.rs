pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateCopyAmountRequest {
    pub amount: V2CopyTradeAmountType,
}

impl UpdateCopyAmountRequest {
    pub fn builder() -> UpdateCopyAmountRequestBuilder {
        <UpdateCopyAmountRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCopyAmountRequestBuilder {
    amount: Option<V2CopyTradeAmountType>,
}

impl UpdateCopyAmountRequestBuilder {
    pub fn amount(mut self, value: V2CopyTradeAmountType) -> Self {
        self.amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCopyAmountRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](UpdateCopyAmountRequestBuilder::amount)
    pub fn build(self) -> Result<UpdateCopyAmountRequest, BuildError> {
        Ok(UpdateCopyAmountRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
