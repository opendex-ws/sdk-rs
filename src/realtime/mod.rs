//! Native synchronous runtime for the OpenDEX realtime WebSocket contract.
//!
//! This crate is the Rust reference runtime described by
//! `docs/realtime-contract.md` and `docs/live-rule-ir.md`. It owns one injected
//! [`Transport`], a [`Clock`], a registry of [`LiveRule`]s, and a synchronous
//! [`RealtimeSession`]. Async wrappers are intentionally out of scope: feed
//! inbound frames with [`RealtimeSession::receive`], drive timers with
//! [`RealtimeSession::advance_time`], and consume [`Subscription::events`]. The
//! optional `websocket` feature adds a blocking adapter that pumps frames from a
//! background socket thread.
//!
//! ```no_run
//! use opendex::realtime::{FakeTransport, RealtimeSession, SessionOptions};
//!
//! let transport = FakeTransport::new();
//! let mut session = RealtimeSession::new(SessionOptions::new(Box::new(transport))).unwrap();
//! let handle = session.subscribe("peg-prices");
//! session.receive(serde_json::json!({
//!     "type": "subscribed",
//!     "topic": "peg-prices",
//!     "subId": "s1",
//!     "requestId": handle.request_id().unwrap(),
//! }));
//! ```

#![allow(clippy::result_large_err)] // RealtimeError is intentionally unboxed.

pub mod canonical;
pub mod clock;
pub mod errors;
pub mod protocol;
pub mod rest_operations_generated;
pub mod rules;
pub mod session;
pub mod standard_rules;
pub mod topics_generated;
pub mod transport;
pub mod typed_rows;
pub mod typed_rows_generated;
pub mod types_generated;

#[cfg(feature = "websocket")]
pub mod websocket;

pub use self::canonical::deep_equal;
pub use self::clock::{Clock, ManualClock, SystemClock};
pub use self::errors::{is_cursor_reason, map_reason, ErrorCategory, ErrorCode, RealtimeError};
pub use self::protocol::{AckWindow, Frame};
pub use self::rules::{
    apply_rule_event, apply_rule_operation, canonical_rule_state, delivery_kind, row_key,
    seed_rule_state, seed_rule_state_selected, snapshot_key, DeliveryKind, LiveRule,
    OverflowPolicy, ReducerOperation, ResyncReason, ResyncStrategy, RuleAuth, RuleDelivery,
    RuleOperation, RuleRegistry, RuleResync, RuleState, StateKind,
};
pub use self::session::{
    AuthReason, AuthState, BatchDiagnostics, Diagnostics, EventReceiver, LivenessState,
    RealtimeBatch, RealtimeEvent, RealtimeSession, SessionConfig, SessionOptions, SessionState,
    SnapshotFetch, SnapshotFetchContext, SnapshotRequest, SnapshotSelect, SnapshotSubscribeOptions,
    SubscribeRequest, Subscription, SubscriptionStatus, SystemEventReceiver, SystemSubscription,
    TokenProvider, TopicAuth, TopicMetadata, PROTOCOL_VERSION,
};
pub use self::standard_rules::standard_rules;
pub use self::topics_generated::*;
pub use self::transport::{FakeTransport, Transport, TransportError};
pub use self::typed_rows::{ManagedState, TypedRowsState};
pub use self::types_generated::*;

#[cfg(feature = "websocket")]
pub use self::websocket::{InboundMessage, InboundReceiver, WebSocketTransport};
