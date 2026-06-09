use sqlx::AssertSqlSafe;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let admin_url = std::env::var("ADMIN_URL").expect("ADMIN_URL not found");
    let pooler_url = std::env::var("DATABASE_URL").expect("DATABASE_URL not found");
    let db_name = "tenant_c_db";

    let admin_pool = PgPoolOptions::new()
        .connect(&admin_url)
        .await
        .expect("Admin connect error");

    /*
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1)"
    )
    .bind(db_name)
    .fetch_one(&admin_pool)
    .await
    .expect("Check error");

    if !exists {
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {}", db_name)))
            .execute(&admin_pool)
            .await
            .expect("Create error");
    }
    */

    let _ = sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {}", db_name)))
        .execute(&admin_pool)
        .await;

    admin_pool.close().await;

    let base_url = pooler_url.replace("/postgres", &format!("/{}", db_name));

    let tenant_url = if base_url.contains('?') {
        format!("{}&statement_cache_capacity=0", base_url)
    } else {
        format!("{}?statement_cache_capacity=0", base_url)
    };
    let tenant_pool = PgPoolOptions::new()
        .connect(&tenant_url)
        .await
        .expect("Tenant connect error");

    sqlx::migrate!("./migrations")
        .run(&tenant_pool)
        .await
        .expect("Migration failed");

    println!("Done");
}
