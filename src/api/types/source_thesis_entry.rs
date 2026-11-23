pub use crate::prelude::*;

/// Enriched thesis-author source entry. The `id` is the author's wallet
/// address, the same id `/v2/watchlist/sources/theses` returns and the same
/// string the list stores as its member.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SourceThesisEntry {
    pub chain: Chain,
    pub id: String,
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    #[serde(rename = "walletAddress")]
    pub wallet_address: WalletAddress,
}

impl SourceThesisEntry {
    pub fn builder() -> SourceThesisEntryBuilder {
        <SourceThesisEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SourceThesisEntryBuilder {
    chain: Option<Chain>,
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    wallet_address: Option<WalletAddress>,
}

impl SourceThesisEntryBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: WalletAddress) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SourceThesisEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](SourceThesisEntryBuilder::chain)
    /// - [`id`](SourceThesisEntryBuilder::id)
    /// - [`name`](SourceThesisEntryBuilder::name)
    /// - [`wallet_address`](SourceThesisEntryBuilder::wallet_address)
    pub fn build(self) -> Result<SourceThesisEntry, BuildError> {
        Ok(SourceThesisEntry {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
