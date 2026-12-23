//! Database access for Russenger.
//!
//! [`Db`] wraps a `rusql_alchemy` connection. The user action path is managed
//! internally by the webhook handlers, while the public `conn` field is
//! available for custom models and the `rusql_alchemy` ORM.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Choose an option")).await?;
//!     res.redirect("/next").await?;
//!     Ok(())
//! }
//! ```
pub mod models;

use models::RussengerUser;
use rusql_alchemy::prelude::*;

use crate::error::Result;

/// The application's database handle.
///
/// The `conn` field is public so custom models can use the `rusql_alchemy` ORM
/// directly. User action-path helpers are internal to Russenger.
#[derive(Clone)]
pub struct Db {
    pub conn: Connection,
}

/// Represents a database handle used for database operations.
impl Db {
    pub(crate) fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Creates a new user record if it does not already exist.
    ///
    /// Used internally when a webhook event is received.
    ///
    /// # Errors
    ///
    /// Returns an error if the lookup or insert fails.
    pub(crate) async fn create(&self, user_id: &str) -> Result<(), rusql_alchemy::Error> {
        if RussengerUser::get(kwargs!(facebook_user_id == user_id), &self.conn)
            .await?
            .is_none()
        {
            RussengerUser::create(kwargs!(facebook_user_id = user_id), &self.conn).await?;
        }
        Ok(())
    }

    /// Sets the action path for a user.
    ///
    /// Does nothing if the user does not exist.
    ///
    /// # Errors
    ///
    /// Returns an error if the database update fails.
    pub(crate) async fn set_path(
        &self,
        user_id: &str,
        path: &str,
    ) -> Result<(), rusql_alchemy::Error> {
        if let Some(mut user) =
            RussengerUser::get(kwargs!(facebook_user_id == user_id), &self.conn).await?
        {
            user.action_path = path.to_owned();
            user.update(&self.conn).await?;
        }
        Ok(())
    }

    /// Returns a user's saved action path, or `None` if the user is not found.
    ///
    /// Used internally to route incoming messages to the correct action.
    ///
    /// # Errors
    ///
    /// Returns an error if the database lookup fails.
    pub(crate) async fn get_path(&self, user_id: &str) -> Result<Option<String>> {
        Ok(
            RussengerUser::get(kwargs!(facebook_user_id == user_id), &self.conn)
                .await?
                .map(|user| user.action_path),
        )
    }
}
