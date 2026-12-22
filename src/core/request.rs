//! The [`Req`] type, representing an incoming message from a Messenger user.
//!
//! A handler receives a [`Req`] together with a [`Res`](crate::core::response::Res) and can
//! read the sender ID, message data, host, and database handle from it.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn hello_world(res: Res, req: Req) -> Result<()> {
//!     let message: String = req.data.get_value()?;
//!     res.send(TextModel::new(&req.user, &message)).await?;
//!     Ok(())
//! }
//! ```
use std::sync::Arc;

use crate::db::Db;
use crate::response_models::data::Data;

/// A request received from a Messenger user.
#[derive(Clone)]
pub struct Req {
    /// The Facebook user ID of the sender.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// async fn hello_world(res: Res, req: Req) -> Result<()> {
    ///     let user: String = req.user;
    ///     res.send(TextModel::new(&user, "Hello, world!")).await?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub user: String,

    /// The application database handle.
    ///
    /// Use [`Db::conn`](crate::db::Db::conn) directly when working with
    /// `rusql_alchemy` models.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// async fn index(res: Res, req: Req) -> Result<()> {
    ///     res.send(TextModel::new(&req.user, "Choose an option")).await?;
    ///     res.redirect("/next").await?;
    ///     Ok(())
    /// }
    /// ```
    pub db: Arc<Db>,

    /// The user's message data, such as text or a quick-reply payload.
    ///
    /// Use [`Data::get_value`](crate::response_models::data::Data::get_value)
    /// to deserialize the message payload.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// async fn index(res: Res, req: Req) -> Result<()> {
    ///     let input: String = req.data.get_value()?;
    ///     res.send(TextModel::new(&req.user, &input)).await?;
    ///     Ok(())
    /// }
    /// ```
    pub data: Data,

    /// The host and port of the running server.
    ///
    /// Useful for building URLs to files served from the `static` directory.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// async fn index(res: Res, req: Req) -> Result<()> {
    ///     let image_url = format!("{host}/static/image.jpg", host = req.host);
    ///     let media = MediaModel::new(&req.user, "image", &image_url);
    ///     res.send(media).await?;
    ///     Ok(())
    /// }
    /// ```
    pub host: String,
}

impl Req {
    /// Creates a new request.
    ///
    /// # Arguments
    ///
    /// * `user` - The sender's Facebook user ID.
    /// * `db` - The application database handle.
    /// * `data` - The message data.
    /// * `host` - The host and port of the running server.
    pub fn new(user: &str, db: Arc<Db>, data: Data, host: &str) -> Self {
        Self {
            user: user.to_owned(),
            db,
            data,
            host: host.to_owned(),
        }
    }

    /// Returns a copy of this request with a different [`Data`] payload.
    ///
    /// All other fields, including the user and database handle, are preserved.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// async fn home(res: Res, req: Req) -> Result<()> {
    ///     let user_input: String = req.data.get_value()?;
    ///     let updated_req = req.new_from(Data::new(user_input));
    ///     next_action(res, updated_req).await?;
    ///     Ok(())
    /// }
    ///
    /// async fn next_action(res: Res, req: Req) -> Result<()> {
    ///     let user_input: String = req.data.get_value()?;
    ///     res.send(TextModel::new(&req.user, user_input)).await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn new_from(self, data: Data) -> Self {
        Self { data, ..self }
    }
}
