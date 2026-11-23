pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TraderCard {
    #[serde(rename = "generatedAtMs")]
    pub generated_at_ms: i64,
    pub handle: String,
    /// Deployer lookup is not indexed on `Pair`. Absent, not zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launched: Option<i64>,
    pub source: String,
    pub stale: bool,
    #[serde(rename = "topMoves")]
    pub top_moves: Vec<CardMove>,
    /// Distinct tokens those wallets bought or sold in the cube window.
    pub traded: i64,
    pub wallets: Vec<CardWallet>,
}

impl TraderCard {
    pub fn builder() -> TraderCardBuilder {
        <TraderCardBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderCardBuilder {
    generated_at_ms: Option<i64>,
    handle: Option<String>,
    launched: Option<i64>,
    source: Option<String>,
    stale: Option<bool>,
    top_moves: Option<Vec<CardMove>>,
    traded: Option<i64>,
    wallets: Option<Vec<CardWallet>>,
}

impl TraderCardBuilder {
    pub fn generated_at_ms(mut self, value: i64) -> Self {
        self.generated_at_ms = Some(value);
        self
    }

    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn launched(mut self, value: i64) -> Self {
        self.launched = Some(value);
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn stale(mut self, value: bool) -> Self {
        self.stale = Some(value);
        self
    }

    pub fn top_moves(mut self, value: Vec<CardMove>) -> Self {
        self.top_moves = Some(value);
        self
    }

    pub fn traded(mut self, value: i64) -> Self {
        self.traded = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<CardWallet>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderCard`].
    /// This method will fail if any of the following fields are not set:
    /// - [`generated_at_ms`](TraderCardBuilder::generated_at_ms)
    /// - [`handle`](TraderCardBuilder::handle)
    /// - [`source`](TraderCardBuilder::source)
    /// - [`stale`](TraderCardBuilder::stale)
    /// - [`top_moves`](TraderCardBuilder::top_moves)
    /// - [`traded`](TraderCardBuilder::traded)
    /// - [`wallets`](TraderCardBuilder::wallets)
    pub fn build(self) -> Result<TraderCard, BuildError> {
        Ok(TraderCard {
            generated_at_ms: self
                .generated_at_ms
                .ok_or_else(|| BuildError::missing_field("generated_at_ms"))?,
            handle: self
                .handle
                .ok_or_else(|| BuildError::missing_field("handle"))?,
            launched: self.launched,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            stale: self
                .stale
                .ok_or_else(|| BuildError::missing_field("stale"))?,
            top_moves: self
                .top_moves
                .ok_or_else(|| BuildError::missing_field("top_moves"))?,
            traded: self
                .traded
                .ok_or_else(|| BuildError::missing_field("traded"))?,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
