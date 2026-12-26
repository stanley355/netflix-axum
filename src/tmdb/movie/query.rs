use serde::{Deserialize, Serialize};

use crate::api_query::ApiQuery;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct DiscoverMovieQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification: Option<String>,
    #[serde(rename = "certification.gte", skip_serializing_if = "Option::is_none")]
    pub certification_gte: Option<String>,
    #[serde(rename = "certification.lte", skip_serializing_if = "Option::is_none")]
    pub certification_lte: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification_country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_adult: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_video: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_release_year: Option<i32>,
    #[serde(
        rename = "primary_release_date.gte",
        skip_serializing_if = "Option::is_none"
    )]
    pub primary_release_date_gte: Option<String>,
    #[serde(
        rename = "primary_release_date.lte",
        skip_serializing_if = "Option::is_none"
    )]
    pub primary_release_date_lte: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(rename = "release_date.gte", skip_serializing_if = "Option::is_none")]
    pub release_date_gte: Option<String>,
    #[serde(rename = "release_date.lte", skip_serializing_if = "Option::is_none")]
    pub release_date_lte: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    #[serde(rename = "vote_average.gte", skip_serializing_if = "Option::is_none")]
    pub vote_average_gte: Option<f64>,
    #[serde(rename = "vote_average.lte", skip_serializing_if = "Option::is_none")]
    pub vote_average_lte: Option<f64>,
    #[serde(rename = "vote_count.gte", skip_serializing_if = "Option::is_none")]
    pub vote_count_gte: Option<f64>,
    #[serde(rename = "vote_count.lte", skip_serializing_if = "Option::is_none")]
    pub vote_count_lte: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watch_region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_cast: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_companies: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_crew: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_genres: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_keywords: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_origin_country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_original_language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_people: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_release_type: Option<String>,
    #[serde(rename = "with_runtime.gte", skip_serializing_if = "Option::is_none")]
    pub with_runtime_gte: Option<i32>,
    #[serde(rename = "with_runtime.lte", skip_serializing_if = "Option::is_none")]
    pub with_runtime_lte: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_watch_monetization_types: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_watch_providers: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub without_companies: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub without_genres: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub without_keywords: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub without_watch_providers: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
}

impl ApiQuery for DiscoverMovieQuery {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovieListQuery {
    /// ISO 639-1 language tag (defaults to `"en-US"` on TMDb).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    /// Page number to fetch (defaults to `1` on TMDb).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,

    /// ISO 3166-1 country/region code used to filter release dates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

impl ApiQuery for MovieListQuery {}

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
pub struct MovieLanguageQuery {
    /// ISO 639-1 / BCP-47 language tag (defaults to `"en-US"` on TMDB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl ApiQuery for MovieLanguageQuery {}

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
