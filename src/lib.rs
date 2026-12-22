use rusql_alchemy::Database;

pub mod models;
pub mod routes;

pub async fn db() -> Result<Database, rusql_alchemy::Error> {
    let db = Database::new("sqlite://databse.db").await?;
    Ok(db)
}
