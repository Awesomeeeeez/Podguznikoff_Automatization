use std::env::VarError;

use serde::{Serialize, Deserialize};
use sqlx::{prelude::FromRow};

#[derive(Serialize)]
pub struct QuestionsQuery {
    #[serde(rename = "isAnswered")]
    pub is_answered: bool,
    pub take: i32,
    pub skip: i32,
}

#[derive(Deserialize, Serialize)]
pub struct Questions {
    pub data: DataQuestions,
}

#[derive(Deserialize, Serialize)]
pub struct DataQuestions {
    pub questions: Vec<Question>,
}

#[derive(Deserialize, Serialize)]
pub struct Question {
    pub id: String,
    pub text: String,
    #[serde(rename = "productDetails")]
    pub product_details: ProductDetails,
}

#[derive(Deserialize, Serialize)]
pub struct ProductDetails {
    #[serde(rename = "nmId")]
    pub product_id: i64,
    #[serde(rename = "supplierArticle")]
    pub article: String
}

#[derive(FromRow)]
pub struct InfoAboutQuestion {
    pub answer: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum QuestionsError {
    #[error("Ошибка получения ифнормации о карточке из БД! Ошибка: {0}")]
    GetCardInfoFromDBError(#[source] sqlx::Error),

    #[error("Ошибка вставки значния в БД! Ошибка: {0}")]
    InsertDBError(#[source] sqlx::Error),

    #[error("Ошибка отправки запроса к API WB! Ошибка: {0}")]
    APIError(#[source] reqwest::Error),

    #[error("Ошибка преобразования данных в JSON! Ошибка: {0}")]
    JsonError(#[source] reqwest::Error),

    #[error("Не обнаружено файла с промтом для ответа на вопросы!")]
    NotFoundPromptForQuestions,

    #[error("Ошибка получения данных из .env файлы для работы с Claude. Ошибка: {0}")]
    EnvError(#[from] VarError),

    #[error("Не получено сообщение от CLaude!")]
    NoMessageFromClaude,

    #[error("Критическая ошибка подкючения к Claude!")]
    CriticalErrorClaudeCli,
}