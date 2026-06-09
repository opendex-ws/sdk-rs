pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MostProfitableList {
    #[serde(rename = "listId")]
    #[serde(default)]
    pub list_id: String,
    #[serde(rename = "marketplaceId")]
    #[serde(default)]
    pub marketplace_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    #[serde(rename = "profitUsd")]
    #[serde(default)]
    pub profit_usd: StringEncodedDecimal,
}

impl MostProfitableList {
    pub fn builder() -> MostProfitableListBuilder {
        <MostProfitableListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MostProfitableListBuilder {
    list_id: Option<String>,
    marketplace_id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    profit_usd: Option<StringEncodedDecimal>,
}

impl MostProfitableListBuilder {
    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn marketplace_id(mut self, value: impl Into<String>) -> Self {
        self.marketplace_id = Some(value.into());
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

    pub fn profit_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.profit_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MostProfitableList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_id`](MostProfitableListBuilder::list_id)
    /// - [`marketplace_id`](MostProfitableListBuilder::marketplace_id)
    /// - [`name`](MostProfitableListBuilder::name)
    /// - [`profit_usd`](MostProfitableListBuilder::profit_usd)
    pub fn build(self) -> Result<MostProfitableList, BuildError> {
        Ok(MostProfitableList {
            list_id: self
                .list_id
                .ok_or_else(|| BuildError::missing_field("list_id"))?,
            marketplace_id: self
                .marketplace_id
                .ok_or_else(|| BuildError::missing_field("marketplace_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            profit_usd: self
                .profit_usd
                .ok_or_else(|| BuildError::missing_field("profit_usd"))?,
        })
    }
}
