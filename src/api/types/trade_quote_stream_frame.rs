pub use crate::prelude::*;

/// One frame of a quote stream, sent every tick: the current quote, or why
/// there is none right now. The subscription stays open either way.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeQuoteStreamFrame {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<TradeQuoteStreamError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<TradeQuoteResponse>,
}

impl TradeQuoteStreamFrame {
    pub fn builder() -> TradeQuoteStreamFrameBuilder {
        <TradeQuoteStreamFrameBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeQuoteStreamFrameBuilder {
    error: Option<TradeQuoteStreamError>,
    quote: Option<TradeQuoteResponse>,
}

impl TradeQuoteStreamFrameBuilder {
    pub fn error(mut self, value: TradeQuoteStreamError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn quote(mut self, value: TradeQuoteResponse) -> Self {
        self.quote = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeQuoteStreamFrame`].
    pub fn build(self) -> Result<TradeQuoteStreamFrame, BuildError> {
        Ok(TradeQuoteStreamFrame {
            error: self.error,
            quote: self.quote,
        })
    }
}
