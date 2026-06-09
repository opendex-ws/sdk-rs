pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerHolderInfo {
    #[serde(rename = "bundlerPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundler_pct: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub bundlers: i64,
    #[serde(rename = "devPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_pct: Option<StringEncodedDecimal>,
    #[serde(rename = "insiderPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_pct: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub insiders: i64,
    #[serde(rename = "sniperPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sniper_pct: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub snipers: i64,
    #[serde(rename = "top10Pct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top10pct: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub total: i64,
    #[serde(rename = "traderPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trader_pct: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub traders: i64,
}

impl ScannerHolderInfo {
    pub fn builder() -> ScannerHolderInfoBuilder {
        <ScannerHolderInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerHolderInfoBuilder {
    bundler_pct: Option<StringEncodedDecimal>,
    bundlers: Option<i64>,
    dev_pct: Option<StringEncodedDecimal>,
    insider_pct: Option<StringEncodedDecimal>,
    insiders: Option<i64>,
    sniper_pct: Option<StringEncodedDecimal>,
    snipers: Option<i64>,
    top10pct: Option<StringEncodedDecimal>,
    total: Option<i64>,
    trader_pct: Option<StringEncodedDecimal>,
    traders: Option<i64>,
}

impl ScannerHolderInfoBuilder {
    pub fn bundler_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.bundler_pct = Some(value);
        self
    }

    pub fn bundlers(mut self, value: i64) -> Self {
        self.bundlers = Some(value);
        self
    }

    pub fn dev_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.dev_pct = Some(value);
        self
    }

    pub fn insider_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.insider_pct = Some(value);
        self
    }

    pub fn insiders(mut self, value: i64) -> Self {
        self.insiders = Some(value);
        self
    }

    pub fn sniper_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.sniper_pct = Some(value);
        self
    }

    pub fn snipers(mut self, value: i64) -> Self {
        self.snipers = Some(value);
        self
    }

    pub fn top10pct(mut self, value: StringEncodedDecimal) -> Self {
        self.top10pct = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn trader_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.trader_pct = Some(value);
        self
    }

    pub fn traders(mut self, value: i64) -> Self {
        self.traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerHolderInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bundlers`](ScannerHolderInfoBuilder::bundlers)
    /// - [`insiders`](ScannerHolderInfoBuilder::insiders)
    /// - [`snipers`](ScannerHolderInfoBuilder::snipers)
    /// - [`total`](ScannerHolderInfoBuilder::total)
    /// - [`traders`](ScannerHolderInfoBuilder::traders)
    pub fn build(self) -> Result<ScannerHolderInfo, BuildError> {
        Ok(ScannerHolderInfo {
            bundler_pct: self.bundler_pct,
            bundlers: self
                .bundlers
                .ok_or_else(|| BuildError::missing_field("bundlers"))?,
            dev_pct: self.dev_pct,
            insider_pct: self.insider_pct,
            insiders: self
                .insiders
                .ok_or_else(|| BuildError::missing_field("insiders"))?,
            sniper_pct: self.sniper_pct,
            snipers: self
                .snipers
                .ok_or_else(|| BuildError::missing_field("snipers"))?,
            top10pct: self.top10pct,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            trader_pct: self.trader_pct,
            traders: self
                .traders
                .ok_or_else(|| BuildError::missing_field("traders"))?,
        })
    }
}
