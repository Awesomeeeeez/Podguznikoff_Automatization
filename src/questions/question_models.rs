use serde::{Serialize, Deserialize};

#[derive(Serialize)]
pub struct QuestionsQuery {
    pub isAnswered: bool,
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
    pub productDetails: ProductDetails,
}

#[derive(Deserialize, Serialize)]
pub struct ProductDetails {
    pub nmId: i64,
}