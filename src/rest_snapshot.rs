//! REST-backed snapshot source for realtime bootstrap.
//!
//! Rules name an OpenAPI operation id; this source executes the generated REST
//! operation with the SDK's base URL, bearer token, API key, and headers.

use crate::realtime::rest_operations_generated::rest_operation;
use crate::realtime::{
    ErrorCategory, ErrorCode, RealtimeError, SnapshotFetch, SnapshotFetchContext,
};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use reqwest::blocking::Client;
use serde_json::{Map, Value};
use std::sync::Arc;

/// Synchronous REST snapshot executor.
#[derive(Clone)]
pub struct RestSnapshotSource {
    base_url: String,
    token: Option<String>,
    api_key: Option<String>,
    headers: Vec<(String, String)>,
    client: Option<Client>,
}

impl RestSnapshotSource {
    pub fn new(
        base_url: impl Into<String>,
        token: Option<String>,
        api_key: Option<String>,
        headers: Vec<(String, String)>,
        client: Client,
    ) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token,
            api_key,
            headers,
            client: Some(client),
        }
    }

    /// Build a snapshot source without a blocking client.
    ///
    /// The blocking client is created only when a snapshot is fetched. This
    /// keeps constructing [`crate::sdk::OpenDexSdk`] safe inside an async
    /// runtime.
    pub fn without_client(
        base_url: impl Into<String>,
        token: Option<String>,
        api_key: Option<String>,
        headers: Vec<(String, String)>,
    ) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token,
            api_key,
            headers,
            client: None,
        }
    }

    fn http_client(&self) -> Client {
        self.client.clone().unwrap_or_else(Client::new)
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

        let client = self.http_client();
        let mut request = client
            .request(
                operation.method.parse().unwrap_or(reqwest::Method::GET),
                format!("{}{}", self.base_url, path),
            )
            .query(&query)
            .headers(self.headers.iter().fold(
                reqwest::header::HeaderMap::new(),
                |mut map, (name, value)| {
                    if let (Ok(name), Ok(value)) = (
                        reqwest::header::HeaderName::try_from(name.as_str()),
                        reqwest::header::HeaderValue::try_from(value.as_str()),
                    ) {
                        map.insert(name, value);
                    }
                    map
                },
            ));
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        if let Some(api_key) = &self.api_key {
            request = request.header("X-API-Key", api_key);
        }
        if operation.body {
            let body: Map<String, Value> = merged
                .into_iter()
                .filter(|(key, _)| !operation.query_params.contains(&key.as_str()))
                .collect();
            request = request.json(&Value::Object(body));
        }

        let response = request.send().map_err(|error| {
            RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                .with_message(format!("snapshot {operation_id} request failed: {error}"))
        })?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().unwrap_or_default();
            return Err(
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed).with_message(
                    format!("snapshot {operation_id} failed with {status}: {body}"),
                ),
            );
        }
        response.json::<Value>().map_err(|error| {
            RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed).with_message(
                format!("snapshot {operation_id} returned invalid JSON: {error}"),
            )
        })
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
