//! REST-backed snapshot source for realtime bootstrap.
//!
//! Rules name an OpenAPI operation id; this source executes the generated REST
//! operation with the SDK's base URL, bearer token, API key, headers, timeout,
//! retries, and error mapping.
//!
//! The realtime session is synchronous, so `fetch` is synchronous. The actual
//! HTTP call runs on a dedicated Tokio runtime thread. That keeps the caller
//! from nesting runtimes (the old `reqwest::blocking` path panicked when used
//! inside an async runtime) and avoids constructing a blocking client at all.

use crate::core::HttpClient;
use crate::realtime::rest_operations_generated::rest_operation;
use crate::realtime::{
    ErrorCategory, ErrorCode, RealtimeError, SnapshotFetch, SnapshotFetchContext,
};
use crate::ClientConfig;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use reqwest::blocking::Client;
use reqwest::Method;
use serde_json::{Map, Value};
use std::sync::{mpsc, Arc, OnceLock};
use std::thread;

struct SnapshotJob {
    method: Method,
    path: String,
    body: Option<Value>,
    query: Vec<(String, String)>,
    reply: mpsc::Sender<Result<Value, String>>,
}

/// Synchronous REST snapshot executor backed by the generated async transport.
#[derive(Clone)]
pub struct RestSnapshotSource {
    http: Option<Arc<HttpClient>>,
    sender: Arc<OnceLock<mpsc::Sender<SnapshotJob>>>,
}

impl RestSnapshotSource {
    pub fn new(
        base_url: impl Into<String>,
        token: Option<String>,
        api_key: Option<String>,
        headers: Vec<(String, String)>,
        _client: Client,
    ) -> Self {
        let mut config = ClientConfig::default();
        config.base_url = base_url.into();
        config.token = token;
        config.api_key = api_key;
        config.custom_headers.extend(headers);
        Self::from_config(config)
    }

    /// Build a snapshot source from the same config as the REST client.
    pub fn from_config(config: ClientConfig) -> Self {
        match HttpClient::new(config) {
            Ok(http) => Self::from_http(http),
            Err(_) => Self {
                http: None,
                sender: Arc::new(OnceLock::new()),
            },
        }
    }

    /// Share the REST client's connection pool and configuration. The worker
    /// thread is started lazily on the first snapshot fetch.
    pub fn from_http(http: HttpClient) -> Self {
        Self {
            http: Some(Arc::new(http)),
            sender: Arc::new(OnceLock::new()),
        }
    }

    fn sender(&self) -> Result<&mpsc::Sender<SnapshotJob>, RealtimeError> {
        let Some(http) = &self.http else {
            return Err(
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message("snapshot HTTP client is not configured"),
            );
        };
        Ok(self.sender.get_or_init(|| {
            let (sender, receiver) = mpsc::channel::<SnapshotJob>();
            let http = Arc::clone(http);
            thread::Builder::new()
                .name("opendex-snapshot-http".into())
                .spawn(move || {
                    let runtime = match tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        Ok(runtime) => runtime,
                        Err(_) => return,
                    };
                    while let Ok(job) = receiver.recv() {
                        let result = runtime.block_on(async {
                            http.execute_request(
                                job.method,
                                &job.path,
                                job.body,
                                if job.query.is_empty() {
                                    None
                                } else {
                                    Some(job.query)
                                },
                                None,
                            )
                            .await
                        });
                        let _ = job.reply.send(result.map_err(|error| error.to_string()));
                    }
                })
                .expect("start snapshot HTTP worker");
            sender
        }))
    }

    pub fn fetch(
        &self,
        operation_id: Option<&str>,
        params: &Value,
        context: &SnapshotFetchContext,
    ) -> Result<Value, RealtimeError> {
        let operation_id = operation_id.ok_or_else(|| {
            RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                .with_message("snapshot operation id is required")
        })?;
        let operation = rest_operation(operation_id).ok_or_else(|| {
            RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                .with_message(format!("unknown snapshot operation {operation_id}"))
        })?;

        let mut merged = Map::new();
        if let Value::Object(key_params) = &context.key_params {
            merged.extend(key_params.clone());
        }
        if let Value::Object(query) = params {
            merged.extend(query.clone());
        }
        if merged.get("cursor").is_none() {
            if let Some(value) = merged.remove("endCursor") {
                merged.insert("cursor".into(), value);
            }
        } else {
            merged.remove("endCursor");
        }

        let mut path = operation.path.to_string();
        for name in operation.path_params {
            let value = merged
                .remove(*name)
                .or_else(|| context.key_params.get(*name).cloned())
                .ok_or_else(|| {
                    RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                        .with_message(format!(
                            "snapshot {operation_id} is missing path param {name}"
                        ))
                })?;
            let raw = match &value {
                Value::String(value) => value.clone(),
                other => other.to_string(),
            };
            let encoded = utf8_percent_encode(&raw, NON_ALPHANUMERIC).to_string();
            path = path.replace(&format!("{{{name}}}"), &encoded);
        }

        let mut query = Vec::new();
        for name in operation.query_params {
            if let Some(value) = merged.get(*name) {
                if !value.is_null() {
                    query.push(((*name).to_string(), value_to_string(value)));
                }
            }
        }

        let body = if operation.body {
            let body: Map<String, Value> = merged
                .into_iter()
                .filter(|(key, _)| !operation.query_params.contains(&key.as_str()))
                .collect();
            Some(Value::Object(body))
        } else {
            None
        };

        let (reply, response) = mpsc::channel();
        self.sender()?
            .send(SnapshotJob {
                method: operation.method.parse().unwrap_or(Method::GET),
                path,
                body,
                query,
                reply,
            })
            .map_err(|_| {
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message(format!("snapshot {operation_id} worker is not running"))
            })?;
        match response.recv() {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(error)) => Err(RealtimeError::new(
                ErrorCategory::Resync,
                ErrorCode::SnapshotFailed,
            )
            .with_message(format!("snapshot {operation_id} failed: {error}"))),
            Err(_) => Err(
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message(format!("snapshot {operation_id} worker stopped")),
            ),
        }
    }

    /// Async callers can run the synchronous contract on Tokio's blocking pool
    /// instead of blocking an async worker thread.
    pub async fn fetch_async(
        &self,
        operation_id: Option<String>,
        params: Value,
        context: SnapshotFetchContext,
    ) -> Result<Value, RealtimeError> {
        let source = self.clone();
        tokio::task::spawn_blocking(move || {
            source.fetch(operation_id.as_deref(), &params, &context)
        })
        .await
        .map_err(|error| {
            RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                .with_message(format!("snapshot task failed: {error}"))
        })?
    }

    /// Wrap this source as a realtime snapshot fetcher.
    pub fn snapshot_fetch(self) -> SnapshotFetch {
        Arc::new(move |operation_id, params, context| self.fetch(operation_id, params, context))
    }
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        other => other.to_string(),
    }
}
