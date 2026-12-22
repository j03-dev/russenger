//! The [`Res`] type, used by handlers to send messages and redirect users.
//!
//! # Examples
//!
//! Send a response to a user on Action
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Hello World")).await?;
//!
//!     Ok(())
//! }
//! ```
use reqwest::Response;
use serde::Serialize;
use std::sync::Arc;

use crate::error::Result;
use crate::{db::Db, response_models::ResponseModel};

/// A response handle for sending messages to the current user.
///
/// `Res` also tracks the sender ID so handlers can redirect the user to another
/// action path.
///
/// # Examples
///
/// Sending a response to a user:
///
/// ```rust
/// use russenger::prelude::*;
///
/// async fn index(res: Res, req: Req) -> Result<()> {
///     let response_model = TextModel::new("sender_id", "Hello, user1!");
///     let send_result = res.send(response_model).await?;
///     Ok(())
/// }
///
/// ```
///
/// # Methods
///
/// * [`send`](Res::send): Sends a response model to the user.
/// * [`redirect`](Res::redirect): Sets the user's next action path.
pub struct Res {
    db: Arc<Db>,
    sender_id: String,
    facebook_api_version: String,
    page_access_token: String,
}

impl Res {
    /// Sends a response model to the user.
    ///
    /// # Arguments
    ///
    /// * `response_model`: A `ResponseModel` that represents the response to be sent.
    ///
    /// # Returns
    ///
    /// The response body returned by the Facebook Graph API.
    ///
    /// # Errors
    ///
    /// Returns an error message if the request fails or the API returns a
    /// non-success status.
    pub async fn send<T: ResponseModel>(&self, response_model: T) -> Result<String, String> {
        let url_api = format!(
            "https://graph.facebook.com/{version}/me/{endpoint}?access_token={token}",
            endpoint = response_model.get_endpoint(),
            version = self.facebook_api_version,
            token = self.page_access_token
        );

        match fetch_post(&url_api, response_model).await {
            Ok(response) => {
                if response.status().is_success() {
                    Ok(response.text().await.unwrap())
                } else {
                    Err(response.text().await.unwrap())
                }
            }
            Err(err) => Err(err.to_string()),
        }
    }

    /// Creates a new response handle.
    pub fn new(
        sender_id: &str,
        db: Arc<Db>,
        facebook_api_version: String,
        page_access_token: String,
    ) -> Self {
        Self {
            db,
            sender_id: sender_id.to_owned(),
            facebook_api_version,
            page_access_token,
        }
    }

    /// Sets the user's saved action path for their next message.
    ///
    /// # Errors
    ///
    /// Returns an error if the database update fails.
    pub async fn redirect(&self, path: &str) -> Result<()> {
        self.db.set_path(&self.sender_id, path).await?;
        Ok(())
    }
}

async fn fetch_post<T: Serialize>(url: &str, body: T) -> Result<Response> {
    Ok(reqwest::Client::new().post(url).json(&body).send().await?)
}
