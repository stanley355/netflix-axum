use diesel_async::{
    AsyncPgConnection,
    pooled_connection::{AsyncDieselConnectionManager, deadpool},
};

use crate::envs::Envs;

pub type DbPool = deadpool::Pool<AsyncPgConnection>;

pub async fn build_db_pool() -> Result<DbPool, Box<dyn std::error::Error>> {
    let url = Envs::DatabaseUrl.get()?;
    let config = AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(url);
    let pool = deadpool::Pool::builder(config).build()?;
    Ok(pool)
}

pub trait DbPoolExt {
    fn deadpool_to_diesel_error(e: deadpool::PoolError) -> diesel::result::Error {
        diesel::result::Error::DatabaseError(
            diesel::result::DatabaseErrorKind::Unknown,
            Box::new(e.to_string()),
        )
    }
}
