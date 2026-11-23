pub use crate::prelude::*;

/// One position. Polymarket owns this shape and can add fields.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PolymarketPosition {
    /// Average entry price.
    #[serde(with = "crate::core::number_serializers")]
    pub avg_price: f64,
    pub condition_id: String,
    #[serde(with = "crate::core::number_serializers")]
    pub current_price: f64,
    /// Shares held.
    #[serde(with = "crate::core::number_serializers")]
    pub current_size: f64,
    #[serde(with = "crate::core::number_serializers")]
    pub current_value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(with = "crate::core::number_serializers")]
    pub entry_cost_usdc: f64,
    pub event_slug: String,
    pub icon: String,
    /// Both outcomes are held and can be merged into pUSD.
    pub mergeable: bool,
    pub negative_risk: bool,
    pub outcome: String,
    pub outcome_index: i64,
    #[serde(with = "crate::core::number_serializers")]
    pub percent_pnl: f64,
    pub proxy_wallet: String,
    #[serde(with = "crate::core::number_serializers")]
    pub realized_pnl: f64,
    /// The market resolved and the position can be redeemed.
    pub redeemable: bool,
    pub slug: String,
    pub status: PolymarketPositionStatus,
    pub title: String,
    /// Outcome token ID.
    pub token_id: String,
    #[serde(with = "crate::core::number_serializers")]
    pub total_pnl: f64,
    #[serde(with = "crate::core::number_serializers")]
    pub unrealized_pnl: f64,
}

impl PolymarketPosition {
    pub fn builder() -> PolymarketPositionBuilder {
        <PolymarketPositionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPositionBuilder {
    avg_price: Option<f64>,
    condition_id: Option<String>,
    current_price: Option<f64>,
    current_size: Option<f64>,
    current_value: Option<f64>,
    end_date: Option<String>,
    entry_cost_usdc: Option<f64>,
    event_slug: Option<String>,
    icon: Option<String>,
    mergeable: Option<bool>,
    negative_risk: Option<bool>,
    outcome: Option<String>,
    outcome_index: Option<i64>,
    percent_pnl: Option<f64>,
    proxy_wallet: Option<String>,
    realized_pnl: Option<f64>,
    redeemable: Option<bool>,
    slug: Option<String>,
    status: Option<PolymarketPositionStatus>,
    title: Option<String>,
    token_id: Option<String>,
    total_pnl: Option<f64>,
    unrealized_pnl: Option<f64>,
}

impl PolymarketPositionBuilder {
    pub fn avg_price(mut self, value: f64) -> Self {
        self.avg_price = Some(value);
        self
    }

    pub fn condition_id(mut self, value: impl Into<String>) -> Self {
        self.condition_id = Some(value.into());
        self
    }

    pub fn current_price(mut self, value: f64) -> Self {
        self.current_price = Some(value);
        self
    }

    pub fn current_size(mut self, value: f64) -> Self {
        self.current_size = Some(value);
        self
    }

    pub fn current_value(mut self, value: f64) -> Self {
        self.current_value = Some(value);
        self
    }

    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());
        self
    }

    pub fn entry_cost_usdc(mut self, value: f64) -> Self {
        self.entry_cost_usdc = Some(value);
        self
    }

    pub fn event_slug(mut self, value: impl Into<String>) -> Self {
        self.event_slug = Some(value.into());
        self
    }

    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    pub fn mergeable(mut self, value: bool) -> Self {
        self.mergeable = Some(value);
        self
    }

    pub fn negative_risk(mut self, value: bool) -> Self {
        self.negative_risk = Some(value);
        self
    }

    pub fn outcome(mut self, value: impl Into<String>) -> Self {
        self.outcome = Some(value.into());
        self
    }

    pub fn outcome_index(mut self, value: i64) -> Self {
        self.outcome_index = Some(value);
        self
    }

    pub fn percent_pnl(mut self, value: f64) -> Self {
        self.percent_pnl = Some(value);
        self
    }

    pub fn proxy_wallet(mut self, value: impl Into<String>) -> Self {
        self.proxy_wallet = Some(value.into());
        self
    }

    pub fn realized_pnl(mut self, value: f64) -> Self {
        self.realized_pnl = Some(value);
        self
    }

    pub fn redeemable(mut self, value: bool) -> Self {
        self.redeemable = Some(value);
        self
    }

    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }

    pub fn status(mut self, value: PolymarketPositionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn token_id(mut self, value: impl Into<String>) -> Self {
        self.token_id = Some(value.into());
        self
    }

    pub fn total_pnl(mut self, value: f64) -> Self {
        self.total_pnl = Some(value);
        self
    }

    pub fn unrealized_pnl(mut self, value: f64) -> Self {
        self.unrealized_pnl = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPosition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`avg_price`](PolymarketPositionBuilder::avg_price)
    /// - [`condition_id`](PolymarketPositionBuilder::condition_id)
    /// - [`current_price`](PolymarketPositionBuilder::current_price)
    /// - [`current_size`](PolymarketPositionBuilder::current_size)
    /// - [`current_value`](PolymarketPositionBuilder::current_value)
    /// - [`entry_cost_usdc`](PolymarketPositionBuilder::entry_cost_usdc)
    /// - [`event_slug`](PolymarketPositionBuilder::event_slug)
    /// - [`icon`](PolymarketPositionBuilder::icon)
    /// - [`mergeable`](PolymarketPositionBuilder::mergeable)
    /// - [`negative_risk`](PolymarketPositionBuilder::negative_risk)
    /// - [`outcome`](PolymarketPositionBuilder::outcome)
    /// - [`outcome_index`](PolymarketPositionBuilder::outcome_index)
    /// - [`percent_pnl`](PolymarketPositionBuilder::percent_pnl)
    /// - [`proxy_wallet`](PolymarketPositionBuilder::proxy_wallet)
    /// - [`realized_pnl`](PolymarketPositionBuilder::realized_pnl)
    /// - [`redeemable`](PolymarketPositionBuilder::redeemable)
    /// - [`slug`](PolymarketPositionBuilder::slug)
    /// - [`status`](PolymarketPositionBuilder::status)
    /// - [`title`](PolymarketPositionBuilder::title)
    /// - [`token_id`](PolymarketPositionBuilder::token_id)
    /// - [`total_pnl`](PolymarketPositionBuilder::total_pnl)
    /// - [`unrealized_pnl`](PolymarketPositionBuilder::unrealized_pnl)
    pub fn build(self) -> Result<PolymarketPosition, BuildError> {
        Ok(PolymarketPosition {
            avg_price: self
                .avg_price
                .ok_or_else(|| BuildError::missing_field("avg_price"))?,
            condition_id: self
                .condition_id
                .ok_or_else(|| BuildError::missing_field("condition_id"))?,
            current_price: self
                .current_price
                .ok_or_else(|| BuildError::missing_field("current_price"))?,
            current_size: self
                .current_size
                .ok_or_else(|| BuildError::missing_field("current_size"))?,
            current_value: self
                .current_value
                .ok_or_else(|| BuildError::missing_field("current_value"))?,
            end_date: self.end_date,
            entry_cost_usdc: self
                .entry_cost_usdc
                .ok_or_else(|| BuildError::missing_field("entry_cost_usdc"))?,
            event_slug: self
                .event_slug
                .ok_or_else(|| BuildError::missing_field("event_slug"))?,
            icon: self.icon.ok_or_else(|| BuildError::missing_field("icon"))?,
            mergeable: self
                .mergeable
                .ok_or_else(|| BuildError::missing_field("mergeable"))?,
            negative_risk: self
                .negative_risk
                .ok_or_else(|| BuildError::missing_field("negative_risk"))?,
            outcome: self
                .outcome
                .ok_or_else(|| BuildError::missing_field("outcome"))?,
            outcome_index: self
                .outcome_index
                .ok_or_else(|| BuildError::missing_field("outcome_index"))?,
            percent_pnl: self
                .percent_pnl
                .ok_or_else(|| BuildError::missing_field("percent_pnl"))?,
            proxy_wallet: self
                .proxy_wallet
                .ok_or_else(|| BuildError::missing_field("proxy_wallet"))?,
            realized_pnl: self
                .realized_pnl
                .ok_or_else(|| BuildError::missing_field("realized_pnl"))?,
            redeemable: self
                .redeemable
                .ok_or_else(|| BuildError::missing_field("redeemable"))?,
            slug: self.slug.ok_or_else(|| BuildError::missing_field("slug"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            token_id: self
                .token_id
                .ok_or_else(|| BuildError::missing_field("token_id"))?,
            total_pnl: self
                .total_pnl
                .ok_or_else(|| BuildError::missing_field("total_pnl"))?,
            unrealized_pnl: self
                .unrealized_pnl
                .ok_or_else(|| BuildError::missing_field("unrealized_pnl"))?,
        })
    }
}
