use serde::{Deserialize, Serialize};

use crate::api_query::ApiQuery;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonDetailQuery {
    /// Comma-separated list of sub-requests within the person namespace (up to 20 items).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub append_to_response: Option<String>,

    /// ISO 639-1 / IETF language tag (defaults to `en-US` on TMDB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl ApiQuery for PersonDetailQuery {}
