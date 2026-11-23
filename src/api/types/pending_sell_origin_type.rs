pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PendingSellOriginType {
    pub r#type: PendingSellOriginTypeType,
}

impl PendingSellOriginType {
    pub fn builder() -> PendingSellOriginTypeBuilder {
        <PendingSellOriginTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingSellOriginTypeBuilder {
    r#type: Option<PendingSellOriginTypeType>,
}

impl PendingSellOriginTypeBuilder {
    pub fn r#type(mut self, value: PendingSellOriginTypeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PendingSellOriginType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](PendingSellOriginTypeBuilder::r#type)
    pub fn build(self) -> Result<PendingSellOriginType, BuildError> {
        Ok(PendingSellOriginType {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
