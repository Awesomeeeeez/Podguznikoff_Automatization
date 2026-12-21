use std::time::Duration;
use reqwest::Client;
use sqlx::PgPool;
use tokio::sync::oneshot;

use crate::{models::WBCard, questions::{self, question_models::{Question, Questions, QuestionsQuery}}};

pub async fn questions(client: Client, pool: PgPool, wb_token: String, rx: oneshot::Receiver<()>) -> anyhow::Result<()> {

    if rx.await.is_err() {
        tracing::warn!("Сигнал не поступил!");
    }

    let questions_query = 
        QuestionsQuery {
            is_answered: true,
            take: 3,
            skip: 0,
        }
    ;

    loop {
        match send_request(client.clone(), &questions_query, wb_token.clone()).await {
            Ok(questions_list) =>  {
                    if let Err(e) = request_processing(questions_list, pool.clone()).await {
                        tracing::error!("Ошибка: {e}");
                    }
            }
            Err(e) => {tracing::error!("Ошибка отправки GET запроса для получения списка вопросов: {e}");}
        }

        tokio::time::sleep(Duration::from_secs(30)).await;

        }
}

async fn send_request(client: Client, questions_query: &QuestionsQuery, wb_token: String) -> anyhow::Result<Questions> {
    let list: Questions = client
        .get("https://feedbacks-api.wildberries.ru/api/v1/questions")
        .query(&questions_query)
        .bearer_auth(wb_token)
        .send().await?
        .error_for_status()?
        .json().await?;

    Ok(list)
}

async fn request_processing(list_questions: Questions, pool: PgPool) -> anyhow::Result<()> {
    if list_questions.data.questions.is_empty() {
        tracing::info!("Вопросов от покупателей нет.");
        return Ok(());
    }

    tracing::info!("Получен вопрос от покупателя! Вопросов: {}", list_questions.data.questions.len());

    for qu in list_questions.data.questions {
        let data_about_question_card = get_info_about_card(qu.product_details.nm_id, pool.clone()).await?;
        
        let articuls_in_question = extract_articuls_from_question(&qu);
        questions::message_for_ai::forming_request_for_ai_and_send(qu, data_about_question_card, articuls_in_question, pool.clone()).await?;
    }

    Ok(())
}

pub async fn get_info_about_card(nmid: i64, pool: PgPool) -> anyhow::Result<WBCard> {
    let data = sqlx::query_as::<_, WBCard>(
    "SELECT
            nmid, title, brand, description
        FROM cards
        WHERE
            nmid = $1")
        .bind(nmid)
        .fetch_one(&pool).await?;

    Ok(data)
}

fn extract_articuls_from_question(question: &Question) -> Vec<i64> {
    let mut result = Vec::new();
    let mut num = String::new();
    let mut flag = false;

    for ch in question.text.chars() {
        if ch.is_digit(10) {
            num.push(ch);
            flag = true;
            continue;
        }
        
        if flag {
            if num.len() >= 5 {
                result.push(num.parse::<i64>().unwrap());
            }
            num.clear();
            flag = false;
        }
    }

    if !num.is_empty() && num.len() >= 5 {
        result.push(num.parse::<i64>().unwrap());
    }
    
    result
}