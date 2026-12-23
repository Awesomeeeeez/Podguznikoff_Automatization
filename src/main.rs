mod models;
mod questions;
mod get_wb_cards;
mod cards_sync;

use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;
    tracing_subscriber::fmt::init();

    let (tx, rx) = tokio::sync::oneshot::channel::<()>();

    let url = std::env::var("DATABASE_URL")?;
    let wb_token = std::env::var("WB_TOKEN")?;

    let client = reqwest::Client::builder().timeout(Duration::from_secs(30)).build()?;
    let pool = sqlx::postgres::PgPool::connect(&url).await?;
    sqlx::migrate!("./migrations")
        .run(&pool).await?;

    let sync_handle = tokio::spawn(cards_sync::sync(client.clone(), pool.clone(), wb_token.clone(), tx));
    let questions_handle = tokio::spawn(questions::questions::questions(client.clone(), pool.clone(), wb_token.clone(), rx));

    let (sync, q) = tokio::join!(sync_handle, questions_handle);
    sync?;
    q?;

    Ok(())
}