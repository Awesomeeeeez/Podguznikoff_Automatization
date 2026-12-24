use std::time::Duration;
use reqwest::Client;
use sqlx::PgPool;
use tokio::sync::oneshot;

use crate::get_wb_cards;

pub async fn sync(client: Client, pool: PgPool, wb_token: String, tx: oneshot::Sender<()>) {
    let mut tx = Some(tx);

    loop {
        match cards_sync_with_db(pool.clone(), client.clone(), &wb_token).await {
            Ok(_) => {
                if let Some(tx) = tx.take() {
                    let _ = tx.send(());
                }
            }
            Err(e) => tracing::error!("Ошибка синхронизации: {e:?}")
        }

        tokio::time::sleep(Duration::from_mins(5)).await;
    }
}

async fn cards_sync_with_db(pool: PgPool, client: Client, wb_token: &String) -> Result<(), Box<dyn std::error::Error>> {
    let list_of_cards = get_wb_cards::get_cards(client, &wb_token).await?;

    for card in list_of_cards {
        sqlx::query("
            INSERT INTO cards
                (nmid, marketplace, title, brand, description)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (nmid, marketplace)
            DO UPDATE SET
                title = EXCLUDED.title,
                brand = EXCLUDED.brand,
                description = EXCLUDED.description")
            .bind(card.nm_id)
            .bind("WB")
            .bind(card.title)
            .bind(card.brand)
            .bind(card.description)
            .execute(&pool).await?;
    }

    tracing::info!("Синхронизация успешно выполнена!");
    Ok(())
}