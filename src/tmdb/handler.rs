use axum::{
    Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};

use super::model;
use super::movie;
use crate::middlewares::{AxumResponse, JsonResponse};
use crate::{db::DbPool, tmdb::model::TmdbApi};

async fn discover_movie(
    State(pool): State<DbPool>,
    Query(query): Query<movie::DiscoverMovieQuery>,
) -> AxumResponse<model::Pagination<movie::Movie>> {
    match TmdbApi::DiscoverMovie.find_cache(&pool, &query).await {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<movie::Movie> = match TmdbApi::DiscoverMovie.get(&query).await
    {
        Ok(data) => data,
        Err(err) => {
            return JsonResponse::send(
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
                Some(err.to_string()),
            );
        }
    };

    match TmdbApi::DiscoverMovie
        .create_cache(&pool, tmdb_data, &query)
        .await
    {
        Ok(data) => JsonResponse::send(StatusCode::OK, Some(data), None),
        Err(err) => JsonResponse::send(
            StatusCode::INTERNAL_SERVER_ERROR,
            None,
            Some(err.to_string()),
        ),
    }
}

pub fn routes() -> Router<DbPool> {
    Router::new().route("/discover/movie", get(discover_movie))
}
