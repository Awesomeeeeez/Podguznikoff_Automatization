use chrono::{Utc, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct WBCards {
    pub cards: Vec<WBCard>,
    pub cursor: Cursor,
}

#[derive(Deserialize, Serialize, sqlx::FromRow)]
pub struct WBCard {
    #[sqlx(rename = "nmid")]
    #[serde(rename = "nmID")]
    pub nm_id: i64,
    pub title: String,
    pub brand: String,
    pub description: String,
}

#[derive(Deserialize, Serialize)]
pub struct Cursor {
    #[serde(rename = "nmID")]
    pub nm_id: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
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