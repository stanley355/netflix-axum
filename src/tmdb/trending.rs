use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trending {
    pub adult: bool,
    pub backdrop_path: Option<String>,
    pub genre_ids: Vec<u64>,
    pub id: u64,
    pub name: Option<String>,
    pub original_language: String,
    pub original_title: Option<String>,
    pub original_name: Option<String>,
    pub overview: String,
    pub popularity: f64,
    pub poster_path: Option<String>,
    pub release_date: Option<String>,   // if movie
    pub first_air_date: Option<String>, // if tv
    pub title: Option<String>,
    pub video: Option<bool>,
    pub vote_average: f64,
    pub vote_count: u64,
    pub media_type: String,
}
