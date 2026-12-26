use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonDetail {
    pub adult: bool,
    pub also_known_as: Vec<String>,
    pub biography: String,
    /// Date of birth in `YYYY-MM-DD` format.
    pub birthday: Option<String>,
    /// Date of death in `YYYY-MM-DD` format.
    pub deathday: Option<String>,
    /// TMDB gender code (0 = not set, 1 = female, 2 = male, 3 = non-binary).
    pub gender: u8,
    pub homepage: Option<String>,
    pub id: u64,
    pub imdb_id: Option<String>,
    pub known_for_department: String,
    pub name: String,
    pub place_of_birth: Option<String>,
    pub popularity: f64,
    pub profile_path: Option<String>,

    /// Captures any extra objects returned when using `append_to_response`
    /// (e.g. `credits`, `videos`, `images`).
    #[serde(flatten)]
    pub appended: HashMap<String, serde_json::Value>,
}
