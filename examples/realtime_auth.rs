//! Auth lifecycle.
//!
//! Run:
//!   cargo run --example auth

use opendex::realtime::{FakeTransport, ManualClock, RealtimeSession, SessionOptions};
use serde_json::json;

fn main() {
    let transport = FakeTransport::new();
    let options =
        SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
            .with_standard_rules();
    let mut session = RealtimeSession::new(options).expect("session");

    // Manual token auth. The call sends the frame; auth state advances when
    // auth_success arrives on the receive loop.
    session.auth("jwt-token").expect("auth");
    session.receive(json!({"type": "auth_success", "userId": "user-1"}));
    let diagnostics = session.diagnostics();
    println!(
        "after auth {} {:?}",
        diagnostics.auth_state, diagnostics.auth_user_id
    );

    // Or let the session fetch tokens on connect/reconnect:
    //   SessionOptions::new(...).with_token_provider(Arc::new(TokenStore))

    session.deauth().expect("deauth");
    let unauth = transport
        .sent_frames()
        .last()
        .cloned()
        .expect("unauth frame");
    let request_id = unauth.get("requestId").cloned().unwrap_or_default();
    session.receive(json!({"type": "unauth_success", "requestId": request_id}));
    println!("after deauth {}", session.diagnostics().auth_state);
    session.close();
}
