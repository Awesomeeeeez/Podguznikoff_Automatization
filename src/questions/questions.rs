use reqwest::Client;

use crate::questions::question_models::{QuestionsQuery, Questions, Question};

pub async fn questions(client: Client, wb_token: &String) -> Result<(), Box<dyn std::error::Error>>{
    let questions_query = 
        QuestionsQuery {
            isAnswered: true,
            take: 100,
            skip: 0,
        }
    ;

    let questions: Questions = client
        .get("https://feedbacks-api.wildberries.ru/api/v1/questions")
        .query(&questions_query)
        .bearer_auth(wb_token)
        .send().await?
        .error_for_status()?
        .json().await?;

    for text in &questions.data.questions {
        println!("{}: {}", text.id, text.text);
    }

    for i in extract_articuls_from_questions(&questions.data.questions) {
        println!("{}: {:?}", i.0, i.1);
    }

    Ok(())
}

fn extract_articuls_from_questions(list: &Vec<Question>) -> Vec<(&String, Vec<String>)> {
    let mut result = Vec::new();

    for question in list {
        let mut num = String::new();
        let mut flag = false;
        let mut list_articul = Vec::new();

        for ch in question.text.chars() {
            if ch.is_digit(10) {
                num.push(ch);
                flag = true;
                continue;
            }
            
            if flag {
                if num.len() >= 5 {
                    list_articul.push(num.clone());
                }
                num.clear();
                flag = false;
            }
        }

        if !num.is_empty() && num.len() >= 5 {
            list_articul.push(num);
        }

        result.push((&question.id, list_articul));
    }

    result
}