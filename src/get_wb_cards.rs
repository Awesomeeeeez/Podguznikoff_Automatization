use reqwest::Client;
use crate::models::{BasicError, WBCard, WBCards};
use std::time::Duration;

pub async fn get_cards(client: Client, wb_token: &String) -> Result<Vec<WBCard>, BasicError> {
    tracing::info!("Получаю информацию о карточках WB...");

    let mut result = Vec::new();
    
    let mut payload = serde_json::json!({
        "settings": {
            "sort": {"ascending": true},
            "cursor": {"limit": 100},
            "filter": {"withPhoto": -1}
        }
    });
    
    let first_request: WBCards = client
        .post("https://content-api.wildberries.ru/content/v2/get/cards/list")
        .json(&payload)
        .bearer_auth(wb_token)
        .send().await
        .map_err(|e| BasicError::APIError(e))?
        .error_for_status()
        .map_err(|e| BasicError::APIError(e))?
        .json().await
        .map_err(|e| BasicError::JsonError(e))?;
    
    result.push(first_request.cards);

    payload = serde_json::json!({
        "settings": {
            "sort": {"ascending": true},
            "cursor": serde_json::json!({
                "updatedAt": first_request.cursor.updated_at,
                "nmID": first_request.cursor.product_id,
                "limit": 100
            }),
            "filter": {"withPhoto": -1}
        }
    });

    loop {
        let reqwest: WBCards = client
            .post("https://content-api.wildberries.ru/content/v2/get/cards/list")
            .json(&payload)
            .bearer_auth(wb_token)
            .send().await
            .map_err(|e| BasicError::APIError(e))?
            .error_for_status()
            .map_err(|e| BasicError::APIError(e))?
            .json().await
            .map_err(|e| BasicError::JsonError(e))?;

        result.push(reqwest.cards);

        payload = serde_json::json!({
            "settings": {
                "sort": {"ascending": true},
                    "cursor": serde_json::json!({
                    "updatedAt": reqwest.cursor.updated_at,
                    "nmID": reqwest.cursor.product_id,
                    "limit": 100
                }),
                "filter": {"withPhoto": -1}
            }
        });

        if reqwest.cursor.total != 100 {
            break;
        }

        tokio::time::sleep(Duration::from_millis(750)).await;
    }

    tracing::info!("Получение информации о карточках WB завершено!");

    Ok(result.into_iter().flatten().collect::<Vec<WBCard>>())
}