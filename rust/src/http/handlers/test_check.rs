//! Порт `TestCheckController::handleTestResults` + `TestAnswersRequest` на Rust.
//! Маршрут перенесён из PHP fallback: иначе Rust и PHP не разделяют session cookie
//! и axios POST с XSRF-токеном Rust-сессии получает 419 от PHP.

use std::collections::{HashMap, HashSet};

use laravel::http::Json;
use laravel::prelude::*;
use serde_json::{json, Map, Value};

use crate::models::TwillBlock;

/// PHP: test_id required|integer, answers required|array.
/// Ключи answers — id вопросов (JSON object), значения — id выбранных ответов.
#[laravel::input]
#[validate(anyone)]
pub struct TestCheckInput {
    #[validate(required)]
    pub test_id: i64,
    #[validate(required)]
    pub answers: HashMap<String, Vec<i64>>,
}

/// POST /test-check — проверка ответов квиза без раскрытия правильных ответов клиенту.
pub async fn test_check(Valid(input): Valid<TestCheckInput>) -> laravel::Result<Json<Value>> {
    let test = match TwillBlock::query()
        .filter(TwillBlock::id.eq(input.test_id))
        .get()
        .await
    {
        Ok(rows) => rows.into_iter().next(),
        Err(error) => {
            tracing::warn!(error = ?error, "test-check: twill_blocks unavailable");
            None
        }
    };
    let Some(test) = test else {
        laravel::abort!(404);
    };

    let questions = TwillBlock::query()
        .filter(TwillBlock::parent_id.eq(test.id))
        .order_by(TwillBlock::position.asc())
        .get()
        .await?;

    let mut results = Map::new();
    let mut correct = 0_i64;
    for question in &questions {
        let answers = TwillBlock::query()
            .filter(TwillBlock::parent_id.eq(question.id))
            .order_by(TwillBlock::position.asc())
            .get()
            .await?;
        let correct_answers: HashSet<i64> = answers
            .iter()
            .filter(|answer| is_correct(answer))
            .map(|answer| answer.id)
            .collect();
        let user_answers: HashSet<i64> = input
            .answers
            .get(&question.id.to_string())
            .map(|answers| answers.iter().copied().collect())
            .unwrap_or_default();

        // PHP сравнивает array_diff в обе стороны; set-сравнение даёт тот же результат.
        let matches = correct_answers == user_answers;
        if matches {
            correct += 1;
        }
        results.insert(question.id.to_string(), json!(matches));
    }

    let total = questions.len() as i64;
    let incorrect = total - correct;
    let percentage = |value: i64| {
        if total == 0 {
            0
        } else {
            (value as f64 / total as f64 * 100.0).round() as i64
        }
    };

    Ok(Json(json!({
        "results": results,
        "stats": {
            "correct": correct,
            "incorrect": incorrect,
            "correctPercentage": percentage(correct),
            "incorrectPercentage": percentage(incorrect),
        },
    })))
}

fn is_correct(block: &TwillBlock) -> bool {
    let Ok(content) = serde_json::from_str::<Value>(&block.content) else {
        return false;
    };
    match content.get("correct") {
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_i64().unwrap_or(0) != 0,
        Some(Value::String(value)) => !value.is_empty() && value != "0",
        _ => false,
    }
}
