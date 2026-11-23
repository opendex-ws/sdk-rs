pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Fee {
    #[serde(rename = "amountAtomic")]
    pub amount_atomic: String,
    pub asset: String,
    pub kind: String,
}

impl Fee {
    pub fn builder() -> FeeBuilder {
        <FeeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FeeBuilder {
    amount_atomic: Option<String>,
    asset: Option<String>,
    kind: Option<String>,
}

impl FeeBuilder {
    pub fn amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.amount_atomic = Some(value.into());
        self
    }

    pub fn asset(mut self, value: impl Into<String>) -> Self {
        self.asset = Some(value.into());
        self
    }

    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Fee`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_atomic`](FeeBuilder::amount_atomic)
    /// - [`asset`](FeeBuilder::asset)
    /// - [`kind`](FeeBuilder::kind)
    pub fn build(self) -> Result<Fee, BuildError> {
        Ok(Fee {
            amount_atomic: self
                .amount_atomic
                .ok_or_else(|| BuildError::missing_field("amount_atomic"))?,
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
