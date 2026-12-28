use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tv {
    pub adult: bool,
    pub backdrop_path: Option<String>,
    pub id: u64,
    pub name: String,
    pub original_language: String,
    pub original_name: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub media_type: String,
    pub genre_ids: Vec<u64>,
    pub popularity: f64,
    pub first_air_date: String,
    pub vote_average: f64,
    pub vote_count: u64,
    pub origin_country: Vec<String>,
}
