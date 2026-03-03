use axum::{extract::State, http::StatusCode, Json};
use serde_json::{json, Value};
use sqlx::PgPool;

use reqwest;

use crate::models::user::{CreateUser, LoginUser, User, WxLoginPayload, WxSessionResponse};

pub async fn register(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let password_hash = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, email, password_hash) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&password_hash)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    Ok(Json(json!({
        "success": true,
        "user": {
            "id": user.id,
            "username": user.username,
            "email": user.email
        }
    })))
}

pub async fn login(
    State(pool): State<PgPool>,
    Json(payload): Json<LoginUser>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1")
        .bind(&payload.username)
        .fetch_one(&pool)
        .await
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()))?;

    let valid = bcrypt::verify(&payload.password, &user.password_hash)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !valid {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()));
    }

    Ok(Json(json!({
        "success": true,
        "user": {
            "id": user.id,
            "username": user.username,
            "email": user.email
        }
    })))
}

// ─────────────────────────────────────────────────
// POST /api/wx-login
//
// 流程：
//   1. 用 code 调微信接口换取 openid
//   2. 用 openid 查用户表
//      - 存在 → 直接返回 user_id
//      - 不存在 → 自动插入新用户，返回新 user_id
// ──────────────────────────────────────────────s───
#[utoipa::path(
    post,
    path = "/api/wx_login",
    request_body = WxLoginPayload,
    responses(
        (status = 200, description = "Get todo success", body = String)
    )
)]
pub async fn wx_login(
    State(pool): State<PgPool>,
    Json(payload): Json<WxLoginPayload>,
) -> Result<Json<Value>, (StatusCode, String)> {
    // ── Step 1: 用 code 换 openid ─────────────────
    let app_id = "wx7a5e27322466c98c"; // ← 替换为你的 AppID
    let app_secret = "b53c45eba5934b7fbef416f97214facb"; // ← 替换为你的 AppSecret

    let wx_url = format!(
        "https://api.weixin.qq.com/sns/jscode2session\
         ?appid={}&secret={}&js_code={}&grant_type=authorization_code",
        app_id, app_secret, payload.code
    );

    // 调用微信接口
    let wx_resp = reqwest::get(wx_url.as_str()) // ← 加 .as_str() 明确类型
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("请求微信接口失败: {}", e),
            )
        })?
        .json::<WxSessionResponse>()
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("解析微信响应失败: {}", e),
            )
        })?;

    // 微信返回错误码时（如 code 过期/非法）
    if let Some(errcode) = wx_resp.errcode {
        if errcode != 0 {
            return Err((
                StatusCode::UNAUTHORIZED,
                format!(
                    "微信登录失败: {} (errcode: {})",
                    wx_resp.errmsg.unwrap_or_default(),
                    errcode
                ),
            ));
        }
    }

    let openid = wx_resp
        .openid
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "微信未返回 openid".to_string()))?;

    // ── Step 2: 查用户表，不存在则自动注册 ──────────
    // 用 INSERT ... ON CONFLICT DO NOTHING + SELECT 两步走，
    // 保证并发安全，无需事务
    sqlx::query(
        r#"
        INSERT INTO users (openid)
        VALUES ($1)
        ON CONFLICT (openid) DO NOTHING
        "#,
    )
    .bind(&openid)
    .execute(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("数据库写入失败: {}", e),
        )
    })?;

    // 查出 user_id
    let user = sqlx::query_as::<_, User>("SELECT id, openid FROM users WHERE openid = $1")
        .bind(&openid)
        .fetch_one(&pool)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("查询用户失败: {}", e),
            )
        })?;

    // ── Step 3: 返回给前端 ────────────────────────
    // openid 作为前端唯一标识存入 Storage
    // user_id 用于后续所有业务接口的 user_id 参数
    Ok(Json(json!({
        "success": true,
        "user_id": user.id,
        "openid":  openid,
    })))
}
