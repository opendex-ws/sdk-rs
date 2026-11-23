pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UserPnlParams {
    pub range: PnlRange,
}

impl UserPnlParams {
    pub fn builder() -> UserPnlParamsBuilder {
        <UserPnlParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPnlParamsBuilder {
    range: Option<PnlRange>,
}

impl UserPnlParamsBuilder {
    pub fn range(mut self, value: PnlRange) -> Self {
        self.range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserPnlParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`range`](UserPnlParamsBuilder::range)
    pub fn build(self) -> Result<UserPnlParams, BuildError> {
        Ok(UserPnlParams {
            range: self
                .range
                .ok_or_else(|| BuildError::missing_field("range"))?,
        })
    }
}
