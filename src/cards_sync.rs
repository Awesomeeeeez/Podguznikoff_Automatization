use std::time::Duration;
use reqwest::Client;
use sqlx::PgPool;
use tokio::sync::oneshot;

use crate::{get_wb_cards, models::{BasicError, MyError}, update_descriptions};

pub async fn sync(
    client: Client,
    pool: PgPool,
    wb_token: String,
    tx: oneshot::Sender<()>
) {
    let mut tx = Some(tx);
    let mut flag_for_update_description = get_args();

    loop {
        match cards_sync_with_db(pool.clone(), client.clone(), &wb_token, flag_for_update_description).await {
            Ok(_) => {
                flag_for_update_description = false;
                
                if let Some(tx) = tx.take() {
                    let _ = tx.send(());
                }
            }
            Err(e) => tracing::error!("Ошибка синхронизации: {e:?}")
        }

        tokio::time::sleep(Duration::from_mins(5)).await;
    }
}

pub async fn cards_sync_with_db(pool: PgPool, client: Client, wb_token: &String, flag: bool) -> Result<(), MyError> {
    let mut list_of_cards = get_wb_cards::get_cards(client.clone(), &wb_token).await?;

    for card in &list_of_cards {
        sqlx::query("
            INSERT INTO wb_cards
                (article, product_id, title, brand, description)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (article)
            DO UPDATE SET
                title = EXCLUDED.title,
                brand = EXCLUDED.brand,
                description = CASE
                    WHEN wb_cards.updated_description
                    AND EXCLUDED.description IS DISTINCT FROM wb_cards.description
                    THEN wb_cards.description
                    ELSE EXCLUDED.description
                END")
            .bind(&card.article)
            .bind(card.product_id)
            .bind(&card.title)
            .bind(&card.brand)
            .bind(&card.description)
            .execute(&pool).await
            .map_err(|e| BasicError::InsertDBError(e))?;
    }

    tracing::info!("Синхронизация успешно выполнена!");

    if flag {
        tracing::info!("Обновление описаний WB запущено!");
        match update_descriptions::wb::updater(client.clone(), pool.clone(), &wb_token, &mut list_of_cards).await {
            Ok(_) => {
                tracing::info!("Обновление описаний товаров на WB выполнено успешно! Следующая синхронизация карточек WB произойдет через 30 мин!");
                tokio::time::sleep(Duration::from_mins(25)).await;
            },
            Err(e) => {
                tracing::error!("Ошибка обновления описаний товаров на WB! Ошибка: {e}");
            }
        }
    }

    Ok(())
}

fn get_args() -> bool {
    let args = std::env::args();

    for arg in args {
        if arg == "update_description_wb" {
            return true;
        }
    }

    false
}