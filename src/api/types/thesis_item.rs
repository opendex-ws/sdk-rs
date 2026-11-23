pub use crate::prelude::*;

/// A post a wallet made about a token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ThesisItem {
    /// Chain the token trades on.
    pub chain: ThesisItemChain,
    /// Age in seconds at serialization time.
    #[serde(rename = "createdAtAgeSeconds")]
    pub created_at_age_seconds: i64,
    /// Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    /// Identifier of the thesis.
    pub id: String,
    /// Labels on the posting wallet, each carrying its own `photoId`. Empty
    /// when the wallet is unlabeled.
    pub labels: Vec<WalletLabelInfo>,
    /// Likes the post has collected.
    pub likes: i64,
    /// Market cap in USD when the post was made.
    #[serde(rename = "marketcapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketcap_usd: Option<String>,
    /// Where it came from.
    pub source: ThesisItemSource,
    /// Whether you curated the posting wallet.
    /// Absent when the server cannot know: an unauthenticated REST request, or
    /// the shared `wallets:thesis` stream, whose frames are broadcast to every
    /// subscriber and so cannot carry per-user state. Always `true` on
    /// `wallets:thesis:personal`, where every post is curated by definition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// Body of the post.
    pub text: String,
    /// The token the post is about.
    pub token: ThesisToken,
    /// Display name at post time, when the source had one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<Address>,
}

impl ThesisItem {
    pub fn builder() -> ThesisItemBuilder {
        <ThesisItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThesisItemBuilder {
    chain: Option<ThesisItemChain>,
    created_at_age_seconds: Option<i64>,
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    id: Option<String>,
    labels: Option<Vec<WalletLabelInfo>>,
    likes: Option<i64>,
    marketcap_usd: Option<String>,
    source: Option<ThesisItemSource>,
    subscribed: Option<bool>,
    text: Option<String>,
    token: Option<ThesisToken>,
    username: Option<String>,
    wallet_address: Option<Address>,
}

impl ThesisItemBuilder {
    pub fn chain(mut self, value: ThesisItemChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at_age_seconds(mut self, value: i64) -> Self {
        self.created_at_age_seconds = Some(value);
        self
    }

    pub fn created_at_timestamp(mut self, value: i64) -> Self {
        self.created_at_timestamp = Some(value);
        self
    }

    pub fn created_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.created_at_timestamp_str = Some(value.into());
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

    pub fn marketcap_usd(mut self, value: impl Into<String>) -> Self {
        self.marketcap_usd = Some(value.into());
        self
    }

    pub fn source(mut self, value: ThesisItemSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn token(mut self, value: ThesisToken) -> Self {
        self.token = Some(value);
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ThesisItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ThesisItemBuilder::chain)
    /// - [`created_at_age_seconds`](ThesisItemBuilder::created_at_age_seconds)
    /// - [`created_at_timestamp`](ThesisItemBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](ThesisItemBuilder::created_at_timestamp_str)
    /// - [`id`](ThesisItemBuilder::id)
    /// - [`labels`](ThesisItemBuilder::labels)
    /// - [`likes`](ThesisItemBuilder::likes)
    /// - [`source`](ThesisItemBuilder::source)
    /// - [`text`](ThesisItemBuilder::text)
    /// - [`token`](ThesisItemBuilder::token)
    pub fn build(self) -> Result<ThesisItem, BuildError> {
        Ok(ThesisItem {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at_age_seconds: self
                .created_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("created_at_age_seconds"))?,
            created_at_timestamp: self
                .created_at_timestamp
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp"))?,
            created_at_timestamp_str: self
                .created_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp_str"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            labels: self
                .labels
                .ok_or_else(|| BuildError::missing_field("labels"))?,
            likes: self
                .likes
                .ok_or_else(|| BuildError::missing_field("likes"))?,
            marketcap_usd: self.marketcap_usd,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            subscribed: self.subscribed,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            username: self.username,
            wallet_address: self.wallet_address,
        })
    }
}
