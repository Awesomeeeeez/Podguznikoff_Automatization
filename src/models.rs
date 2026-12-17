use chrono::{Utc, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct WBCards {
    pub cards: Vec<WBCard>,
    pub cursor: Cursor,
}

#[derive(Deserialize, Serialize)]
pub struct WBCard {
    nmID: u64,
    title: String,
    brand: String,
    description: String,
}

#[derive(Deserialize, Serialize)]
pub struct Cursor {
    pub updatedAt: DateTime<Utc>,
    pub nmID: u64,
    pub total: i32,
}