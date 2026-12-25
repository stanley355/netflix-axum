use serde::Serialize;

pub trait ApiQuery: Serialize {
    fn to_query_string(&self) -> Result<String, serde_qs::Error>
    where
        Self: Sized,
    {
        serde_qs::to_string(self)
    }
}
