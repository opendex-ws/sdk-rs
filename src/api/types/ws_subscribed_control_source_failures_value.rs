pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribedControlSourceFailuresValue {
    pub reason: PageSourceFailureReason,
    pub retryable: bool,
}

impl WsSubscribedControlSourceFailuresValue {
    pub fn builder() -> WsSubscribedControlSourceFailuresValueBuilder {
        <WsSubscribedControlSourceFailuresValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribedControlSourceFailuresValueBuilder {
    reason: Option<PageSourceFailureReason>,
    retryable: Option<bool>,
}

impl WsSubscribedControlSourceFailuresValueBuilder {
    pub fn reason(mut self, value: PageSourceFailureReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribedControlSourceFailuresValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](WsSubscribedControlSourceFailuresValueBuilder::reason)
    /// - [`retryable`](WsSubscribedControlSourceFailuresValueBuilder::retryable)
    pub fn build(self) -> Result<WsSubscribedControlSourceFailuresValue, BuildError> {
        Ok(WsSubscribedControlSourceFailuresValue {
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
            retryable: self
                .retryable
                .ok_or_else(|| BuildError::missing_field("retryable"))?,
        })
    }
}
