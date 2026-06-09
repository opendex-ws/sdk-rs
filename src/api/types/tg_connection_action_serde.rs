pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgConnectionActionSerde {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TgConnectionActionDataSerde>,
}

impl TgConnectionActionSerde {
    pub fn builder() -> TgConnectionActionSerdeBuilder {
        <TgConnectionActionSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgConnectionActionSerdeBuilder {
    action: Option<TgConnectionActionDataSerde>,
}

impl TgConnectionActionSerdeBuilder {
    pub fn action(mut self, value: TgConnectionActionDataSerde) -> Self {
        self.action = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgConnectionActionSerde`].
    pub fn build(self) -> Result<TgConnectionActionSerde, BuildError> {
        Ok(TgConnectionActionSerde {
            action: self.action,
        })
    }
}
