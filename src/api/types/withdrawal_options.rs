pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WithdrawalOptions {
    pub chains: Vec<WithdrawalChain>,
}

impl WithdrawalOptions {
    pub fn builder() -> WithdrawalOptionsBuilder {
        <WithdrawalOptionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawalOptionsBuilder {
    chains: Option<Vec<WithdrawalChain>>,
}

impl WithdrawalOptionsBuilder {
    pub fn chains(mut self, value: Vec<WithdrawalChain>) -> Self {
        self.chains = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WithdrawalOptions`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chains`](WithdrawalOptionsBuilder::chains)
    pub fn build(self) -> Result<WithdrawalOptions, BuildError> {
        Ok(WithdrawalOptions {
            chains: self
                .chains
                .ok_or_else(|| BuildError::missing_field("chains"))?,
        })
    }
}
