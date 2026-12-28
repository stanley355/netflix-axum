use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TvSeries {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TvSeriesDetail {
    pub adult: bool,
    pub backdrop_path: Option<String>,
    pub created_by: Vec<TvSeriesDetailCreator>,
    pub episode_run_time: Vec<u32>,
    pub first_air_date: Option<String>,
    pub genres: Vec<TvSeriesDetailGenre>,
    pub homepage: String,
    pub id: u64,
    pub in_production: bool,
    pub languages: Vec<String>,
    pub last_air_date: Option<String>,
    pub last_episode_to_air: Option<TvSeriesDetailEpisode>,
    pub name: String,
    pub next_episode_to_air: Option<TvSeriesDetailEpisode>,
    pub networks: Vec<TvSeriesDetailNetwork>,
    pub number_of_episodes: u32,
    pub number_of_seasons: u32,
    pub origin_country: Vec<String>,
    pub original_language: String,
    pub original_name: String,
    pub overview: String,
    pub popularity: f64,
    pub poster_path: Option<String>,
    pub production_companies: Vec<TvSeriesDetailProductionCompany>,
    pub production_countries: Vec<TvSeriesDetailProductionCountry>,
    pub seasons: Vec<TvSeriesDetailSeason>,
    pub softcore: bool,
    pub spoken_languages: Vec<TvSeriesDetailSpokenLanguage>,
    pub status: String,
    pub tagline: String,
    #[serde(rename = "type")]
    pub show_type: String,
    pub vote_average: f64,
    pub vote_count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailCreator {
    pub id: u64,
    pub credit_id: String,
    pub name: String,
    pub original_name: String,
    pub gender: u8,
    pub profile_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailGenre {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailEpisode {
    pub id: u64,
    pub name: String,
    pub overview: String,
    pub vote_average: f64,
    pub vote_count: u32,
    pub air_date: Option<String>,
    pub episode_number: u32,
    pub episode_type: String,
    pub production_code: Option<String>,
    pub runtime: Option<u32>,
    pub season_number: u32,
    pub show_id: u64,
    pub still_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailNetwork {
    pub id: u64,
    pub logo_path: Option<String>,
    pub name: String,
    pub origin_country: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailProductionCompany {
    pub id: u64,
    pub logo_path: Option<String>,
    pub name: String,
    pub origin_country: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailProductionCountry {
    pub iso_3166_1: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailSeason {
    pub air_date: Option<String>,
    pub episode_count: u32,
    pub id: u64,
    pub name: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub season_number: u32,
    pub vote_average: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeriesDetailSpokenLanguage {
    pub english_name: String,
    pub iso_639_1: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvSeason {
    pub id: Option<u64>,
    #[serde(rename = "_id")]
    pub mongo_id: String,
    pub air_date: Option<String>,
    pub episodes: Vec<TvEpisode>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TvEpisode {
    pub air_date: Option<String>,
    pub episode_number: u32,
    pub episode_type: String,
    pub id: u64,
    pub name: String,
    pub overview: String,
    pub production_code: Option<String>,
    pub runtime: Option<u32>,
    pub season_number: u32,
    pub show_id: Option<u64>,
    pub still_path: Option<String>,
    pub vote_average: f64,
    pub vote_count: u32,
    pub crew: Vec<CrewMember>,
    pub guest_stars: Vec<GuestStar>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrewMember {
    pub department: Option<String>,
    pub job: String,
    pub credit_id: String,
    pub adult: bool,
    pub gender: u8,
    pub id: u64,
    pub known_for_department: String,
    pub name: String,
    pub original_name: String,
    pub popularity: f64,
    pub profile_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuestStar {
    pub character: String,
    pub credit_id: String,
    pub order: u32,
    pub adult: bool,
    pub gender: u8,
    pub id: u64,
    pub known_for_department: String,
    pub name: String,
    pub original_name: String,
    pub popularity: f64,
    pub profile_path: Option<String>,
}
