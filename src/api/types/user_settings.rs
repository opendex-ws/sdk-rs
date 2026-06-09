pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserSettings {
    #[serde(default)]
    pub anonymous: bool,
    #[serde(rename = "buyValues")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_values: Option<HashMap<String, Option<Vec<StringEncodedDecimal>>>>,
    #[serde(rename = "sellValues")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_values: Option<HashMap<String, Option<Vec<StringEncodedDecimal>>>>,
    #[serde(rename = "showFees")]
    #[serde(default)]
    pub show_fees: bool,
    #[serde(rename = "showInFiat")]
    #[serde(default)]
    pub show_in_fiat: bool,
    #[serde(rename = "useDca")]
    #[serde(default)]
    pub use_dca: bool,
}

impl UserSettings {
    pub fn builder() -> UserSettingsBuilder {
        <UserSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserSettingsBuilder {
    anonymous: Option<bool>,
    buy_values: Option<HashMap<String, Option<Vec<StringEncodedDecimal>>>>,
    sell_values: Option<HashMap<String, Option<Vec<StringEncodedDecimal>>>>,
    show_fees: Option<bool>,
    show_in_fiat: Option<bool>,
    use_dca: Option<bool>,
}

impl UserSettingsBuilder {
    pub fn anonymous(mut self, value: bool) -> Self {
        self.anonymous = Some(value);
        self
    }

    pub fn buy_values(mut self, value: HashMap<String, Option<Vec<StringEncodedDecimal>>>) -> Self {
        self.buy_values = Some(value);
        self
    }

    pub fn sell_values(
        mut self,
        value: HashMap<String, Option<Vec<StringEncodedDecimal>>>,
    ) -> Self {
        self.sell_values = Some(value);
        self
    }

    pub fn show_fees(mut self, value: bool) -> Self {
        self.show_fees = Some(value);
        self
    }

    pub fn show_in_fiat(mut self, value: bool) -> Self {
        self.show_in_fiat = Some(value);
        self
    }

    pub fn use_dca(mut self, value: bool) -> Self {
        self.use_dca = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserSettings`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anonymous`](UserSettingsBuilder::anonymous)
    /// - [`show_fees`](UserSettingsBuilder::show_fees)
    /// - [`show_in_fiat`](UserSettingsBuilder::show_in_fiat)
    /// - [`use_dca`](UserSettingsBuilder::use_dca)
    pub fn build(self) -> Result<UserSettings, BuildError> {
        Ok(UserSettings {
            anonymous: self
                .anonymous
                .ok_or_else(|| BuildError::missing_field("anonymous"))?,
            buy_values: self.buy_values,
            sell_values: self.sell_values,
            show_fees: self
                .show_fees
                .ok_or_else(|| BuildError::missing_field("show_fees"))?,
            show_in_fiat: self
                .show_in_fiat
                .ok_or_else(|| BuildError::missing_field("show_in_fiat"))?,
            use_dca: self
                .use_dca
                .ok_or_else(|| BuildError::missing_field("use_dca"))?,
        })
    }
}
