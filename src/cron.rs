use chrono::Duration;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{error, info};

use crate::api_caches::ApiCache;
use crate::db::DbPool;
use crate::envs::Envs;

const DEFAULT_CACHE_TTL_HOURS: i64 = 12;

pub async fn start_cache_cleanup_job(
    pool: DbPool,
) -> Result<JobScheduler, Box<dyn std::error::Error>> {
    let schedule = Envs::CacheCleanupCron.get()?;
    let max_age = Duration::hours(DEFAULT_CACHE_TTL_HOURS);

    let scheduler = JobScheduler::new().await?;
    let job = Job::new_async(schedule.as_str(), move |_uuid, _lock| {
        Box::pin(prune_expired_caches(pool.clone(), max_age))
    })?;

    scheduler.add(job).await?;
    scheduler.start().await?;

    Ok(scheduler)
}

async fn prune_expired_caches(pool: DbPool, max_age: Duration) {
    match ApiCache::delete_older_than(&pool, max_age).await {
        Ok(deleted) => {
            info!(
                deleted,
                ttl_hours = max_age.num_hours(),
                "Pruned expired api_caches"
            );
        }
        Err(err) => {
            error!(%err, "Failed to prune expired api_caches");
            sentry::capture_message(
                &format!("api_caches cleanup failed: {err}"),
                sentry::Level::Error,
            );
        }
    }
}
