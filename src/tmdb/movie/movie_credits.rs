use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MovieCredits {
    pub id: u64,
    pub cast: Vec<CastMember>,
    pub crew: Vec<CrewMember>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CastMember {
    pub adult: bool,
    /// 0 = not set, 1 = female, 2 = male, 3 = non-binary (nullable in responses).
    pub gender: Option<u8>,
    pub id: u64,
    pub known_for_department: Option<String>,
    pub name: String,
    pub original_name: String,
    pub popularity: f64,
    pub profile_path: Option<String>,
    pub cast_id: Option<u64>,
    pub character: String,
    pub credit_id: String,
    pub order: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CrewMember {
    pub adult: bool,
    /// 0 = not set, 1 = female, 2 = male, 3 = non-binary (nullable in responses).
    pub gender: Option<u8>,
    pub id: u64,
    pub known_for_department: Option<String>,
    pub name: String,
    pub original_name: String,
    pub popularity: f64,
    pub profile_path: Option<String>,
    pub credit_id: String,
    pub department: String,
    pub job: String,
}
