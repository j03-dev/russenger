use rusql_alchemy::prelude::*;
pub use russenger::db::models::RussengerUser;

{% if database == "turso" -%}
#[derive(serde::Deserialize, Clone, Model)]
{% else -%}
#[derive(FromRow, Clone, Model)]
{% endif -%}
pub struct User {
{% if database == "postgres" -%}
    #[field(primary_key = true)]
    pub id: Serial,
{% else -%}
    #[field(primary_key = true, auto = true)]
    pub id: Integer,
{% endif -%}
    #[field(foreign_key = RussengerUser.facebook_user_id, unique = true, on_delete = "cascade")]
    pub russenger_user_id: String,
    #[field(size = 30, unique = true)]
    pub username: String,
    #[field(default = "now")]
    pub created_at: DateTime,
}
