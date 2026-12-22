//! Database models used by Russenger.
//!
//! The [`RussengerUser`] model stores each Messenger user's ID and current
//! action path in the `russenger_user` table.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! use russenger::db::models::RussengerUser;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     let user = RussengerUser::get(
//!         kwargs!(facebook_user_id == req.user.as_str()),
//!         &req.db.conn,
//!     )
//!     .await?;
//!     if let Some(user) = user {
//!         res.send(TextModel::new(&req.user, user.action_path)).await?;
//!     }
//!     Ok(())
//! }
//! ```
use rusql_alchemy::prelude::*;

/// A Messenger user and their current action path.
///
/// This model maps to the `russenger_user` table. It is used internally by
/// [`Db`](crate::db::Db) to save and load routing state.
///
/// # Fields
///
/// * `facebook_user_id`: The user's Facebook ID (primary key).
/// * `action_path`: The path of the action to run on the next message (defaults to `/`).
/// * `at`: The timestamp when the user record was created.
#[cfg(not(feature = "turso"))]
#[derive(FromRow, Clone, Model)]
pub struct RussengerUser {
    #[field(primary_key = true)]
    pub facebook_user_id: String,

    #[field(default = '/')]
    pub action_path: String,

    #[field(default = "now")]
    pub at: DateTime,
}

#[cfg(feature = "turso")]
#[derive(serde::Deserialize, Clone, Model)]
pub struct RussengerUser {
    #[field(primary_key = true)]
    pub facebook_user_id: String,

    #[field(default = '/')]
    pub action_path: String,

    #[field(default = "now")]
    pub at: DateTime,
}
