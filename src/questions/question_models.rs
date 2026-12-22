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
    pub nm_id: i64,
}

#[derive(FromRow)]
pub struct InfoAboutQuestion {
    pub answer: bool,
}

#[derive(Debug)]
pub enum QuestionsError {
    GetCardInfoFromDBError(sqlx::Error),
    InsertDBError(sqlx::Error),
    APIError(reqwest::Error),
    JsonError(reqwest::Error),
    NotFoundPromtForQuestions,
    EnvError(VarError),
    NoMessageFromClaude,
    CriticalErrorClaudeCli,
}

impl QuestionsError {
    pub fn error_helper(self) {
        match self {
            QuestionsError::InsertDBError(e) => tracing::error!("Ошибка вставки значния в БД! Ошибка: {e}"),
            QuestionsError::GetCardInfoFromDBError(e) => tracing::error!("Ошибка получения ифнормации о карточке из БД! Ошибка: {e}"),
            QuestionsError::APIError(e) => tracing::error!("Ошибка отправки запроса к API WB! Ошибка: {e}"),
            QuestionsError::JsonError(e) => tracing::error!("Ошибка преобразования данных в JSON! Ошибка: {e}"),
            QuestionsError::EnvError(e) => tracing::error!("Ошибка получения данных из .env файлы для работы с Claude. Ошибка: {e}"),
            QuestionsError::NoMessageFromClaude => tracing::error!("Не получено сообщение от CLaude!"),
            QuestionsError::CriticalErrorClaudeCli => tracing::error!("Критическая ошибка подкючения к Claude!"),
            QuestionsError::NotFoundPromtForQuestions => tracing::error!("Не обнаружено файла с промтом для ответа на вопросы!"),
        }
    }
}