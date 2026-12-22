//! Get Started button response.
//!
//! Use [`GetStartedButtonModel`] to configure the button shown when a user
//! starts a conversation with the bot for the first time.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(GetStartedButtonModel::new(Payload::default())).await?;
//!     Ok(())
//! }
//! ```
use serde::Serialize;

use super::{payload::Payload, ResponseModel};

/// A Messenger Get Started button configuration.
#[derive(Debug, Clone, Serialize)]
pub struct GetStartedButtonModel {
    get_started: serde_json::Value,
}

impl GetStartedButtonModel {
    /// Creates a new Get Started button that sends `payload` when pressed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let model = GetStartedButtonModel::new(Payload::default());
    /// # let _ = model;
    /// ```
    pub fn new(payload: Payload) -> Self {
        Self {
            get_started: serde_json::json!({"payload": payload}),
        }
    }
}

impl ResponseModel for GetStartedButtonModel {
    const END_POINT: &'static str = "messenger_profile";
}
