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
    let path = TmdbApi::DiscoverMovie.get_path();
    match TmdbApi::get(path, &query).await {
        Ok(res) => JsonResponse::send(StatusCode::OK, Some(res), None),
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
