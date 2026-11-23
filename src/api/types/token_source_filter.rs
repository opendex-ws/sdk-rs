pub use crate::prelude::*;

/// Matches tokens called by listed built-in or custom sources. Custom clauses apply integration, caller, and `metaFilter` conditions. A `null`, omitted, or empty list does not activate that source family.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenSourceFilter {
    /// Caller IDs, as strings holding 64-bit integers. A value that does not parse never matches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<Vec<String>>,
    /// Groups a token must satisfy. Any member can satisfy one group, and every group must match. Custom clauses apply integration, caller, and `metaFilter` conditions. Displayed and min/max counts use the deduplicated union of calls that match selected sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<TokenSourceGroup>>,
    /// Custom integration, optional caller, and metadata criteria. An empty `callerIds` list means any caller in the integration. Only matching calls enter the selected-source count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<SavedListIntegrationClause>>,
    /// UUIDs of Telegram connections to match.
    #[serde(rename = "tgConnections")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_connections: Option<Vec<String>>,
    /// Telegram sender IDs to match. Only calls recorded for the requesting user count.
    #[serde(rename = "tgSenders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_senders: Option<Vec<i64>>,
    /// Thesis authors to match, by wallet address. An author hits when they
    /// post about the token on Pump.fun or Fomo.
    ///
    /// Authors decide who must post; how many posts the token needs is
    /// `thesisCount`. An author never counts towards `callCount`: a thesis is
    /// not a call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theses: Option<Vec<String>>,
    /// UUIDs of copy-trade wallets to match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Vec<String>>,
}

impl TokenSourceFilter {
    pub fn builder() -> TokenSourceFilterBuilder {
        <TokenSourceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSourceFilterBuilder {
    callers: Option<Vec<String>>,
    groups: Option<Vec<TokenSourceGroup>>,
    integrations: Option<Vec<SavedListIntegrationClause>>,
    tg_connections: Option<Vec<String>>,
    tg_senders: Option<Vec<i64>>,
    theses: Option<Vec<String>>,
    wallets: Option<Vec<String>>,
}

impl TokenSourceFilterBuilder {
    pub fn callers(mut self, value: Vec<String>) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn groups(mut self, value: Vec<TokenSourceGroup>) -> Self {
        self.groups = Some(value);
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

    /// Consumes the builder and constructs a [`TokenSourceFilter`].
    pub fn build(self) -> Result<TokenSourceFilter, BuildError> {
        Ok(TokenSourceFilter {
            callers: self.callers,
            groups: self.groups,
            integrations: self.integrations,
            tg_connections: self.tg_connections,
            tg_senders: self.tg_senders,
            theses: self.theses,
            wallets: self.wallets,
        })
    }
}
