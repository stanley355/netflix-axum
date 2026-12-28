use reqwest;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::time::Instant;

use crate::{
    api_caches::{ApiCache, ApiCacheFilter, NewApiCache},
    api_query::ApiQuery,
    db::DbPool,
    envs::Envs,
    utils::build_url,
};

#[derive(Debug, Clone)]
pub(super) enum TmdbApi {
    DiscoverMovie,
    PopularMovie,
    TopRatedMovie,
    MovieDetail(u64),
    MovieCredits(u64),
    TvCredits(u64),
    MovieRecommendations(u64),
    Trending(String),
    TrendingMovie(String),
    TrendingTv(String),
    SearchMovie,
    PersonDetail(u64),
    TvDetail(u64),
    TvSeasonDetail(u64, u64),
    TvEpisodeDetail(u64, u64, u64),
}

impl TmdbApi {
    pub(super) fn get_path(self) -> String {
        match self {
            TmdbApi::DiscoverMovie => "/3/discover/movie".to_string(),
            TmdbApi::PopularMovie => "/3/movie/popular".to_string(),
            TmdbApi::TopRatedMovie => "/3/movie/top_rated".to_string(),
            TmdbApi::MovieDetail(movie_id) => format!("/3/movie/{movie_id}"),
            TmdbApi::MovieCredits(movie_id) => format!("/3/movie/{movie_id}/credits"),
            TmdbApi::TvCredits(series_id) => format!("/3/tv/{series_id}/credits"),
            TmdbApi::MovieRecommendations(movie_id) => {
                format!("/3/movie/{movie_id}/recommendations")
            }
            TmdbApi::Trending(time_window) => format!("/3/trending/all/{time_window}"),
            TmdbApi::TrendingMovie(time_window) => format!("/3/trending/movie/{time_window}"),
            TmdbApi::TrendingTv(time_window) => format!("/3/trending/tv/{time_window}"),
            TmdbApi::SearchMovie => "/3/search/movie".to_string(),
            TmdbApi::PersonDetail(person_id) => format!("/3/person/{person_id}"),
            TmdbApi::TvDetail(series_id) => format!("/3/tv/{series_id}"),
            TmdbApi::TvSeasonDetail(series_id, season_number) => {
                format!("/3/tv/{series_id}/season/{season_number}")
            }
            TmdbApi::TvEpisodeDetail(series_id, season_number, episode_number) => {
                format!("/3/tv/{series_id}/season/{season_number}/episode/{episode_number}")
            }
        }
    }

    //     pub(super) async fn get<Q: Serialize, R: DeserializeOwned>(
    //         self,
    //         query: &Q,
    //     ) -> Result<R, reqwest::Error> {
    //         let client = reqwest::Client::new();
    //         let path = self.get_path();
    //         let base_url = Envs::TmdbApiUrl.get().expect("missing TMDB_API_URL");
    //         let api_key = Envs::TmdbApiReadAccessToken
    //             .get()
    //             .expect("missing TMDB_API_READ_ACCESS_TOKEN");
    //         let url = format!("{base_url}{path}");
    //         let response = client
    //             .get(url)
    //             .bearer_auth(api_key)
    //             .header(reqwest::header::ACCEPT, "application/json")
    //             .query(query)
    //             .send()
    //             .await?
    //             .error_for_status()?;
    //
    //         return response.json().await;
    //     }

    pub(super) async fn get<Q: Serialize, R: DeserializeOwned>(
        self,
        query: &Q,
    ) -> Result<R, reqwest::Error> {
        let client = reqwest::Client::new();
        let path = self.get_path();
        let base_url = Envs::TmdbApiUrl.get().expect("missing TMDB_API_URL");
        let api_key = Envs::TmdbApiReadAccessToken
            .get()
            .expect("missing TMDB_API_READ_ACCESS_TOKEN");
        let url = format!("{base_url}{path}");

        let started = Instant::now();
        tracing::debug!(%path, %url, "sending TMDB request");

        let response = match client
            .get(&url)
            .bearer_auth(api_key)
            .header(reqwest::header::ACCEPT, "application/json")
            .query(query)
            .send()
            .await
        {
            Ok(res) => res,
            Err(err) => {
                tracing::error!(%path, elapsed_ms = started.elapsed().as_millis(), ?err, "TMDB request failed");
                return Err(err);
            }
        };

        let status = response.status();
        let response = match response.error_for_status() {
            Ok(res) => res,
            Err(err) => {
                tracing::warn!(
                    %path,
                    status = status.as_u16(),
                    elapsed_ms = started.elapsed().as_millis(),
                    ?err,
                    "TMDB returned non-success status"
                );
                return Err(err);
            }
        };

        let parsed = response.json::<R>().await;
        match &parsed {
            Ok(_) => tracing::info!(
                %path,
                status = status.as_u16(),
                elapsed_ms = started.elapsed().as_millis(),
                "TMDB request succeeded"
            ),
            Err(err) => tracing::error!(
                %path,
                status = status.as_u16(),
                elapsed_ms = started.elapsed().as_millis(),
                ?err,
                "failed to deserialize TMDB JSON response"
            ),
        }

        parsed
    }

    pub(super) async fn find_cache<Q, R>(
        self,
        pool: &DbPool,
        query: &Q,
    ) -> Result<R, Box<dyn std::error::Error>>
    where
        Q: Serialize + ApiQuery,
        R: Serialize + DeserializeOwned,
    {
        let domain = Envs::TmdbApiUrl.get().map_err(|e| e.to_string())?;
        let query_string = query.to_query_string().map_err(|e| e.to_string())?;

        let filter = ApiCacheFilter {
            source: Some("tmdb"),
            domain: Some(&domain),
            path: Some(&self.get_path()),
            query: Some(&query_string),
            url: None,
        };

        let cache = ApiCache::find_cache(pool, &filter).await?;

        serde_json::from_value::<R>(cache.json_data).map_err(Into::into)
    }

    pub(super) async fn create_cache<T, Q>(
        self,
        pool: &DbPool,
        data: T,
        query: &Q,
    ) -> Result<T, Box<dyn std::error::Error>>
    where
        T: Serialize + DeserializeOwned,
        Q: Serialize + ApiQuery,
    {
        let domain = Envs::TmdbApiUrl.get().map_err(|e| e.to_string())?;
        let path = self.get_path();
        let query_string = query.to_query_string().map_err(|e| e.to_string())?;
        let url = build_url(&domain, &path, &query_string);
        let json_data = serde_json::to_value(&data)?;

        let new_cache = NewApiCache {
            source: "tmdb",
            domain: &domain,
            path: &path,
            query: &query_string,
            url: &url,
            json_data: &json_data,
        };

        match ApiCache::create(pool, &new_cache).await {
            Ok(_) => Ok(data),
            Err(err) => {
                eprintln!("Error in create_cache: {url}");
                eprintln!("Error in create_cache: {err}");
                Ok(data)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination<T> {
    pub page: u64,
    pub results: Vec<T>,
    pub total_pages: u64,
    pub total_results: u64,
}
