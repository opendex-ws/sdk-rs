pub use crate::prelude::*;

/// Identity-enriched "one-of" source group. Mirrors the write-shape
/// `TokenSourceGroup`, with member ids resolved to display identities. `tgSenders`
/// are not identity-resolved and are therefore not represented here.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenSourceGroupRead {
    /// Callers that called the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<Vec<SourceCallerEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<SavedListIntegrationClauseRead>>,
    /// Telegram connections that called the token.
    #[serde(rename = "tgConnections")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_connections: Option<Vec<SourceTgConnectionEntry>>,
    /// Thesis authors that posted about the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theses: Option<Vec<SourceThesisEntry>>,
    /// Copy-trade wallets that traded the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Vec<SourceWalletEntry>>,
}

impl TokenSourceGroupRead {
    pub fn builder() -> TokenSourceGroupReadBuilder {
        <TokenSourceGroupReadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSourceGroupReadBuilder {
    callers: Option<Vec<SourceCallerEntry>>,
    integrations: Option<Vec<SavedListIntegrationClauseRead>>,
    tg_connections: Option<Vec<SourceTgConnectionEntry>>,
    theses: Option<Vec<SourceThesisEntry>>,
    wallets: Option<Vec<SourceWalletEntry>>,
}

impl TokenSourceGroupReadBuilder {
    pub fn callers(mut self, value: Vec<SourceCallerEntry>) -> Self {
        self.callers = Some(value);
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

    /// Consumes the builder and constructs a [`TokenSourceGroupRead`].
    pub fn build(self) -> Result<TokenSourceGroupRead, BuildError> {
        Ok(TokenSourceGroupRead {
            callers: self.callers,
            integrations: self.integrations,
            tg_connections: self.tg_connections,
            theses: self.theses,
            wallets: self.wallets,
        })
    }
}
