//! Quick reply responses.
//!
//! [`QuickReply`] describes one quick-reply button and [`QuickReplyModel`]
//! sends a message with a list of quick replies.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     let payload = Payload::new("/hello_world", Some(Data::new("HelloWorld")));
//!     let replies = vec![QuickReply::new("Button title", None, payload)];
//!     let model = QuickReplyModel::new(&req.user, "Choose an option:", replies);
//!     res.send(model).await?;
//!     Ok(())
//! }
//! ```
//!
//! [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages/quick-replies)
use serde::Serialize;

use super::ResponseModel;
use super::{payload::Payload, recipient::Recipient};

/// A quick-reply button shown above the message composer.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// let payload = Payload::new("/hello_world", Some(Data::new("HelloWorld")));
/// let reply = QuickReply::new("Button title", None, payload);
/// # let _ = reply;
/// ```
#[derive(Serialize, Debug)]
pub struct QuickReply {
    content_type: String,
    title: String,
    payload: String,
    image_url: Option<String>,
}

impl QuickReply {
    /// Creates a new quick reply.
    ///
    /// # Arguments
    ///
    /// * `title` - The button label.
    /// * `image_url` - An optional image URL shown with the button.
    /// * `payload` - The payload sent back when the button is pressed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let payload = Payload::new("/some_action", None);
    /// let reply = QuickReply::new("Button title", None, payload);
    /// # let _ = reply;
    /// ```
    pub fn new(title: impl ToString, image_url: Option<&String>, payload: Payload) -> Self {
        Self {
            content_type: "text".to_owned(),
            title: title.to_string(),
            payload: payload.to_string(),
            image_url: image_url.cloned(),
        }
    }
}

#[derive(Serialize, Debug)]
struct QuickMessage {
    text: String,
    quick_replies: Vec<QuickReply>,
}

/// A message containing quick-reply buttons.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// async fn some_action(res: Res, req: Req) -> Result<()> {
///     let payload = Payload::new("/some_action", None);
///     let reply = QuickReply::new("Button title", None, payload);
///     let model = QuickReplyModel::new(&req.user, "Message text", vec![reply]);
///     res.send(model).await?;
///     Ok(())
/// }
/// ```
#[derive(Debug, Serialize)]
pub struct QuickReplyModel<'q> {
    recipient: Recipient<'q>,
    messaging_type: &'q str,
    message: QuickMessage,
}

impl<'q> QuickReplyModel<'q> {
    /// Creates a new quick-reply message for `sender`.
    ///
    /// # Arguments
    ///
    /// * `sender` - The recipient's Facebook user ID.
    /// * `message` - The message text shown with the quick replies.
    /// * `quick_replies` - The quick-reply buttons.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let payload = Payload::new("/some_action", None);
    /// let reply = QuickReply::new("Button title", None, payload);
    /// let model = QuickReplyModel::new("sender_id", "Message text", vec![reply]);
    /// # let _ = model;
    /// ```
    pub fn new(
        sender: &'q str,
        message: impl ToString,
        quick_replies: impl IntoIterator<Item = QuickReply>,
    ) -> Self {
        Self {
            recipient: Recipient { id: sender },
            messaging_type: "RESPONSE",
            message: QuickMessage {
                text: message.to_string(),
                quick_replies: quick_replies.into_iter().collect(),
            },
        }
    }
}

impl ResponseModel for QuickReplyModel<'_> {
    const END_POINT: &'static str = "messages";
}
