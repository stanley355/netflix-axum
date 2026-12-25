use serde::{Deserialize, Serialize};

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
//
// const TMDB_DISCOVER_MOVIE_URL: &str = "https://api.themoviedb.org/3/discover/movie";
// impl Movie {
//     /// Calls the TMDB Discover Movie endpoint using a Bearer read-access token.
//     pub async fn discover_movies(
//         client: &reqwest::Client,
//         bearer_token: &str,
//         params: &DiscoverMovieParams,
//     ) -> Result<Pagination<Vec<Movie>>, reqwest::Error> {
//         let response = client
//             .get(TMDB_DISCOVER_MOVIE_URL)
//             .bearer_auth(bearer_token)
//             .header(reqwest::header::ACCEPT, "application/json")
//             .query(params)
//             .send()
//             .await?
//             .error_for_status()?;
//
//         response.json().await
//     }
// }
