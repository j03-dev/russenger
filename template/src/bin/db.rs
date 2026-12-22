#![allow(unused_imports)]
use {{project-name}}::models::*;

#[tokio::main]
async fn main() -> Result<(), rusql_alchemy::Error> {
    let database = {{project-name}}::database().await?;
    rusql_alchemy_migration::cli(&database, "migrations", std::env::args().skip(1)).await?;
    Ok(())
}
