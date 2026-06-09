pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FilterResponse {
    #[serde(default)]
    pub filter: TelegramChatFilter,
}

impl FilterResponse {
    pub fn builder() -> FilterResponseBuilder {
        <FilterResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FilterResponseBuilder {
    filter: Option<TelegramChatFilter>,
}

impl FilterResponseBuilder {
    pub fn filter(mut self, value: TelegramChatFilter) -> Self {
        self.filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FilterResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filter`](FilterResponseBuilder::filter)
    pub fn build(self) -> Result<FilterResponse, BuildError> {
        Ok(FilterResponse {
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
        })
    }
}
