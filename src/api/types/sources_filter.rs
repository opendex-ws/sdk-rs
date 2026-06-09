pub use crate::prelude::*;

/// Filter by which caller sources detected the token. Source types are OR'd — a token matching ANY
/// specified source type passes. Within each source type, values are also OR'd (e.g. if you list 3
/// builtin callers, a token called by any one of them matches).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SourcesFilter {
    /// Algorithm caller IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub algos: Option<Vec<String>>,
    #[serde(rename = "callCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_count: Option<RangeFilterU64>,
    /// Built-in Telegram channel caller IDs. Get available IDs from `GET /v2/callers/builtin`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<Vec<String>>,
    /// Telegram connection filter IDs. Get available IDs from `GET /v2/callers/telegram-chats` (the `filterId` field on each filter).
    #[serde(rename = "telegramConnections")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram_connections: Option<Vec<String>>,
    /// Telegram sender IDs to filter by. Only tokens called by one of these senders (scoped to your connections) will match.
    /// Get available sender IDs from `GET /v2/callers/senders`. If omitted, all senders are accepted.
    #[serde(rename = "telegramSenders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram_senders: Option<Vec<i64>>,
    /// Copytrade wallet list IDs. Get available IDs from `GET /v2/callers/wallets`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Vec<String>>,
}

impl SourcesFilter {
    pub fn builder() -> SourcesFilterBuilder {
        <SourcesFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SourcesFilterBuilder {
    algos: Option<Vec<String>>,
    call_count: Option<RangeFilterU64>,
    callers: Option<Vec<String>>,
    telegram_connections: Option<Vec<String>>,
    telegram_senders: Option<Vec<i64>>,
    wallets: Option<Vec<String>>,
}

impl SourcesFilterBuilder {
    pub fn algos(mut self, value: Vec<String>) -> Self {
        self.algos = Some(value);
        self
    }

    pub fn call_count(mut self, value: RangeFilterU64) -> Self {
        self.call_count = Some(value);
        self
    }

    pub fn callers(mut self, value: Vec<String>) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn telegram_connections(mut self, value: Vec<String>) -> Self {
        self.telegram_connections = Some(value);
        self
    }

    pub fn telegram_senders(mut self, value: Vec<i64>) -> Self {
        self.telegram_senders = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<String>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SourcesFilter`].
    pub fn build(self) -> Result<SourcesFilter, BuildError> {
        Ok(SourcesFilter {
            algos: self.algos,
            call_count: self.call_count,
            callers: self.callers,
            telegram_connections: self.telegram_connections,
            telegram_senders: self.telegram_senders,
            wallets: self.wallets,
        })
    }
}
