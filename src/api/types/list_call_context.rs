pub use crate::prelude::*;

/// Context for the event that triggered a `LIST` watchlist call.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListCallContext {
    /// What made the list fire: a `TOKEN_CALL` from one of its sources, or a `PAIR_UPDATE`.
    pub trigger: WatchlistListTrigger,
}

impl ListCallContext {
    pub fn builder() -> ListCallContextBuilder {
        <ListCallContextBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListCallContextBuilder {
    trigger: Option<WatchlistListTrigger>,
}

impl ListCallContextBuilder {
    pub fn trigger(mut self, value: WatchlistListTrigger) -> Self {
        self.trigger = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListCallContext`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trigger`](ListCallContextBuilder::trigger)
    pub fn build(self) -> Result<ListCallContext, BuildError> {
        Ok(ListCallContext {
            trigger: self
                .trigger
                .ok_or_else(|| BuildError::missing_field("trigger"))?,
        })
    }
}
