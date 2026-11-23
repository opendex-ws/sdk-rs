pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ChartMarkerSix {
    #[serde(flatten)]
    pub token_migration_marker_fields: TokenMigrationMarker,
    pub kind: ChartMarkerSixKind,
}

impl ChartMarkerSix {
    pub fn builder() -> ChartMarkerSixBuilder {
        <ChartMarkerSixBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerSixBuilder {
    token_migration_marker_fields: Option<TokenMigrationMarker>,
    kind: Option<ChartMarkerSixKind>,
}

impl ChartMarkerSixBuilder {
    pub fn token_migration_marker_fields(mut self, value: TokenMigrationMarker) -> Self {
        self.token_migration_marker_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: ChartMarkerSixKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerSix`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_migration_marker_fields`](ChartMarkerSixBuilder::token_migration_marker_fields)
    /// - [`kind`](ChartMarkerSixBuilder::kind)
    pub fn build(self) -> Result<ChartMarkerSix, BuildError> {
        Ok(ChartMarkerSix {
            token_migration_marker_fields: self
                .token_migration_marker_fields
                .ok_or_else(|| BuildError::missing_field("token_migration_marker_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
