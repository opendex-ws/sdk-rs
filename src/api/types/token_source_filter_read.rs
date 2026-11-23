pub use crate::prelude::*;

/// Read-only source filter returned when reading saved lists. It replaces raw source IDs with identity-enriched caller, Telegram-connection, and wallet entries, preserves source order, and omits entries whose identities are no longer available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenSourceFilterRead {
    /// Caller entries resolved from the IDs in the list's token filter, in the order configured. IDs with no identity are dropped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<Vec<SourceCallerEntry>>,
    /// The `sources.groups` of the list's token filter, with member IDs
    /// resolved to identities. Telegram senders are not resolved and do not
    /// appear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<TokenSourceGroupRead>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<SavedListIntegrationClauseRead>>,
    /// Telegram connection entries resolved from the IDs in the list's token filter, in the order configured. IDs with no identity are dropped.
    #[serde(rename = "tgConnections")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_connections: Option<Vec<SourceTgConnectionEntry>>,
    /// Thesis authors named by the list, by wallet address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theses: Option<Vec<SourceThesisEntry>>,
    /// Wallet entries resolved from the IDs in the list's token filter, in the order configured. IDs with no identity are dropped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Vec<SourceWalletEntry>>,
}

impl TokenSourceFilterRead {
    pub fn builder() -> TokenSourceFilterReadBuilder {
        <TokenSourceFilterReadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSourceFilterReadBuilder {
    callers: Option<Vec<SourceCallerEntry>>,
    groups: Option<Vec<TokenSourceGroupRead>>,
    integrations: Option<Vec<SavedListIntegrationClauseRead>>,
    tg_connections: Option<Vec<SourceTgConnectionEntry>>,
    theses: Option<Vec<SourceThesisEntry>>,
    wallets: Option<Vec<SourceWalletEntry>>,
}

impl TokenSourceFilterReadBuilder {
    pub fn callers(mut self, value: Vec<SourceCallerEntry>) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn groups(mut self, value: Vec<TokenSourceGroupRead>) -> Self {
        self.groups = Some(value);
        self
    }

    pub fn integrations(mut self, value: Vec<SavedListIntegrationClauseRead>) -> Self {
        self.integrations = Some(value);
        self
    }

    pub fn tg_connections(mut self, value: Vec<SourceTgConnectionEntry>) -> Self {
        self.tg_connections = Some(value);
        self
    }

    pub fn theses(mut self, value: Vec<SourceThesisEntry>) -> Self {
        self.theses = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<SourceWalletEntry>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSourceFilterRead`].
    pub fn build(self) -> Result<TokenSourceFilterRead, BuildError> {
        Ok(TokenSourceFilterRead {
            callers: self.callers,
            groups: self.groups,
            integrations: self.integrations,
            tg_connections: self.tg_connections,
            theses: self.theses,
            wallets: self.wallets,
        })
    }
}
