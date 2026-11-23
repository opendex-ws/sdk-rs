pub use crate::prelude::*;

/// Per-bot execution limits. Every field is optional; an absent or `null`
/// field applies no limit for that dimension. A signal fires a buy only when
/// every configured limit passes; skipped signals are written to the bot's
/// logs with the limiting dimension and the current numbers.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotLimits {
    /// Minimum seconds between this bot's buys, from 1 through 604800 (7 days).
    #[serde(rename = "cooldownSecs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown_secs: Option<i64>,
    /// Rolling 24-hour buy-notional budget in USD. Counts committed buys
    /// (pending, submitted, and confirmed); aborted and failed buys do not
    /// count.
    #[serde(rename = "dailySpendUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub daily_spend_usd: Option<f64>,
    /// Total buy-notional budget in USD measured since `lifetimeSince`.
    /// Reset the window with `resetLifetimeSpend` on update.
    #[serde(rename = "lifetimeSpendUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub lifetime_spend_usd: Option<f64>,
    /// Maximum open exposure in USD: the buy cost basis of the bot's
    /// currently open positions.
    #[serde(rename = "maxExposureUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_exposure_usd: Option<f64>,
    /// Maximum concurrent bot positions, from 1 through 1000. Counts every
    /// bot-attributed trade that is not closed, failed, or cancelled —
    /// including trades whose only buys are still pending.
    #[serde(rename = "maxOpenPositions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_open_positions: Option<i64>,
}

impl BotLimits {
    pub fn builder() -> BotLimitsBuilder {
        <BotLimitsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotLimitsBuilder {
    cooldown_secs: Option<i64>,
    daily_spend_usd: Option<f64>,
    lifetime_spend_usd: Option<f64>,
    max_exposure_usd: Option<f64>,
    max_open_positions: Option<i64>,
}

impl BotLimitsBuilder {
    pub fn cooldown_secs(mut self, value: i64) -> Self {
        self.cooldown_secs = Some(value);
        self
    }

    pub fn daily_spend_usd(mut self, value: f64) -> Self {
        self.daily_spend_usd = Some(value);
        self
    }

    pub fn lifetime_spend_usd(mut self, value: f64) -> Self {
        self.lifetime_spend_usd = Some(value);
        self
    }

    pub fn max_exposure_usd(mut self, value: f64) -> Self {
        self.max_exposure_usd = Some(value);
        self
    }

    pub fn max_open_positions(mut self, value: i64) -> Self {
        self.max_open_positions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotLimits`].
    pub fn build(self) -> Result<BotLimits, BuildError> {
        Ok(BotLimits {
            cooldown_secs: self.cooldown_secs,
            daily_spend_usd: self.daily_spend_usd,
            lifetime_spend_usd: self.lifetime_spend_usd,
            max_exposure_usd: self.max_exposure_usd,
            max_open_positions: self.max_open_positions,
        })
    }
}
