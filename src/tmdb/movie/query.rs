use serde::{Deserialize, Serialize};

use crate::api_query::ApiQuery;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovieDetailQuery {
    /// Comma-separated list of endpoints within the movie namespace to append
    /// (up to 20 items, e.g. `"videos,images,credits"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub append_to_response: Option<String>,

    /// ISO 639-1 language code (defaults to `en-US` on TMDB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl ApiQuery for MovieDetailQuery {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchMovieQuery {
    /// Search query string (required).
    pub query: String,
    /// Include adult results in the search (defaults to `false` on TMDB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_adult: Option<bool>,
    /// ISO 639-1 language code (e.g., `"en-US"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Filter by primary release year.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_release_year: Option<u32>,
    /// Page number to fetch (defaults to `1` on TMDB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// ISO 3166-1 region code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Filter by release year.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<u32>,
}

impl ApiQuery for SearchMovieQuery {}
