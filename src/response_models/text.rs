//! Text message responses.
//!
//! Use [`TextModel`] to send a plain text message to a user.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Hello World!")).await?;
//!     Ok(())
//! }
//! ```
use serde::Serialize;

use super::recipient::Recipient;
use super::ResponseModel;

#[derive(Serialize)]
struct Text {
    text: String,
}

/// A text message response.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// async fn index(res: Res, req: Req) -> Result<()> {
///     res.send(TextModel::new(&req.user, "Hello World!")).await?;
///     Ok(())
/// }
/// ```
///
/// [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages#sending_text)
#[derive(Serialize)]
pub struct TextModel<'s> {
    recipient: Recipient<'s>,
    messaging_type: &'s str,
    message: Text,
}

impl<'s> TextModel<'s> {
    /// Creates a new text message addressed to `recipient`.
    ///
    /// The Messenger API limits text messages to 2000 characters.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let message = TextModel::new("sender_id", "Hello, world!");
    /// # let _ = message;
    /// ```
    pub fn new(sender: &'s str, text: impl ToString) -> Self {
        Self {
            recipient: Recipient { id: sender },
            messaging_type: "RESPONSE",
            message: Text {
                text: text.to_string(),
            },
        }
    }
}

impl ResponseModel for TextModel<'_> {
    const END_POINT: &'static str = "messages";
}
