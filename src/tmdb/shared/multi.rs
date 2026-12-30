use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Movie, Tv, or Person
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Multi {
    pub adult: bool,
    pub backdrop_path: Option<String>,
    pub genre_ids: Option<Vec<u64>>,
    pub id: u64,
    pub name: Option<String>,
    pub original_language: Option<String>,
    pub original_title: Option<String>,
    pub original_name: Option<String>,
    pub overview: Option<String>,
    pub popularity: f64,
    pub poster_path: Option<String>,
    pub profile_path: Option<String>,
    pub release_date: Option<String>,   // if movie
    pub first_air_date: Option<String>, // if tv
    pub title: Option<String>,
    pub video: Option<bool>,
    pub vote_average: Option<f64>,
    pub vote_count: Option<u64>,
    pub media_type: String,                   // movie, tv, or person
    pub known_for_department: Option<String>, // person
    pub known_for: Option<Vec<HashMap<String, serde_json::Value>>>, // person
}
