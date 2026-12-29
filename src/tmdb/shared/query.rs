use crate::api_query::ApiQuery;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageQuery {
    /// ISO 639-1 / BCP-47 language tag (defaults to `"en-US"` on TMDB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl ApiQuery for LanguageQuery {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchMultiQuery {
    /// Search text (required).
    pub query: String,

    /// Include adult results in the response (defaults to `false`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_adult: Option<bool>,

    /// ISO 639-1 / BCP 47 language code, e.g. `"en-US"` (defaults to `"en-US"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    /// Page number to fetch (defaults to `1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i32>,
}

impl ApiQuery for SearchMultiQuery {}
