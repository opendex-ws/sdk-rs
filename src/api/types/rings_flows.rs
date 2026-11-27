pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsFlows {
    #[serde(rename = "solIn")]
    pub sol_in: String,
    #[serde(rename = "solOut")]
    pub sol_out: String,
    #[serde(rename = "usdcIn")]
    pub usdc_in: String,
    #[serde(rename = "usdcOut")]
    pub usdc_out: String,
}

impl RingsFlows {
    pub fn builder() -> RingsFlowsBuilder {
        <RingsFlowsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsFlowsBuilder {
    sol_in: Option<String>,
    sol_out: Option<String>,
    usdc_in: Option<String>,
    usdc_out: Option<String>,
}

impl RingsFlowsBuilder {
    pub fn sol_in(mut self, value: impl Into<String>) -> Self {
        self.sol_in = Some(value.into());
        self
    }

    pub fn sol_out(mut self, value: impl Into<String>) -> Self {
        self.sol_out = Some(value.into());
        self
    }

    pub fn usdc_in(mut self, value: impl Into<String>) -> Self {
        self.usdc_in = Some(value.into());
        self
    }

    pub fn usdc_out(mut self, value: impl Into<String>) -> Self {
        self.usdc_out = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsFlows`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sol_in`](RingsFlowsBuilder::sol_in)
    /// - [`sol_out`](RingsFlowsBuilder::sol_out)
    /// - [`usdc_in`](RingsFlowsBuilder::usdc_in)
    /// - [`usdc_out`](RingsFlowsBuilder::usdc_out)
    pub fn build(self) -> Result<RingsFlows, BuildError> {
        Ok(RingsFlows {
            sol_in: self.sol_in.ok_or_else(|| BuildError::missing_field("sol_in"))?,
            sol_out: self.sol_out.ok_or_else(|| BuildError::missing_field("sol_out"))?,
            usdc_in: self.usdc_in.ok_or_else(|| BuildError::missing_field("usdc_in"))?,
            usdc_out: self.usdc_out.ok_or_else(|| BuildError::missing_field("usdc_out"))?,
        })
    }
}
