use crate::api_query::ApiQuery;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct DiscoverQuery {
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

impl ApiQuery for DiscoverQuery {}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListQuery {
    /// ISO 639-1 language tag (defaults to `"en-US"` on TMDb).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    /// Page number to fetch (defaults to `1` on TMDb).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,

    /// ISO 3166-1 country/region code used to filter release dates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>, // TV endpoints dont have region
}

impl ApiQuery for ListQuery {}
