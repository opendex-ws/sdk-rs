pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Top50TradersSerde {
    #[serde(default)]
    pub chain: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub traders: Vec<TraderSerde>,
}

impl Top50TradersSerde {
    pub fn builder() -> Top50TradersSerdeBuilder {
        <Top50TradersSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Top50TradersSerdeBuilder {
    chain: Option<String>,
    token: Option<String>,
    traders: Option<Vec<TraderSerde>>,
}

impl Top50TradersSerdeBuilder {
    pub fn chain(mut self, value: impl Into<String>) -> Self {
        self.chain = Some(value.into());
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn traders(mut self, value: Vec<TraderSerde>) -> Self {
        self.traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Top50TradersSerde`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](Top50TradersSerdeBuilder::chain)
    /// - [`token`](Top50TradersSerdeBuilder::token)
    /// - [`traders`](Top50TradersSerdeBuilder::traders)
    pub fn build(self) -> Result<Top50TradersSerde, BuildError> {
        Ok(Top50TradersSerde {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            traders: self
                .traders
                .ok_or_else(|| BuildError::missing_field("traders"))?,
        })
    }
}
