#![allow(unused_imports)]
use russenger_app::models::*;

#[tokio::main]
async fn main() -> Result<(), rusql_alchemy::Error> {
    let database = russenger_app::db().await?;
    rusql_alchemy_migration::cli(&database, "migrations", std::env::args().skip(1)).await?;
    Ok(())
}
