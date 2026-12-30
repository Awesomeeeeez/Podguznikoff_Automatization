use chrono::{Utc, DateTime};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;

use crate::questions::question_models::QuestionsError;

#[derive(Deserialize, Serialize)]
pub struct Cursor {
    #[serde(rename = "nmID")]
    pub product_id: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,
    pub total: i32,
}

#[derive(Deserialize, Serialize)]
pub struct WBCards {
    pub cards: Vec<WBCard>,
    pub cursor: Cursor,
}

#[derive(Deserialize, Serialize, sqlx::FromRow)]
pub struct WBCard {
    #[serde(rename = "nmID")]
    pub product_id: i64,
    #[serde(rename = "vendorCode")]
    pub article: String,
    #[serde(rename = "kizMarked")]
    kiz_marked: bool,
    pub brand: String,
    pub title: String,
    gtin: Option<String>,
    pub description: String,
    dimensions: Json<Dimensions>,
    documents: Json<Document>,
    characteristics: Json<Vec<Characteristic>>,
    sizes: Json<Vec<Sizes>>,
}

#[derive(Deserialize, Serialize)]
struct Sizes {
    #[serde(rename = "chrtID")]
    chrt_id: i64,
    #[serde(rename = "techSize")]
    tech_size: String,
    #[serde(rename = "wbSize")]
    wb_size: String,
    price: Option<i64>,
    skus: Vec<String>,
}

#[derive(Deserialize, Serialize)]
struct Dimensions {
    width: i32,
    height: i32,
    length: i32,
    #[serde(rename = "weightBrutto")]
    weight_brutto: f64
}

#[derive(Deserialize, Serialize)]
struct Characteristic {
    id: i64,
    value: serde_json::Value
}

#[derive(Deserialize, Serialize)]
struct Document {
    items: Option<Vec<Item>>,
    #[serde(rename = "excludeDocuments")]
    exclude_documents: bool
}

#[derive(Deserialize, Serialize)]
struct Item {
    id: String,
    #[serde(rename = "type")]
    type0: i32,
    number: String,
    #[serde(rename = "productNumber")]
    product_number: Option<String>,
    #[serde(rename = "tradeName")]
    trade_name: Option<String>,
    applicant: Option<String>,
    #[serde(rename = "startDate")]
    start_date: Option<DateTime<Utc>>,
    #[serde(rename = "endDate")]
    end_date: Option<DateTime<Utc>>,
    #[serde(rename = "isEndless")]
    is_endless: Option<bool>
}

#[derive(Debug, thiserror::Error)]
pub enum MyError {
    #[error(transparent)]
    Questions(#[from] QuestionsError),

    #[error(transparent)]
    BasicError(#[from] BasicError),
}

#[derive(Debug, thiserror::Error)]
pub enum BasicError {
    #[error("Ошибка отправки запроса к API WB! Ошибка: {0}")]
    APIError(#[source] reqwest::Error),

    #[error("Ошибка преобразования данных в JSON! Ошибка: {0}")]
    JsonError(#[source] reqwest::Error),

    #[error("Ошибка вставки значния в БД! Ошибка: {0}")]
    InsertDBError(#[source] sqlx::Error),

    #[error("Не обнаружено файла с промтом для ответа на вопросы!")]
    NotFoundPromptForQuestions,

    #[error("Не получено сообщение от CLaude!")]
    NoMessageFromClaude,

    #[error("Ошибка Postgres! Ошибка: {0}")]
    PgError(#[source] sqlx::Error),

    #[error("Ошибка получения карточек из БД! Ошибка: {0}")]
    GetCardInfoFromDBError(#[source] sqlx::Error),

    #[error("Отменено пользователем")]
    CanceledByUser
}