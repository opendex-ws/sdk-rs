pub use crate::prelude::*;

/// A single "one-of" source group. Members can mix source kinds; the group is
/// satisfied when at least one member hit the token.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenSourceGroup {
    /// Callers to match, by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<Vec<String>>,
    /// Custom integration, caller, and metadata clauses for this group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<SavedListIntegrationClause>>,
    /// Telegram connections to match.
    #[serde(rename = "tgConnections")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_connections: Option<Vec<String>>,
    /// Telegram senders to match.
    #[serde(rename = "tgSenders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_senders: Option<Vec<i64>>,
    /// Thesis authors to match, by wallet address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theses: Option<Vec<String>>,
    /// Copy-trade wallets to match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Vec<String>>,
}

impl TokenSourceGroup {
    pub fn builder() -> TokenSourceGroupBuilder {
        <TokenSourceGroupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSourceGroupBuilder {
    callers: Option<Vec<String>>,
    integrations: Option<Vec<SavedListIntegrationClause>>,
    tg_connections: Option<Vec<String>>,
    tg_senders: Option<Vec<i64>>,
    theses: Option<Vec<String>>,
    wallets: Option<Vec<String>>,
}

impl TokenSourceGroupBuilder {
    pub fn callers(mut self, value: Vec<String>) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn integrations(mut self, value: Vec<SavedListIntegrationClause>) -> Self {
        self.integrations = Some(value);
        self
    }

    pub fn tg_connections(mut self, value: Vec<String>) -> Self {
        self.tg_connections = Some(value);
        self
    }

    pub fn tg_senders(mut self, value: Vec<i64>) -> Self {
        self.tg_senders = Some(value);
        self
    }

    pub fn theses(mut self, value: Vec<String>) -> Self {
        self.theses = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<String>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSourceGroup`].
    pub fn build(self) -> Result<TokenSourceGroup, BuildError> {
        Ok(TokenSourceGroup {
            callers: self.callers,
            integrations: self.integrations,
            tg_connections: self.tg_connections,
            tg_senders: self.tg_senders,
            theses: self.theses,
            wallets: self.wallets,
        })
    }
}
