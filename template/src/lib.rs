use rusql_alchemy::Database;

pub mod models;
pub mod routes;

pub async fn database() -> Result<Database, rusql_alchemy::Error> {
    {% if database == "turso" -%}
    let db = Database::new_local("database.db").await?;
    {% else -%}
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "{{database}}://database.db".to_string());
    let db = Database::new(&database_url).await?;
    {% endif -%}
    Ok(db)
}
