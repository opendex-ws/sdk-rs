pub use crate::prelude::*;

/// Estimated network cost of a claim.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EstimatedGasCost {
    /// Smallest-unit amount.
    pub atomic: String,
    /// Human-readable amount.
    pub display: String,
    /// Symbol of the token that pays the cost.
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
}

impl EstimatedGasCost {
    pub fn builder() -> EstimatedGasCostBuilder {
        <EstimatedGasCostBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimatedGasCostBuilder {
    atomic: Option<String>,
    display: Option<String>,
    token_symbol: Option<String>,
}

impl EstimatedGasCostBuilder {
    pub fn atomic(mut self, value: impl Into<String>) -> Self {
        self.atomic = Some(value.into());
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EstimatedGasCost`].
    /// This method will fail if any of the following fields are not set:
    /// - [`atomic`](EstimatedGasCostBuilder::atomic)
    /// - [`display`](EstimatedGasCostBuilder::display)
    /// - [`token_symbol`](EstimatedGasCostBuilder::token_symbol)
    pub fn build(self) -> Result<EstimatedGasCost, BuildError> {
        Ok(EstimatedGasCost {
            atomic: self
                .atomic
                .ok_or_else(|| BuildError::missing_field("atomic"))?,
            display: self
                .display
                .ok_or_else(|| BuildError::missing_field("display"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
        })
    }
}
