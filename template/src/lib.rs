use rusql_alchemy::Database;

pub mod models;
pub mod routes;

pub async fn db() -> Result<Database, rusql_alchemy::Error> {
    // if turso
    let db = Database::new_local("databse.db").await?;
    // else
    let db = Database::new("sqlite://databse.db").await?;
    Ok(db)
}
