use reqwest;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::envs::Envs;

#[derive(Debug, Clone)]
pub(super) enum TmdbApi {
    DiscoverMovie,
}

impl TmdbApi {
    pub(super) fn get_path(self) -> &'static str {
        match self {
            TmdbApi::DiscoverMovie => "/3/discover/movie",
        }
    }

    pub(super) async fn get<Q: Serialize, R: DeserializeOwned>(
        path: &'static str,
        query: &Q,
    ) -> Result<R, reqwest::Error> {
        let client = reqwest::Client::new();
        let base_url = Envs::TmdbApiUrl.get().expect("missing TMDB_API_URL");
        let api_key = Envs::TmdbApiReadAccessToken
            .get()
            .expect("missing TMDB_API_READ_ACCESS_TOKEN");
        let url = format!("{base_url}{path}");
        let response = client
            .get(url)
            .bearer_auth(api_key)
            .header(reqwest::header::ACCEPT, "application/json")
            .query(query)
            .send()
            .await?
            .error_for_status()?;

        return response.json().await;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination<T> {
    pub page: u64,
    pub results: Vec<T>,
    pub total_pages: u64,
    pub total_results: u64,
}
