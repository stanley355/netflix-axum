use std::env::{self, VarError};

pub enum Envs {
    HostAddress,
    DatabaseUrl,
    AppEnv,
    TrustedDomains,
    TmdbApiUrl,
    TmdbApiReadAccessToken,
    CacheCleanupCron,
    SentryDsn,
}

impl Envs {
    fn key(&self) -> &'static str {
        match self {
            Envs::HostAddress => "HOST_ADDRESS",
            Envs::DatabaseUrl => "DATABASE_URL",
            Envs::AppEnv => "APP_ENV",
            Envs::TrustedDomains => "TRUSTED_DOMAINS",
            Envs::TmdbApiUrl => "TMDB_API_URL",
            Envs::TmdbApiReadAccessToken => "TMDB_API_READ_ACCESS_TOKEN",
            Envs::CacheCleanupCron => "CACHE_CLEANUP_CRON",
            Envs::SentryDsn => "SENTRY_DSN",
        }
    }

    pub fn get(self) -> Result<String, VarError> {
        env::var(self.key())
    }
}
