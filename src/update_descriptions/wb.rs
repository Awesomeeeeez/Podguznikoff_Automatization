use std::io;

use reqwest::Client;
use sqlx::PgPool;
use crate::{models::{BasicError, MyError, WBCard}, questions::message_for_ai::{check_claude_cli_connection, get_env_params}};

pub async fn updater(client: Client, pool: PgPool, wb_token: &String, list: &mut Vec<WBCard>) -> Result<(), MyError> {
    let (claude_api_key, claude_base_url, claude_model) = get_env_params()?;
    let list_len = list.len();
    
    let prompt = tokio::fs::read_to_string("prompt_for_description.txt").await
        .map_err(|_| BasicError::NotFoundPromptForQuestions)?;

    create_backup(pool.clone()).await?;

    for (i, card) in list.iter_mut().enumerate() {
        let bool_check: UpdatedDescription = sqlx::query_as("
            SELECT description, updated_description
            FROM wb_cards
            WHERE product_id = $1
        ")
        .bind(card.product_id)
        .fetch_one(&pool).await
        .map_err(|e| BasicError::GetCardInfoFromDBError(e))?;

        if bool_check.updated_description {
            card.description = bool_check.description;
            tracing::info!("Карточка {} не требует обновления.", i + 1);
            continue;
        }

        let message = check_claude_cli_connection(
            &claude_model,
            &claude_base_url,
            &claude_api_key, 
            format!("{}{}", prompt, card.description)
        )
        .await?
        .result.ok_or(BasicError::NoMessageFromClaude)?;

        sqlx::query("
            UPDATE wb_cards
            SET description = $1, updated_description = true
            WHERE product_id = $2
        ")
        .bind(&message)
        .bind(card.product_id)
        .execute(&pool).await
        .map_err(|e| BasicError::InsertDBError(e))?;

        card.description = message;
        
        tracing::info!("Обновлено {} карточек из {}.", i + 1, list_len);
    }

    println!("Отправить обновленные описания на WB? [y/n]");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    if input.trim() == "y" {
        send_descriptions_to_wb(client, wb_token, list).await?;
    } else {
        return Err(MyError::BasicError(BasicError::CanceledByUser));
    }

    Ok(())
}

async fn send_descriptions_to_wb(client: Client, wb_token: &String, list: &mut Vec<WBCard>) -> Result<(), MyError> {
    client
        .post("https://content-api.wildberries.ru/content/v2/cards/update")
        .bearer_auth(wb_token)
        .json(&list)
        .send().await
        .map_err(|e| BasicError::APIError(e))?
        .error_for_status()
        .map_err(|e| BasicError::APIError(e))?;

    Ok(())
}

async fn create_backup(pool: PgPool) -> Result<(), MyError>{
    sqlx::query("
        INSERT INTO description_backup_wb (product_id, article, description)
        SELECT
            product_id, article, description
        FROM wb_cards
        WHERE updated_description = false
        ON CONFLICT (product_id) DO NOTHING
    ")
    .execute(&pool).await
    .map_err(|e| BasicError::PgError(e))?;

    tracing::info!("Бэкап описаний создан: description_backup_wb");

    Ok(())
}

#[derive(sqlx::FromRow)]
struct UpdatedDescription {
    description: String,
    updated_description: bool
}