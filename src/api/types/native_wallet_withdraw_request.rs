pub use crate::prelude::*;

/// Prepare a native coin withdrawal from the managed wallet on SOL or RH.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NativeWalletWithdrawRequest {
    /// Native coin amount. Use at most 9 decimal places for SOL or 18 for RH.
    #[serde(with = "crate::core::number_serializers")]
    pub amount: f64,
    /// The withdrawal chain. Use `SOL` or `RH`.
    pub chain: Chain,
    /// Destination address on the selected chain.
    #[serde(rename = "destinationAddress")]
    pub destination_address: String,
    #[serde(rename = "fundingOperationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_operation_id: Option<String>,
    /// Set `true` to withdraw the native coin. `false` is rejected.
    #[serde(rename = "withdrawNative")]
    pub withdraw_native: bool,
}

impl NativeWalletWithdrawRequest {
    pub fn builder() -> NativeWalletWithdrawRequestBuilder {
        <NativeWalletWithdrawRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NativeWalletWithdrawRequestBuilder {
    amount: Option<f64>,
    chain: Option<Chain>,
    destination_address: Option<String>,
    funding_operation_id: Option<String>,
    withdraw_native: Option<bool>,
}

impl NativeWalletWithdrawRequestBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn destination_address(mut self, value: impl Into<String>) -> Self {
        self.destination_address = Some(value.into());
        self
    }

    pub fn funding_operation_id(mut self, value: impl Into<String>) -> Self {
        self.funding_operation_id = Some(value.into());
        self
    }

    pub fn withdraw_native(mut self, value: bool) -> Self {
        self.withdraw_native = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NativeWalletWithdrawRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](NativeWalletWithdrawRequestBuilder::amount)
    /// - [`chain`](NativeWalletWithdrawRequestBuilder::chain)
    /// - [`destination_address`](NativeWalletWithdrawRequestBuilder::destination_address)
    /// - [`withdraw_native`](NativeWalletWithdrawRequestBuilder::withdraw_native)
    pub fn build(self) -> Result<NativeWalletWithdrawRequest, BuildError> {
        Ok(NativeWalletWithdrawRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            destination_address: self
                .destination_address
                .ok_or_else(|| BuildError::missing_field("destination_address"))?,
            funding_operation_id: self.funding_operation_id,
            withdraw_native: self
                .withdraw_native
                .ok_or_else(|| BuildError::missing_field("withdraw_native"))?,
        })
    }
}
