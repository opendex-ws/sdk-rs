pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsWalletPool {
    pub sol: String,
    pub usdc: String,
}

impl RingsWalletPool {
    pub fn builder() -> RingsWalletPoolBuilder {
        <RingsWalletPoolBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsWalletPoolBuilder {
    sol: Option<String>,
    usdc: Option<String>,
}

impl RingsWalletPoolBuilder {
    pub fn sol(mut self, value: impl Into<String>) -> Self {
        self.sol = Some(value.into());
        self
    }

    pub fn usdc(mut self, value: impl Into<String>) -> Self {
        self.usdc = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsWalletPool`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sol`](RingsWalletPoolBuilder::sol)
    /// - [`usdc`](RingsWalletPoolBuilder::usdc)
    pub fn build(self) -> Result<RingsWalletPool, BuildError> {
        Ok(RingsWalletPool {
            sol: self.sol.ok_or_else(|| BuildError::missing_field("sol"))?,
            usdc: self.usdc.ok_or_else(|| BuildError::missing_field("usdc"))?,
        })
    }
}
