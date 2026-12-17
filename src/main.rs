mod models;
mod questions;
mod get_wb_cards;

use std::time::Duration;

#[tokio::main]
async fn main()  -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv()?;
    let url = std::env::var("DATABASE_URL")?;
    let wb_token = std::env::var("WB_TOKEN")?;

    let client = reqwest::Client::builder().timeout(Duration::from_secs(30)).build()?;
    let pool = sqlx::postgres::PgPool::connect(&url).await?;

    //let client_clone = client.clone();
    //questions::questions(client_clone, &wb_token).await?;

    sqlx::migrate!("./migrations")
        .run(&pool).await?;
    //let pool_clone = pool.clone();
    //let handle_sync = thread::spawn(move || cards_sync(pool_clone));

    let client_clone = client.clone();
    let list_of_cards = get_wb_cards::get_cards(client_clone, &wb_token).await?;
    println!("{}", list_of_cards.len());

    //handle_sync.join().unwrap();
    Ok(())
}

// async fn cards_sync(pool: PgPool) {
    
// }