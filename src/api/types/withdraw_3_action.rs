pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Withdraw3Action {
    pub amount: String,
    pub destination: String,
    pub r#type: String,
}

impl Withdraw3Action {
    pub fn builder() -> Withdraw3ActionBuilder {
        <Withdraw3ActionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Withdraw3ActionBuilder {
    amount: Option<String>,
    destination: Option<String>,
    r#type: Option<String>,
}

impl Withdraw3ActionBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn destination(mut self, value: impl Into<String>) -> Self {
        self.destination = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Withdraw3Action`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](Withdraw3ActionBuilder::amount)
    /// - [`destination`](Withdraw3ActionBuilder::destination)
    /// - [`r#type`](Withdraw3ActionBuilder::r#type)
    pub fn build(self) -> Result<Withdraw3Action, BuildError> {
        Ok(Withdraw3Action {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            destination: self
                .destination
                .ok_or_else(|| BuildError::missing_field("destination"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
