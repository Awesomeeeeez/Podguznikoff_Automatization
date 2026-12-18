use chrono::{Utc, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct WBCards {
    pub cards: Vec<WBCard>,
    pub cursor: Cursor,
}

#[derive(Deserialize, Serialize, sqlx::FromRow)]
pub struct WBCard {
    pub nmID: i64,
    pub title: String,
    pub brand: String,
    pub description: String,
}

#[derive(Deserialize, Serialize)]
pub struct Cursor {
    pub updatedAt: DateTime<Utc>,
    pub nmID: i64,
    pub total: i32,
}

#[derive(Deserialize)]
pub struct AiAnswer {
    pub content: Vec<AiMessage>,
}

#[derive(Deserialize)]
pub struct AiMessage {
    pub text: String,
}