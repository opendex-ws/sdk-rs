pub use crate::prelude::*;

/// A thesis posted about the token, rendered as a chart marker.
/// The author is a wallet, so identity comes from `"WalletLabel"` through the
/// same cache the KOL markers use: `labels` carries the avatar, the display
/// label, the handle and the platform.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerThesis {
    /// Age in seconds at serialization time.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// The author's wallet. Absent for a Fomo author with no wallet bind, who
    /// therefore has no labels either.
    #[serde(rename = "authorWallet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_wallet: Option<String>,
    /// The publisher's id for the post.
    pub id: String,
    /// Labels on the author's wallet (empty when unlabeled), same shape and
    /// source as `KOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<WalletLabelInfo>>,
    pub likes: i64,
    /// Market cap in USD when the thesis was posted. Absent on older Fomo rows
    /// that were stored before the column existed.
    #[serde(rename = "marketCapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub market_cap_usd: Option<f64>,
    /// Which feed the thesis came from.
    pub source: ChartMarkerThesisSource,
    /// What the author wrote.
    pub text: String,
    /// Unix epoch milliseconds.
    pub timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
}

impl ChartMarkerThesis {
    pub fn builder() -> ChartMarkerThesisBuilder {
        <ChartMarkerThesisBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerThesisBuilder {
    age_seconds: Option<i64>,
    author_wallet: Option<String>,
    id: Option<String>,
    labels: Option<Vec<WalletLabelInfo>>,
    likes: Option<i64>,
    market_cap_usd: Option<f64>,
    source: Option<ChartMarkerThesisSource>,
    text: Option<String>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
}

impl ChartMarkerThesisBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn author_wallet(mut self, value: impl Into<String>) -> Self {
        self.author_wallet = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn likes(mut self, value: i64) -> Self {
        self.likes = Some(value);
        self
    }

    pub fn market_cap_usd(mut self, value: f64) -> Self {
        self.market_cap_usd = Some(value);
        self
    }

    pub fn source(mut self, value: ChartMarkerThesisSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerThesis`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](ChartMarkerThesisBuilder::age_seconds)
    /// - [`id`](ChartMarkerThesisBuilder::id)
    /// - [`likes`](ChartMarkerThesisBuilder::likes)
    /// - [`source`](ChartMarkerThesisBuilder::source)
    /// - [`text`](ChartMarkerThesisBuilder::text)
    /// - [`timestamp`](ChartMarkerThesisBuilder::timestamp)
    /// - [`timestamp_str`](ChartMarkerThesisBuilder::timestamp_str)
    pub fn build(self) -> Result<ChartMarkerThesis, BuildError> {
        Ok(ChartMarkerThesis {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            author_wallet: self.author_wallet,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            labels: self.labels,
            likes: self
                .likes
                .ok_or_else(|| BuildError::missing_field("likes"))?,
            market_cap_usd: self.market_cap_usd,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
        })
    }
}
