use std::time::Duration;
use reqwest::Client;
use sqlx::PgPool;
use tokio::sync::oneshot;

use crate::{models::{AiAnswer, WBCard}, questions::question_models::{Question, Questions, QuestionsQuery}};

pub async fn questions(client: Client, pool: PgPool, wb_token: String, rx: oneshot::Receiver<()>) -> anyhow::Result<()> {

    if rx.await.is_err() {
        tracing::warn!("Сигнал не поступил!");
    }

    let questions_query = 
        QuestionsQuery {
            is_answered: true,
            take: 1,
            skip: 1,
        }
    ;

    loop {
        match send_request(client.clone(), &questions_query, wb_token.clone()).await {
            Ok(questions_list) =>  {
                    if let Err(e) = request_processing(questions_list, pool.clone(), client.clone()).await {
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

async fn request_processing(list_questions: Questions, pool: PgPool, client: Client) -> anyhow::Result<()> {
    if list_questions.data.questions.is_empty() {
        tracing::info!("Вопросов от покупателей нет.");
        return Ok(());
    }

    tracing::info!("Получен вопрос от покупателя!");

    for qu in list_questions.data.questions {
        let text_question = qu.text.clone();
        let data_about_question_card = get_info_about_card(qu.product_details.nm_id, pool.clone()).await?;
        
        let articuls_in_question = extract_articuls_from_question(qu);
        forming_request_for_ai_and_send(text_question, data_about_question_card, articuls_in_question, client.clone(), pool.clone()).await?;
    }

    Ok(())
}

async fn forming_request_for_ai_and_send(
    text_question: String,
    data_about_question_card: WBCard,
    articuls_in_question: Vec<i64>,
    client: Client,
    pool: PgPool,
) -> anyhow::Result<()> {
    let claude_token = std::env::var("CLAUDE_API_TOKEN")?;
    let claude_model = std::env::var("CLAUDE_MODEL")?;

    let mut additional_articuls = String::new();

    for (i, id) in articuls_in_question.iter().enumerate(){
        let card = get_info_about_card(*id, pool.clone()).await?;

        additional_articuls.push_str(&format!("
        Дополнительный товар №{i}
            - Артикул: {}
            - Название: {}
            - Бренд: {}
            - Описание: {}
        \n",
        card.nm_id,
        card.title,
        card.brand,
        card.description,
        ));
    }

    let mut content = tokio::fs::read_to_string("promt_for_questions.txt").await?;
    content.push_str(&format!("\n
        1. Товар, по которому задан вопрос:
            - Артикул: {}
            - Название: {}
            - Бренд: {}
            - Описание: {}
        2. Вопрос, который задал покупатель: {}
        3. Дополнительные товары, упомянутые покупателем (необязательный блок):
            {}
        ", 
        data_about_question_card.nm_id,
        data_about_question_card.title,
        data_about_question_card.brand,
        data_about_question_card.description,

        text_question,

        additional_articuls,
    ));

    let payload = serde_json::json!({
        "model": claude_model,
        "max_tokens": 50000,
        "messages": [
            {"role": "user", "content": content}
        ],
        "tools": [
            {
                "type": "web_search_20250305",
                "name": "web_search",
                "max_uses": 20
            }
        ]
    });

    tracing::info!("Ждем ответ от Claude...");
    let ai_answer: AiAnswer = client
        .post("https://claude-n-codex.com:8443/v1/messages")
        .bearer_auth(claude_token)
        .json(&payload)
        .send().await?
        .error_for_status()?
        .json().await?;

    tracing::info!("Ответ Claude: {}", ai_answer.content[2].text);
    
    Ok(())
}

async fn get_info_about_card(nmid: i64, pool: PgPool) -> anyhow::Result<WBCard> {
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

fn extract_articuls_from_question(question: Question) -> Vec<i64> {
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