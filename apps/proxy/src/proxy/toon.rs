use crate::detection::result::DetectionResult;
use crate::toon::{ToonConfig, ToonFormatter};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Query parameters for TOON endpoint
#[derive(Debug, Deserialize)]
pub struct ToonQueryParams {
    /// Output format: default, compact, pretty
    #[serde(default)]
    format: String,
    /// Enable key folding
    #[serde(default)]
    key_folding: Option<bool>,
    /// Flatten depth for key folding
    #[serde(default)]
    flatten_depth: Option<usize>,
}

/// TOON endpoint response
#[derive(Debug, Serialize)]
pub struct ToonResponse {
    /// TOON formatted output
    pub toon: String,
    /// Format version
    pub format_version: String,
}

/// Convert detection result to TOON format
pub async fn toon_endpoint(
    State(_state): State<Arc<()>>,
    Query(params): Query<ToonQueryParams>,
    Json(result): Json<DetectionResult>,
) -> Result<Response, ToonError> {
    let config = match params.format.as_str() {
        "compact" => ToonConfig::compact(),
        "pretty" => ToonConfig::pretty(),
        _ => {
            let mut cfg = ToonConfig::default();
            if let Some(enabled) = params.key_folding {
                cfg = cfg.with_key_folding(enabled);
            }
            if let Some(depth) = params.flatten_depth {
                cfg = cfg.with_flatten_depth(depth);
            }
            cfg
        }
    };

    let formatter = ToonFormatter::with_config(config);
    let toon_string = formatter.format(result).map_err(ToonError::Serialization)?;

    let response = ToonResponse {
        toon: toon_string,
        format_version: "1.0".to_string(),
    };

    Ok(Json(response).into_response())
}

/// TOON endpoint errors
#[derive(Debug, thiserror::Error)]
pub enum ToonError {
    #[error("Serialization failed: {0}")]
    Serialization(#[from] anyhow::Error),
}

impl IntoResponse for ToonError {
    fn into_response(self) -> Response {
        let status = match self {
            ToonError::Serialization(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = serde_json::json!({
            "error": self.to_string(),
        });

        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::entity::PIIEntity;
    use crate::detection::result::{DetectionMetadata, DetectionResult};
    use crate::detection::types::PIIType;
    use std::time::Duration;

    #[test]
    fn test_toon_query_params_default() {
        let params = ToonQueryParams {
            format: "default".to_string(),
            key_folding: None,
            flatten_depth: None,
        };
        assert_eq!(params.format, "default");
    }

    #[test]
    fn test_toon_response_creation() {
        let response = ToonResponse {
            toon: "test toon output".to_string(),
            format_version: "1.0".to_string(),
        };
        assert_eq!(response.format_version, "1.0");
    }
}
