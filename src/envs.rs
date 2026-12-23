use std::env::{self, VarError};

pub enum Envs {
    HostAddress,
    DatabaseUrl,
}

impl Envs {
    fn key(&self) -> &'static str {
        match self {
            Envs::HostAddress => "HOST_ADDRESS",
            Envs::DatabaseUrl => "DATABASE_URL",
        }
    }

    pub fn get(self) -> Result<String, VarError> {
        env::var(self.key())
    }
}
