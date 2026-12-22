use serde::{Serialize, Deserialize};
use sqlx::prelude::FromRow;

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