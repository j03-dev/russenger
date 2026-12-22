use rusql_alchemy::prelude::*;
pub use russenger::db::models::RussengerUser;

#[derive(FromRow, Clone, Model)]
pub struct User {
    #[field(primary_key = true, auto = true)]
    pub id: Option<Integer>,
    #[field(foreign_key = RussengerUser.facebook_user_id, unique = true, on_delete = "cascade")]
    pub russenger_user_id: String,
    #[field(size = 30, unique = true)]
    pub username: String,
}
