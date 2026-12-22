use rusql_alchemy::Database;

pub mod models;
pub mod routes;

pub async fn db() -> Result<Database, rusql_alchemy::Error> {
    let db = Database::new_local("databse.db").await?;
    Ok(db)
}
