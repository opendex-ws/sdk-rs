pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeOrigin {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub r#type: TradeOriginType,
}

impl TradeOrigin {
    pub fn builder() -> TradeOriginBuilder {
        <TradeOriginBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeOriginBuilder {
    name: Option<String>,
    r#type: Option<TradeOriginType>,
}

impl TradeOriginBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: TradeOriginType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeOrigin`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TradeOriginBuilder::r#type)
    pub fn build(self) -> Result<TradeOrigin, BuildError> {
        Ok(TradeOrigin {
            name: self.name,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
