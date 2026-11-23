pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ChartMarkerFive {
    #[serde(flatten)]
    pub chart_marker_tweet_fields: ChartMarkerTweet,
    pub kind: ChartMarkerFiveKind,
}

impl ChartMarkerFive {
    pub fn builder() -> ChartMarkerFiveBuilder {
        <ChartMarkerFiveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerFiveBuilder {
    chart_marker_tweet_fields: Option<ChartMarkerTweet>,
    kind: Option<ChartMarkerFiveKind>,
}

impl ChartMarkerFiveBuilder {
    pub fn chart_marker_tweet_fields(mut self, value: ChartMarkerTweet) -> Self {
        self.chart_marker_tweet_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: ChartMarkerFiveKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerFive`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chart_marker_tweet_fields`](ChartMarkerFiveBuilder::chart_marker_tweet_fields)
    /// - [`kind`](ChartMarkerFiveBuilder::kind)
    pub fn build(self) -> Result<ChartMarkerFive, BuildError> {
        Ok(ChartMarkerFive {
            chart_marker_tweet_fields: self
                .chart_marker_tweet_fields
                .ok_or_else(|| BuildError::missing_field("chart_marker_tweet_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
