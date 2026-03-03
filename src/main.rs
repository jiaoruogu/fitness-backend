mod db;
mod handlers;
mod models;

use axum::{
    routing::{delete, get, post},
    Router,
};
use dotenv::dotenv;
use std::env;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    // 1. 注册所有的 Handler 函数（现在先填一个测试）
    paths(
        handlers::user::wx_login, 
    ),
    // 2. 注册所有在接口中用到的数据模型
    components(
        schemas(models::user::WxLoginPayload)
    ),
    tags(
        (name = "Fitness-Backend", description = "健身打卡系统 API")
    )
)]
struct ApiDoc;



#[tokio::main]
async fn main() {
    // 加载 .env 文件（Docker 环境下不需要，但本地开发需要）
    dotenv().ok();

    // 初始化日志
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "fitness_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 读取配置
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let host = env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()); // Docker 中要用 0.0.0.0

    let port = env::var("APP_PORT").unwrap_or_else(|_| "8000".to_string());

    // 获取数据库连接
    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to create database pool");

    tracing::info!("✅ Database connected successfully");

    // 配置 CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 构建路由
    let app = Router::new()
    .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        // 用户路由
        .route("/api/register", post(handlers::user::register))
        .route("/api/login", post(handlers::user::login))
        .route("/api/wx_login", post(handlers::user::wx_login))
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
    let addr = format!("{}:{}", host, port);

    tracing::info!("🚀 Server starting on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| {
            tracing::error!("❌ Failed to bind to {}: {}", addr, e);
            std::process::exit(1);
        });

    tracing::info!("✅ Server is running on http://{}", addr);

    axum::serve(listener, app).await.unwrap_or_else(|e| {
        tracing::error!("❌ Server error: {}", e);
        std::process::exit(1);
    });
}
