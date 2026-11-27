pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RingsOverviewResponse {
    #[serde(rename = "asOf")]
    pub as_of: i64,
    pub feed: RingsFeedResponse,
    pub flows: RingsFlows,
    pub from: i64,
    pub funnel: RingsFunnelResponse,
    #[serde(rename = "hideBots")]
    pub hide_bots: bool,
    pub hours: RingsHoursResponse,
    pub links: RingsLinksResponse,
    pub privacy: RingsPrivacy,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    pub receivers: RingsReceiversResponse,
    pub senders: RingsSendersResponse,
    pub series: RingsSeriesResponse,
    #[serde(rename = "sizesSol")]
    pub sizes_sol: RingsSizesResponse,
    #[serde(rename = "sizesUsdc")]
    pub sizes_usdc: RingsSizesResponse,
    pub summary: RingsSummaryResponse,
    pub to: i64,
}

impl RingsOverviewResponse {
    pub fn builder() -> RingsOverviewResponseBuilder {
        <RingsOverviewResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsOverviewResponseBuilder {
    as_of: Option<i64>,
    feed: Option<RingsFeedResponse>,
    flows: Option<RingsFlows>,
    from: Option<i64>,
    funnel: Option<RingsFunnelResponse>,
    hide_bots: Option<bool>,
    hours: Option<RingsHoursResponse>,
    links: Option<RingsLinksResponse>,
    privacy: Option<RingsPrivacy>,
    range: Option<String>,
    receivers: Option<RingsReceiversResponse>,
    senders: Option<RingsSendersResponse>,
    series: Option<RingsSeriesResponse>,
    sizes_sol: Option<RingsSizesResponse>,
    sizes_usdc: Option<RingsSizesResponse>,
    summary: Option<RingsSummaryResponse>,
    to: Option<i64>,
}

impl RingsOverviewResponseBuilder {
    pub fn as_of(mut self, value: i64) -> Self {
        self.as_of = Some(value);
        self
    }

    pub fn feed(mut self, value: RingsFeedResponse) -> Self {
        self.feed = Some(value);
        self
    }

    pub fn flows(mut self, value: RingsFlows) -> Self {
        self.flows = Some(value);
        self
    }

    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn funnel(mut self, value: RingsFunnelResponse) -> Self {
        self.funnel = Some(value);
        self
    }

    pub fn hide_bots(mut self, value: bool) -> Self {
        self.hide_bots = Some(value);
        self
    }

    pub fn hours(mut self, value: RingsHoursResponse) -> Self {
        self.hours = Some(value);
        self
    }

    pub fn links(mut self, value: RingsLinksResponse) -> Self {
        self.links = Some(value);
        self
    }

    pub fn privacy(mut self, value: RingsPrivacy) -> Self {
        self.privacy = Some(value);
        self
    }

    pub fn range(mut self, value: impl Into<String>) -> Self {
        self.range = Some(value.into());
        self
    }

    pub fn receivers(mut self, value: RingsReceiversResponse) -> Self {
        self.receivers = Some(value);
        self
    }

    pub fn senders(mut self, value: RingsSendersResponse) -> Self {
        self.senders = Some(value);
        self
    }

    pub fn series(mut self, value: RingsSeriesResponse) -> Self {
        self.series = Some(value);
        self
    }

    pub fn sizes_sol(mut self, value: RingsSizesResponse) -> Self {
        self.sizes_sol = Some(value);
        self
    }

    pub fn sizes_usdc(mut self, value: RingsSizesResponse) -> Self {
        self.sizes_usdc = Some(value);
        self
    }

    pub fn summary(mut self, value: RingsSummaryResponse) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsOverviewResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`as_of`](RingsOverviewResponseBuilder::as_of)
    /// - [`feed`](RingsOverviewResponseBuilder::feed)
    /// - [`flows`](RingsOverviewResponseBuilder::flows)
    /// - [`from`](RingsOverviewResponseBuilder::from)
    /// - [`funnel`](RingsOverviewResponseBuilder::funnel)
    /// - [`hide_bots`](RingsOverviewResponseBuilder::hide_bots)
    /// - [`hours`](RingsOverviewResponseBuilder::hours)
    /// - [`links`](RingsOverviewResponseBuilder::links)
    /// - [`privacy`](RingsOverviewResponseBuilder::privacy)
    /// - [`receivers`](RingsOverviewResponseBuilder::receivers)
    /// - [`senders`](RingsOverviewResponseBuilder::senders)
    /// - [`series`](RingsOverviewResponseBuilder::series)
    /// - [`sizes_sol`](RingsOverviewResponseBuilder::sizes_sol)
    /// - [`sizes_usdc`](RingsOverviewResponseBuilder::sizes_usdc)
    /// - [`summary`](RingsOverviewResponseBuilder::summary)
    /// - [`to`](RingsOverviewResponseBuilder::to)
    pub fn build(self) -> Result<RingsOverviewResponse, BuildError> {
        Ok(RingsOverviewResponse {
            as_of: self.as_of.ok_or_else(|| BuildError::missing_field("as_of"))?,
            feed: self.feed.ok_or_else(|| BuildError::missing_field("feed"))?,
            flows: self.flows.ok_or_else(|| BuildError::missing_field("flows"))?,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            funnel: self.funnel.ok_or_else(|| BuildError::missing_field("funnel"))?,
            hide_bots: self.hide_bots.ok_or_else(|| BuildError::missing_field("hide_bots"))?,
            hours: self.hours.ok_or_else(|| BuildError::missing_field("hours"))?,
            links: self.links.ok_or_else(|| BuildError::missing_field("links"))?,
            privacy: self.privacy.ok_or_else(|| BuildError::missing_field("privacy"))?,
            range: self.range,
            receivers: self.receivers.ok_or_else(|| BuildError::missing_field("receivers"))?,
            senders: self.senders.ok_or_else(|| BuildError::missing_field("senders"))?,
            series: self.series.ok_or_else(|| BuildError::missing_field("series"))?,
            sizes_sol: self.sizes_sol.ok_or_else(|| BuildError::missing_field("sizes_sol"))?,
            sizes_usdc: self.sizes_usdc.ok_or_else(|| BuildError::missing_field("sizes_usdc"))?,
            summary: self.summary.ok_or_else(|| BuildError::missing_field("summary"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
