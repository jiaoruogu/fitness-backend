mod db;
mod handlers;
mod models;

use axum::{
    routing::{get, post, delete},
    Router,
};
use dotenv::dotenv;
use std::env;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // 加载环境变量
    dotenv().ok();

    // 初始化日志
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "fitness_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 获取数据库连接
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to create pool");

    tracing::info!("Database connected successfully");

    // 配置 CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 构建路由
    let app = Router::new()
        // 用户路由
        .route("/api/register", post(handlers::user::register))
        .route("/api/login", post(handlers::user::login))
        // 健身记录路由
        .route("/api/records", post(handlers::fitness::create_record))
        .route("/api/records", get(handlers::fitness::get_records))
        .route("/api/records/:id", delete(handlers::fitness::delete_record))
        .route("/api/stats/daily", get(handlers::fitness::get_daily_stats))
        // 健康检查
        .route("/health", get(|| async { "OK" }))
        .layer(cors)
        .with_state(pool);

    // 启动服务器
    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{}:{}", host, port);

    tracing::info!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}