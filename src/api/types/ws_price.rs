pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsPrice {
    #[serde(default)]
    pub peg: String,
    #[serde(default)]
    pub usd: String,
}

impl WsPrice {
    pub fn builder() -> WsPriceBuilder {
        <WsPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsPriceBuilder {
    peg: Option<String>,
    usd: Option<String>,
}

impl WsPriceBuilder {
    pub fn peg(mut self, value: impl Into<String>) -> Self {
        self.peg = Some(value.into());
        self
    }

    pub fn usd(mut self, value: impl Into<String>) -> Self {
        self.usd = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsPrice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`peg`](WsPriceBuilder::peg)
    /// - [`usd`](WsPriceBuilder::usd)
    pub fn build(self) -> Result<WsPrice, BuildError> {
        Ok(WsPrice {
            peg: self.peg.ok_or_else(|| BuildError::missing_field("peg"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
