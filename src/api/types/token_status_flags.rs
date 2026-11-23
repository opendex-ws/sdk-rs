pub use crate::prelude::*;

/// Status flags derived from the market values in the enclosing token or pair response.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenStatusFlags {
    /// True when the token’s tracked current market cap and current price are both zero — the practical signature of a drained token. Computed the same way on REST and live rows; it is not a hard-coded value.
    pub rugged: bool,
}

impl TokenStatusFlags {
    pub fn builder() -> TokenStatusFlagsBuilder {
        <TokenStatusFlagsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenStatusFlagsBuilder {
    rugged: Option<bool>,
}

impl TokenStatusFlagsBuilder {
    pub fn rugged(mut self, value: bool) -> Self {
        self.rugged = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenStatusFlags`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rugged`](TokenStatusFlagsBuilder::rugged)
    pub fn build(self) -> Result<TokenStatusFlags, BuildError> {
        Ok(TokenStatusFlags {
            rugged: self
                .rugged
                .ok_or_else(|| BuildError::missing_field("rugged"))?,
        })
    }
}
