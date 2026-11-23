pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsWalletBalance {
    pub decimals: i64,
    pub deposited: String,
    pub exact: bool,
    #[serde(rename = "lowerBound")]
    pub lower_bound: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    #[serde(rename = "upperBound")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper_bound: Option<String>,
    pub withdrawn: String,
}

impl RingsWalletBalance {
    pub fn builder() -> RingsWalletBalanceBuilder {
        <RingsWalletBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsWalletBalanceBuilder {
    decimals: Option<i64>,
    deposited: Option<String>,
    exact: Option<bool>,
    lower_bound: Option<String>,
    mint: Option<String>,
    upper_bound: Option<String>,
    withdrawn: Option<String>,
}

impl RingsWalletBalanceBuilder {
    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn deposited(mut self, value: impl Into<String>) -> Self {
        self.deposited = Some(value.into());
        self
    }

    pub fn exact(mut self, value: bool) -> Self {
        self.exact = Some(value);
        self
    }

    pub fn lower_bound(mut self, value: impl Into<String>) -> Self {
        self.lower_bound = Some(value.into());
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn upper_bound(mut self, value: impl Into<String>) -> Self {
        self.upper_bound = Some(value.into());
        self
    }

    pub fn withdrawn(mut self, value: impl Into<String>) -> Self {
        self.withdrawn = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsWalletBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`decimals`](RingsWalletBalanceBuilder::decimals)
    /// - [`deposited`](RingsWalletBalanceBuilder::deposited)
    /// - [`exact`](RingsWalletBalanceBuilder::exact)
    /// - [`lower_bound`](RingsWalletBalanceBuilder::lower_bound)
    /// - [`withdrawn`](RingsWalletBalanceBuilder::withdrawn)
    pub fn build(self) -> Result<RingsWalletBalance, BuildError> {
        Ok(RingsWalletBalance {
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            deposited: self
                .deposited
                .ok_or_else(|| BuildError::missing_field("deposited"))?,
            exact: self
                .exact
                .ok_or_else(|| BuildError::missing_field("exact"))?,
            lower_bound: self
                .lower_bound
                .ok_or_else(|| BuildError::missing_field("lower_bound"))?,
            mint: self.mint,
            upper_bound: self.upper_bound,
            withdrawn: self
                .withdrawn
                .ok_or_else(|| BuildError::missing_field("withdrawn"))?,
        })
    }
}
