use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc, NaiveDate};
use bigdecimal::BigDecimal;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct FitnessRecord {
    pub id: i64,
    pub user_id: Option<i32>,
    pub date: NaiveDate,
    pub exercise: String,
    pub set_number: i32,
    pub reps: i32,
    pub weight: Option<BigDecimal>,
    pub notes: Option<String>,
    pub timestamp: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateFitnessRecord {
    pub date: NaiveDate,
    pub exercise: String,
    pub set_number: i32,
    pub reps: i32,
    pub weight: Option<BigDecimal>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DailyStats {
    pub date: NaiveDate,
    pub exercise_count: Option<i64>,
    pub total_sets: Option<i64>,
}