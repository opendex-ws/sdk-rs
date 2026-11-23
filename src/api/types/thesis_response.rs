pub use crate::prelude::*;

/// Response of `GET /v2/wallets/thesis`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ThesisResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    pub theses: Vec<ThesisItem>,
    /// Total matching theses across every page.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl ThesisResponse {
    pub fn builder() -> ThesisResponseBuilder {
        <ThesisResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThesisResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    theses: Option<Vec<ThesisItem>>,
    total_count: Option<i64>,
}

impl ThesisResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn theses(mut self, value: Vec<ThesisItem>) -> Self {
        self.theses = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ThesisResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](ThesisResponseBuilder::cursor_pagination_fields)
    /// - [`theses`](ThesisResponseBuilder::theses)
    pub fn build(self) -> Result<ThesisResponse, BuildError> {
        Ok(ThesisResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            theses: self
                .theses
                .ok_or_else(|| BuildError::missing_field("theses"))?,
            total_count: self.total_count,
        })
    }
}
