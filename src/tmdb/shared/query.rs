use crate::api_query::ApiQuery;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageQuery {
    /// ISO 639-1 / BCP-47 language tag (defaults to `"en-US"` on TMDB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl ApiQuery for LanguageQuery {}
