use chrono::{Duration, NaiveDateTime, Utc};
use diesel::pg::upsert::{excluded, on_constraint};
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

use crate::db::{DbPool, DbPoolExt};
use crate::schema::api_caches;

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = api_caches)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ApiCache {
    pub id: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub url: String,
    pub source: String,
    pub domain: String,
    pub path: String,
    pub query: String,
    pub json_data: serde_json::Value,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = api_caches)]
pub struct NewApiCache<'a> {
    pub source: &'a str,
    pub domain: &'a str,
    pub path: &'a str,
    pub query: &'a str,
    pub url: &'a str,
    pub json_data: &'a serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct ApiCacheFilter<'a> {
    pub source: Option<&'a str>,
    pub domain: Option<&'a str>,
    pub path: Option<&'a str>,
    pub query: Option<&'a str>,
    pub url: Option<&'a str>,
}

impl DbPoolExt for ApiCache {}

impl ApiCache {
    pub async fn create(pool: &DbPool, new_cache: &NewApiCache<'_>) -> QueryResult<Self> {
        let mut conn = match pool.get().await {
            Ok(connection) => connection,
            Err(e) => return Err(Self::deadpool_to_diesel_error(e)),
        };

        diesel::insert_into(api_caches::table)
            .values(new_cache)
            .on_conflict(on_constraint("uniq_api_caches_key"))
            .do_update()
            .set((
                api_caches::url.eq(excluded(api_caches::url)),
                api_caches::json_data.eq(excluded(api_caches::json_data)),
            ))
            .get_result(&mut conn)
            .await
    }

    pub async fn find_cache(pool: &DbPool, filter: &ApiCacheFilter<'_>) -> QueryResult<Self> {
        let mut conn = match pool.get().await {
            Ok(connection) => connection,
            Err(e) => return Err(Self::deadpool_to_diesel_error(e)),
        };

        let mut query = api_caches::table.into_boxed();

        if let Some(source) = filter.source {
            query = query.filter(api_caches::source.eq(source));
        }
        if let Some(domain) = filter.domain {
            query = query.filter(api_caches::domain.eq(domain));
        }
        if let Some(path) = filter.path {
            query = query.filter(api_caches::path.eq(path));
        }
        if let Some(q) = filter.query {
            query = query.filter(api_caches::query.eq(q));
        }
        if let Some(url) = filter.url {
            query = query.filter(api_caches::url.eq(url));
        }

        query.get_result(&mut conn).await
    }

    pub async fn delete_older_than(pool: &DbPool, max_age: Duration) -> QueryResult<usize> {
        let mut conn = match pool.get().await {
            Ok(connection) => connection,
            Err(e) => return Err(Self::deadpool_to_diesel_error(e)),
        };

        let cutoff: NaiveDateTime = (Utc::now() - max_age).naive_utc();

        diesel::delete(api_caches::table)
            .filter(api_caches::created_at.lt(cutoff))
            .execute(&mut conn)
            .await
    }
}
