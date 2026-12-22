use claude_codes::{AsyncClient, ClaudeCliBuilder, io::ResultMessage};
use sqlx::PgPool;

use crate::{models::WBCard, questions::{question_models::Question, questions}};

pub async fn forming_request_for_ai_and_send(
    question: &Question,
    data_about_question_card: WBCard,
    articuls_in_question: Vec<i64>,
    pool: PgPool,
) -> anyhow::Result<()> {

    let claude_api_key = std::env::var("ANTHROPIC_API_KEY")?;
    let claude_base_url = std::env::var("ANTHROPIC_BASE_URL")?;
    let claude_model = std::env::var("ANTHROPIC_MODEL")?;

    let mut additional_articuls = String::new();

    for (i, id) in articuls_in_question.iter().enumerate(){
        let card = questions::get_info_about_card(*id, pool.clone()).await?;

        additional_articuls.push_str(&format!(
"
Дополнительный товар №{}
    - Артикул: {}
    - Название: {}
    - Бренд: {}
    - Описание:\n{}
\n
",
        i + 1,
        card.nm_id,
        card.title,
        card.brand,
        card.description,
        ));
    }

    let mut content = tokio::fs::read_to_string("promt_for_questions.txt").await?;
    content.push_str(&format!(
"\n
1. Товар, по которому задан вопрос:
    - Артикул: {}
    - Название: {}
    - Бренд: {}
    - Описание:\n{}\n
2. Вопрос, который задал покупатель: {}\n
3. Дополнительные товары, упомянутые покупателем (необязательный блок): {} \n
", 
        data_about_question_card.nm_id,
        data_about_question_card.title,
        data_about_question_card.brand,
        data_about_question_card.description,

        question.text,

        additional_articuls,
    ));

    //tokio::fs::write(format!("message_for_ai_{}.txt", question.id), &content).await?;

    tracing::info!("Ждем ответ от Claude...");

    let mut cmd = ClaudeCliBuilder::new()
        .model(claude_model)
        .allowed_tools(["WebFetch", "WebSearch"])
        .build_command()?;

    cmd.env("ANTHROPIC_BASE_URL", claude_base_url);
    cmd.env("ANTHROPIC_API_KEY", claude_api_key);

    let child = cmd.spawn()?;
    let mut client = AsyncClient::new(child)?;
    let mut stream = client.query_stream(&content).await?;

    while let Some(response) = stream.next().await {
        match response {
            Ok(output) => {
                if let claude_codes::ClaudeOutput::Result(message) = output {
                    match beautiful_style_answer(message) {
                        Some(v) => {
                            tracing::info!("Ответ Claude на вопрос {} по товару {}: {}",
                            question.id,
                            data_about_question_card.nm_id,
                            v
                        )},
                        None => tracing::error!("Ошибка! Сообщения от Claude не обнаружно!"),
                    }
                }
            },
            Err(e) => tracing::error!("Ошибка ответа Claude: {e}")
        }
    }
    
    Ok(())
}

fn beautiful_style_answer(message: ResultMessage) -> Option<String> {
    let options = vec!["Sources","[Sources]", "Источники", "[Источники]"];
    let message = message.result.as_ref()?;

    for word in options {
        if message.contains(word) {
            return Some(message
                .split(word)
                .collect::<Vec<&str>>()[0]
                .trim_end()
                .to_string()
            );
        }
    }

    Some(message.clone())
}