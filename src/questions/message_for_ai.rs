use claude_codes::{AsyncClient, ClaudeCliBuilder, io::ResultMessage};
use sqlx::PgPool;

use crate::{
    models::WBCard,
    questions::{
        question_models::{
            Question,
            QuestionsError,
            QuestionsError::{EnvError, NoMessageFromClaude, CriticalErrorClaudeCli, NotFoundPromtForQuestions},
        },
        questions
    }
};

pub async fn full_processing_for_text_wb_question(
    question: &Question,
    data_about_question_card: WBCard,
    articuls_in_question: Vec<i64>,
    pool: PgPool,
) -> Result<(&String, String), QuestionsError> {
    let (claude_api_key, claude_base_url, claude_model) = get_env_params()?;
    let content = forming_text_question_for_claude(
        articuls_in_question,
        pool,
        &data_about_question_card,
        question).await?;

    tracing::info!("Ждем ответ от Claude...\n");

    let message = check_claude_cli_connection(claude_model, claude_base_url, claude_api_key, content).await?;

   if let Some(text_for_answer) = beautiful_style_answer(message) {
        tracing::info!("Вопрос клиента: {}", question.text);
        tracing::info!("Ответ Claude на вопрос {} по товару {}: {}\n",
            question.id,
            data_about_question_card.nm_id,
            text_for_answer
        );
        
        // Запись вопросов покупателей и ответов Claude в файл questions_and_answers.txt

        // use tokio::io::AsyncWriteExt;
        // tokio::fs::OpenOptions::new()
        //     .create(true)
        //     .append(true)
        //     .open("questions_and_answers.txt")
        //     .await.unwrap()
        //     .write_all(format!("Ворос: {}\nОтвет: {}\n\n", question.text, v).as_bytes())
        //     .await.unwrap();

        return Ok((&question.id, text_for_answer));
    }
    
    Err(NoMessageFromClaude)
}

fn get_env_params() -> Result<(String, String, String), QuestionsError> {
    let claude_api_key = std::env::var("ANTHROPIC_API_KEY").map_err(|e| EnvError(e))?;
    let claude_base_url = std::env::var("ANTHROPIC_BASE_URL").map_err(|e| EnvError(e))?;
    let claude_model = std::env::var("ANTHROPIC_MODEL").map_err(|e| EnvError(e))?;

    Ok((claude_api_key, claude_base_url, claude_model))
}

async fn check_claude_cli_connection(
    claude_model: String,
    claude_base_url: String,
    claude_api_key: String,
    content: String,
) -> Result<ResultMessage, QuestionsError> {
    let mut cmd = ClaudeCliBuilder::new()
        .model(claude_model)
        .allowed_tools(["WebFetch", "WebSearch"])
        .build_command()
        .map_err(|_| CriticalErrorClaudeCli)?;

    cmd.env("ANTHROPIC_BASE_URL", claude_base_url);
    cmd.env("ANTHROPIC_API_KEY", claude_api_key);

    let child = cmd.spawn().map_err(|_| CriticalErrorClaudeCli)?;
    let mut client = AsyncClient::new(child).map_err(|_| CriticalErrorClaudeCli)?;
    let mut stream = client.query_stream(&content).await.map_err(|_| CriticalErrorClaudeCli)?;

    while let Some(response) = stream.next().await {
        if let Ok(output) = response {
            if let claude_codes::ClaudeOutput::Result(message) = output {
                return Ok(message);
            }
        }
    }

    Err(CriticalErrorClaudeCli)
}

async fn forming_text_question_for_claude(
    articuls_in_question: Vec<i64>,
    pool: PgPool,
    data_about_question_card: &WBCard,
    question: &Question
) -> Result<String, QuestionsError> {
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

    let mut content = tokio::fs::read_to_string("promt_for_questions.txt")
        .await.map_err(|_| NotFoundPromtForQuestions)?;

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

    Ok(content)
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