use axum::{
    extract::{State, Path, Query},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use chrono::NaiveDate;

use crate::models::fitness_record::{CreateFitnessRecord, FitnessRecord, DailyStats};

#[derive(Debug, Deserialize)]
pub struct DateQuery {
    pub user_id: i32,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

// 创建健身记录
pub async fn create_record(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateFitnessRecord>,
) -> Result<Json<Value>, (StatusCode, String)> {
    // 这里暂时使用user_id=1，后续可以从JWT token中获取
    let user_id = 1;

    let record = sqlx::query_as::<_, FitnessRecord>(
        r#"
        INSERT INTO fitness_records 
        (user_id, date, exercise, set_number, reps, weight, notes) 
        VALUES ($1, $2, $3, $4, $5, $6, $7) 
        RETURNING *
        "#
    )
    .bind(user_id)
    .bind(&payload.date)
    .bind(&payload.exercise)
    .bind(&payload.set_number)
    .bind(&payload.reps)
    .bind(&payload.weight)
    .bind(&payload.notes)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    Ok(Json(json!({
        "success": true,
        "record": record
    })))
}

// 获取所有记录
pub async fn get_records(
    State(pool): State<PgPool>,
    Query(params): Query<DateQuery>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let mut query = String::from("SELECT * FROM fitness_records WHERE user_id = $1");
    
    if params.start_date.is_some() {
        query.push_str(" AND date >= $2");
    }
    if params.end_date.is_some() {
        query.push_str(" AND date <= $3");
    }
    
    query.push_str(" ORDER BY date DESC, timestamp DESC");

    let mut sql_query = sqlx::query_as::<_, FitnessRecord>(&query)
        .bind(params.user_id);
    
    if let Some(start) = params.start_date {
        sql_query = sql_query.bind(start);
    }
    
    if let Some(end) = params.end_date {
        sql_query = sql_query.bind(end);
    }

    let records = sql_query
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(json!({
        "success": true,
        "records": records
    })))
}

// 删除记录
pub async fn delete_record(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let result = sqlx::query("DELETE FROM fitness_records WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Record not found".to_string()));
    }

    Ok(Json(json!({
        "success": true,
        "message": "Record deleted"
    })))
}

// 获取每日统计
pub async fn get_daily_stats(
    State(pool): State<PgPool>,
    Query(params): Query<DateQuery>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let stats = sqlx::query_as::<_, DailyStats>(
        r#"
        SELECT 
            date,
            COUNT(DISTINCT exercise) as exercise_count,
            COUNT(*) as total_sets
        FROM fitness_records
        WHERE user_id = $1
        GROUP BY date
        ORDER BY date DESC
        "#
    )
    .bind(params.user_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(json!({
        "success": true,
        "stats": stats
    })))
}