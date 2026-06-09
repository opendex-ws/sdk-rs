pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateWalletSelectedRequest {
    #[serde(default)]
    pub selected: bool,
}

impl UpdateWalletSelectedRequest {
    pub fn builder() -> UpdateWalletSelectedRequestBuilder {
        <UpdateWalletSelectedRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWalletSelectedRequestBuilder {
    selected: Option<bool>,
}

impl UpdateWalletSelectedRequestBuilder {
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWalletSelectedRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`selected`](UpdateWalletSelectedRequestBuilder::selected)
    pub fn build(self) -> Result<UpdateWalletSelectedRequest, BuildError> {
        Ok(UpdateWalletSelectedRequest {
            selected: self
                .selected
                .ok_or_else(|| BuildError::missing_field("selected"))?,
        })
    }
}
