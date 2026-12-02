//! A credential check for Modal Shared Endpoints. The OpenCode server still owns the
//! active credential and the catalog used by sessions.

use std::{fmt, time::Duration};

use serde::Deserialize;

use crate::{client::Server, wire_error::WireKind};

pub const ID: &str = "modal";
pub const BASE_URL: &str = "https://inference.us-west.modal.direct/v1";

/// A value carried by Connect requests and events. Debug output must never expose it.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckError {
    Missing,
    Invalid,
    Unauthorized,
    Forbidden,
    Unreachable,
    Timeout,
    Response,
    Http(u16),
    Cancelled,
}

#[derive(Deserialize)]
struct Catalog {
    data: Vec<serde_json::Value>,
}

/// Validate the documented combined proxy token and list endpoint IDs. The caller supplies
/// the base URL so the same check can be exercised against a local HTTP server.
pub fn check_models(
    base_url: &str,
    secret: &Secret,
    timeout: Duration,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<String>, CheckError> {
    let key = secret.expose().trim();
    if cancelled() {
        return Err(CheckError::Cancelled);
    }
    if key.is_empty() {
        return Err(CheckError::Missing);
    }
    let valid = key.split_once('.').is_some_and(|(id, secret)| {
        let component = |value: &str| {
            !value.is_empty()
                && value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        };
        id.strip_prefix("wk-").is_some_and(component)
            && secret.strip_prefix("ws-").is_some_and(component)
    });
    if !valid {
        return Err(CheckError::Invalid);
    }

    let response = Server::anonymous(base_url).exchange_with_limit(
        "GET",
        "/models",
        None,
        Some(timeout),
        &[("Authorization", &format!("Bearer {key}"))],
        2 << 20,
    );
    if cancelled() {
        return Err(CheckError::Cancelled);
    }
    let response = response.map_err(|e| match e.kind {
        WireKind::TimedOut => CheckError::Timeout,
        WireKind::TooLarge { .. } => CheckError::Response,
        _ => CheckError::Unreachable,
    })?;
    match response.status {
        200..=299 => {}
        401 => return Err(CheckError::Unauthorized),
        403 => return Err(CheckError::Forbidden),
        408 | 504 => return Err(CheckError::Timeout),
        status => return Err(CheckError::Http(status)),
    }
    let catalog: Catalog =
        serde_json::from_slice(&response.body).map_err(|_| CheckError::Response)?;
    let mut ids: Vec<_> = catalog
        .data
        .iter()
        .filter_map(|row| row.get("id").and_then(serde_json::Value::as_str))
        .filter(|id| !id.trim().is_empty())
        .map(str::to_owned)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}
