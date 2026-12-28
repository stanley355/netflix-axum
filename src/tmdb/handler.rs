use axum::{
    Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};

use super::{model, model::TmdbApi, movie, person, query, trending, tv};
use crate::{
    db::DbPool,
    middlewares::{AxumResponse, JsonResponse},
};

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

async fn list_popular_movies(
    State(pool): State<DbPool>,
    Query(query): Query<movie::MovieListQuery>,
) -> AxumResponse<model::Pagination<movie::Movie>> {
    match TmdbApi::PopularMovie.find_cache(&pool, &query).await {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<movie::Movie> = match TmdbApi::PopularMovie.get(&query).await {
        Ok(data) => data,
        Err(err) => {
            return JsonResponse::send(
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
                Some(err.to_string()),
            );
        }
    };

    match TmdbApi::PopularMovie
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

async fn list_top_rated_movies(
    State(pool): State<DbPool>,
    Query(query): Query<movie::MovieListQuery>,
) -> AxumResponse<model::Pagination<movie::Movie>> {
    match TmdbApi::TopRatedMovie.find_cache(&pool, &query).await {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<movie::Movie> = match TmdbApi::TopRatedMovie.get(&query).await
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

    match TmdbApi::TopRatedMovie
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

async fn movie_detail(
    State(pool): State<DbPool>,
    Path(movie_id): Path<u64>,
    Query(query): Query<movie::MovieDetailQuery>,
) -> AxumResponse<movie::MovieDetail> {
    match TmdbApi::MovieDetail(movie_id)
        .find_cache(&pool, &query)
        .await
    {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: movie::MovieDetail = match TmdbApi::MovieDetail(movie_id).get(&query).await {
        Ok(data) => data,
        Err(err) => {
            return JsonResponse::send(
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
                Some(err.to_string()),
            );
        }
    };

    match TmdbApi::MovieDetail(movie_id)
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

async fn movie_credits(
    State(pool): State<DbPool>,
    Path(movie_id): Path<u64>,
    Query(query): Query<query::LanguageQuery>,
) -> AxumResponse<movie::MovieCredits> {
    match TmdbApi::MovieCredits(movie_id)
        .find_cache(&pool, &query)
        .await
    {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: movie::MovieCredits = match TmdbApi::MovieCredits(movie_id).get(&query).await {
        Ok(data) => data,
        Err(err) => {
            return JsonResponse::send(
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
                Some(err.to_string()),
            );
        }
    };

    match TmdbApi::MovieCredits(movie_id)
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

async fn trending(
    State(pool): State<DbPool>,
    Path(time_window): Path<String>,
    Query(query): Query<query::LanguageQuery>,
) -> AxumResponse<model::Pagination<trending::Trending>> {
    match TmdbApi::Trending(time_window.clone())
        .find_cache(&pool, &query)
        .await
    {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<trending::Trending> =
        match TmdbApi::Trending(time_window.clone()).get(&query).await {
            Ok(data) => data,
            Err(err) => {
                return JsonResponse::send(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    None,
                    Some(err.to_string()),
                );
            }
        };

    match TmdbApi::Trending(time_window)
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

async fn trending_movies(
    State(pool): State<DbPool>,
    Path(time_window): Path<String>,
    Query(query): Query<query::LanguageQuery>,
) -> AxumResponse<model::Pagination<movie::Movie>> {
    match TmdbApi::TrendingMovie(time_window.clone())
        .find_cache(&pool, &query)
        .await
    {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<movie::Movie> =
        match TmdbApi::TrendingMovie(time_window.clone())
            .get(&query)
            .await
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

    match TmdbApi::TrendingMovie(time_window)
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

async fn trending_tv(
    State(pool): State<DbPool>,
    Path(time_window): Path<String>,
    Query(query): Query<query::LanguageQuery>,
) -> AxumResponse<model::Pagination<tv::Tv>> {
    match TmdbApi::TrendingTv(time_window.clone())
        .find_cache(&pool, &query)
        .await
    {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<tv::Tv> =
        match TmdbApi::TrendingTv(time_window.clone()).get(&query).await {
            Ok(data) => data,
            Err(err) => {
                return JsonResponse::send(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    None,
                    Some(err.to_string()),
                );
            }
        };

    match TmdbApi::TrendingTv(time_window)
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

async fn movie_recommendations(
    State(pool): State<DbPool>,
    Path(movie_id): Path<u64>,
    Query(query): Query<query::LanguageQuery>,
) -> AxumResponse<model::Pagination<movie::Movie>> {
    match TmdbApi::MovieRecommendations(movie_id)
        .find_cache(&pool, &query)
        .await
    {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<movie::Movie> =
        match TmdbApi::MovieRecommendations(movie_id).get(&query).await {
            Ok(data) => data,
            Err(err) => {
                return JsonResponse::send(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    None,
                    Some(err.to_string()),
                );
            }
        };

    match TmdbApi::MovieRecommendations(movie_id)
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

async fn search_movie(
    State(pool): State<DbPool>,
    Query(query): Query<movie::SearchMovieQuery>,
) -> AxumResponse<model::Pagination<movie::Movie>> {
    match TmdbApi::SearchMovie.find_cache(&pool, &query).await {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: model::Pagination<movie::Movie> = match TmdbApi::SearchMovie.get(&query).await {
        Ok(data) => data,
        Err(err) => {
            return JsonResponse::send(
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
                Some(err.to_string()),
            );
        }
    };

    match TmdbApi::SearchMovie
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

async fn person_detail(
    State(pool): State<DbPool>,
    Path(person_id): Path<String>,
    Query(query): Query<person::PersonDetailQuery>,
) -> AxumResponse<person::PersonDetail> {
    match TmdbApi::PersonDetail(person_id.clone())
        .find_cache(&pool, &query)
        .await
    {
        Ok(res) => return JsonResponse::send(StatusCode::OK, Some(res), None),
        Err(_) => (),
    };

    let tmdb_data: person::PersonDetail =
        match TmdbApi::PersonDetail(person_id.clone()).get(&query).await {
            Ok(data) => data,
            Err(err) => {
                return JsonResponse::send(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    None,
                    Some(err.to_string()),
                );
            }
        };

    match TmdbApi::PersonDetail(person_id)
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
    Router::new()
        .route("/discover/movie", get(discover_movie))
        .route("/movie/popular", get(list_popular_movies))
        .route("/movie/top_rated", get(list_top_rated_movies))
        .route("/movie/{movie_id}", get(movie_detail))
        .route("/movie/{movie_id}/credits", get(movie_credits))
        .route(
            "/movie/{movie_id}/recommendations",
            get(movie_recommendations),
        )
        .route("/trending/all/{time_window}", get(trending))
        .route("/trending/movie/{time_window}", get(trending_movies))
        .route("/trending/tv/{time_window}", get(trending_tv))
        .route("/search/movie", get(search_movie))
        .route("/person/{person_id}", get(person_detail))
}
