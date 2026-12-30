use std::time::Duration;
use reqwest::Client;
use sqlx::PgPool;
use tokio::sync::oneshot;

use crate::{
    models::WBCard, questions::{
        message_for_ai::full_processing_for_text_wb_question,
        question_models::{
            InfoAboutQuestion, Question, Questions, QuestionsQuery, QuestionsError
        }
    }
};

pub async fn questions(client: Client, pool: PgPool, wb_token: String, rx: oneshot::Receiver<()>) {
    if rx.await.is_err() {
        tracing::warn!("Сигнал не поступил!");
    }

    // При is_answered: true отправка ответа на вопрос клиента выполняться не будет!
    let questions_query = 
        QuestionsQuery {
            is_answered: false,
            take: 5,
            skip: 0,
        }
    ;

    loop {
        match send_request(client.clone(), &questions_query, &wb_token).await {
            Ok(questions_list) => {
                if let Err(e) = request_processing(
                    questions_list,
                    &wb_token,
                    client.clone(),
                    pool.clone(),
                    &questions_query
                ).await {
                    tracing::error!("{e}");
                }
            }
            Err(e) => {
                tracing::error!("{e}");
            }
        }

        tokio::time::sleep(Duration::from_secs(180)).await;
    }
}

async fn send_answer_to_wb(question_id: String, text_for_answer: String, wb_token: &String, client: Client) -> Result<(), QuestionsError> {
    let payload = serde_json::json!({
        "id": question_id,
        "answer": {
            "text": text_for_answer
        },
        "state": "wbRu"
    });

    client
        .patch("https://feedbacks-api.wildberries.ru/api/v1/questions")
        .json(&payload)
        .bearer_auth(wb_token)
        .send().await
        .map_err(|e| QuestionsError::APIError(e))?
        .error_for_status()
        .map_err(|e| QuestionsError::APIError(e))?;

    tracing::info!("Ответ на вопрос {} с WB оправлен успешно!", question_id);

    Ok(())
}

async fn send_request(client: Client, questions_query: &QuestionsQuery, wb_token: &String) -> Result<Questions, QuestionsError> {
    let list: Questions = client
        .get("https://feedbacks-api.wildberries.ru/api/v1/questions")
        .query(&questions_query)
        .bearer_auth(wb_token)
        .send().await
        .map_err(|e| QuestionsError::APIError(e))?
        .error_for_status()
        .map_err(|e| QuestionsError::APIError(e))?
        .json().await
        .map_err(|e| QuestionsError::JsonError(e))?;

    Ok(list)
}

async fn request_processing(
    list_questions: Questions,
    wb_token: &String,
    client: Client,
    pool: PgPool,
    questions_query: &QuestionsQuery
) -> Result<(), QuestionsError> {
    let list_new_questions = check_new_questions(list_questions, pool.clone()).await;

    if list_new_questions.is_empty() {
        tracing::info!("Вопросов от покупателей нет.");
        return Ok(());
    }

    tracing::info!("Получен вопрос от покупателя! Вопросов: {}", list_new_questions.len());

    for qu in list_new_questions {
        let data_about_question_card = get_info_about_card(qu.product_details.product_id, pool.clone()).await?;
        let articuls_in_question = extract_articuls_from_question(&qu);

        match full_processing_for_text_wb_question(&qu, data_about_question_card, articuls_in_question, pool.clone()).await {
            Ok((id, text)) => {
                if !questions_query.is_answered {
                    send_answer_to_wb(id.clone(), text, &wb_token, client.clone()).await?;
                }

                insert_question_to_bd(&qu, true, pool.clone()).await?;
            },
            Err(e) => {
                insert_question_to_bd(&qu, false, pool.clone()).await?;
                tracing::error!("Ошибка ответа на вопрос!");
                
                return Err(e);
            }
        }
    }

    Ok(())
}

async fn insert_question_to_bd(qu: &Question, flag: bool, pool: PgPool) -> Result<(), QuestionsError> {
    sqlx::query("
        INSERT INTO questions_status
            (id, marketplace, article, product_id, question, answer)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (id)
        DO UPDATE SET
            answer = EXCLUDED.answer")
        .bind(&qu.id)
        .bind("WB")
        .bind(&qu.product_details.article)
        .bind(qu.product_details.product_id)
        .bind(&qu.text)
        .bind(flag)
        .execute(&pool)
        .await
        .map_err(|e| QuestionsError::InsertDBError(e))?;

    Ok(())
}

async fn check_new_questions(list_questions: Questions, pool: PgPool) -> Vec<Question> {
    let mut result_list = Vec::new();

    for q in list_questions.data.questions {
        let data = sqlx::query_as::<_, InfoAboutQuestion>("
            SELECT 
                answer
            FROM questions_status
            WHERE
                id = $1")
            .bind(&q.id)
            .fetch_one(&pool)
            .await;

        match data {
            Ok(v) => {
                if !v.answer {
                    result_list.push(q);
                }
            },
            Err(_) => result_list.push(q),
        }
    }

    result_list
}

pub async fn get_info_about_card(product_id: i64, pool: PgPool) -> Result<WBCard, QuestionsError> {
    let data = sqlx::query_as::<_, WBCard>("
        SELECT
            article, product_id, title, brand, description
        FROM wb_cards
        WHERE
            product_id = $1")
        .bind(product_id)
        .fetch_one(&pool).await
        .map_err(|e| QuestionsError::GetCardInfoFromDBError(e))?;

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