use opendex::api::types::Chain;
use opendex::sdk::OpenDexSdk;
use opendex::withdrawals::ExactWalletWithdrawRequest;
use opendex::ApiClientBuilder;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

const ADDRESS: &str = "So11111111111111111111111111111111111111112";

fn spawn_server(body: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buffer = [0u8; 8192];
        let read = stream.read(&mut buffer).expect("read");
        let request = String::from_utf8_lossy(&buffer[..read]).to_string();
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(response.as_bytes()).expect("write");
        request
    });
    (format!("http://{address}"), handle)
}

#[tokio::test]
async fn exact_wallet_withdrawal_preserves_decimal_amount() {
    let (base_url, handle) = spawn_server(
        r#"{"transactionToSign":"tx","sourceAddress":"src","signatureModel":"server"}"#,
    );
    let sdk = OpenDexSdk::new(base_url, "jwt", "key").expect("sdk");

    let prepared = sdk
        .prepare_wallet_withdrawal_exact(&ExactWalletWithdrawRequest::native(
            "0.123456789012345678",
            Chain::Rh,
            ADDRESS,
        ))
        .await
        .expect("prepare");
    assert_eq!(prepared.transaction_to_sign, "tx");

    let request = handle.join().expect("join");
    assert!(
        request.starts_with("POST /v2/user/wallets/withdraw "),
        "{request}"
    );
    assert!(
        request.contains("\"amount\":0.123456789012345678"),
        "{request}"
    );
    assert!(!request.contains("__OPENDEX_EXACT_AMOUNT__"), "{request}");
    assert!(request.contains("\"withdrawNative\":true"), "{request}");
    let lower = request.to_ascii_lowercase();
    assert!(lower.contains("authorization: bearer jwt"), "{request}");
    assert!(lower.contains("x-api-key: key"), "{request}");
}

#[tokio::test]
async fn exact_token_withdrawal_uses_token_address() {
    let (base_url, handle) = spawn_server(
        r#"{"transactionToSign":"tx","sourceAddress":"src","signatureModel":"server"}"#,
    );
    let sdk = OpenDexSdk::new(base_url, "", "").expect("sdk");

    sdk.prepare_wallet_withdrawal_exact(&ExactWalletWithdrawRequest::token(
        "1.25",
        Chain::Sol,
        ADDRESS,
        ADDRESS,
    ))
    .await
    .expect("prepare");

    let request = handle.join().expect("join");
    assert!(request.contains("\"tokenAddress\":\""), "{request}");
    assert!(request.contains(ADDRESS), "{request}");
    assert!(!request.contains("\"withdrawNative\""), "{request}");
}

#[tokio::test]
async fn exact_wallet_withdrawal_rejects_float_shape() {
    let sdk = OpenDexSdk::new("http://127.0.0.1:1", "", "").expect("sdk");
    let error = sdk
        .prepare_wallet_withdrawal_exact(&ExactWalletWithdrawRequest::native(
            "1e-9",
            Chain::Sol,
            ADDRESS,
        ))
        .await
        .expect_err("invalid amount");
    assert!(error.to_string().contains("invalid withdrawal amount"));
}

#[tokio::test]
async fn referral_create_withdrawal_posts_request() {
    let (base_url, handle) =
        spawn_server(r#"{"status":"pending","idempotencyKey":"idem-1","recipient":"recipient"}"#);
    let client = ApiClientBuilder::new(base_url)
        .token("jwt")
        .build()
        .expect("client");

    let response = client
        .referral_v_2
        .referral_create_withdrawal(&None, None)
        .await
        .expect("withdraw");
    assert_eq!(response.idempotency_key, "idem-1");

    let request = handle.join().expect("join");
    assert!(
        request.starts_with("POST /v2/referral/withdrawals "),
        "{request}"
    );
    // The idempotency key is part of the request payload now, not a
    // method argument, so only the route is asserted here.
}

#[tokio::test]
async fn with_token_rotates_without_rebuilding_the_caller() {
    let (base_url, handle) = spawn_server(
        r#"{"transactionToSign":"tx","sourceAddress":"src","signatureModel":"server"}"#,
    );
    let sdk = OpenDexSdk::new(base_url, "old", "key").expect("sdk");
    let rotated = sdk.with_token("new").expect("rotate");
    rotated
        .prepare_wallet_withdrawal_exact(&ExactWalletWithdrawRequest::native(
            "0.01",
            Chain::Sol,
            ADDRESS,
        ))
        .await
        .expect("prepare");
    let request = handle.join().expect("join");
    assert!(
        request
            .to_ascii_lowercase()
            .contains("authorization: bearer new"),
        "{request}"
    );
    assert!(!request.contains("Bearer old"), "{request}");
}
