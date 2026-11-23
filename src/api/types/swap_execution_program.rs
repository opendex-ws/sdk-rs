pub use crate::prelude::*;

/// Program that routed or initiated a swap, classified for display and analysis.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SwapExecutionProgram {
    /// Base58 Solana program address.
    pub id: String,
    /// Functional program category.
    pub kind: SwapExecutionProgramKind,
    /// Stable display label, such as `AXIOM`, `JUPITER`, or `DIRECT`.
    pub name: String,
}

impl SwapExecutionProgram {
    pub fn builder() -> SwapExecutionProgramBuilder {
        <SwapExecutionProgramBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SwapExecutionProgramBuilder {
    id: Option<String>,
    kind: Option<SwapExecutionProgramKind>,
    name: Option<String>,
}

impl SwapExecutionProgramBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn kind(mut self, value: SwapExecutionProgramKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SwapExecutionProgram`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SwapExecutionProgramBuilder::id)
    /// - [`kind`](SwapExecutionProgramBuilder::kind)
    /// - [`name`](SwapExecutionProgramBuilder::name)
    pub fn build(self) -> Result<SwapExecutionProgram, BuildError> {
        Ok(SwapExecutionProgram {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
