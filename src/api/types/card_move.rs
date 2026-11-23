pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CardMove {
    pub chain: String,
    #[serde(rename = "netUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub net_usd: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
    pub token: String,
}

impl CardMove {
    pub fn builder() -> CardMoveBuilder {
        <CardMoveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CardMoveBuilder {
    chain: Option<String>,
    net_usd: Option<f64>,
    rank: Option<i64>,
    token: Option<String>,
}

impl CardMoveBuilder {
    pub fn chain(mut self, value: impl Into<String>) -> Self {
        self.chain = Some(value.into());
        self
    }

    pub fn net_usd(mut self, value: f64) -> Self {
        self.net_usd = Some(value);
        self
    }

    pub fn rank(mut self, value: i64) -> Self {
        self.rank = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CardMove`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](CardMoveBuilder::chain)
    /// - [`net_usd`](CardMoveBuilder::net_usd)
    /// - [`token`](CardMoveBuilder::token)
    pub fn build(self) -> Result<CardMove, BuildError> {
        Ok(CardMove {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            net_usd: self
                .net_usd
                .ok_or_else(|| BuildError::missing_field("net_usd"))?,
            rank: self.rank,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
