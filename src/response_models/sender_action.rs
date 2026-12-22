//! Sender action responses such as typing indicators and read receipts.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(SenderActionModel::new(&req.user, MarkSeen)).await?;
//!     res.send(TextModel::new(&req.user, "Hello, world!")).await?;
//!     Ok(())
//! }
//! ```
//!
//! [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages/sender-actions)
use super::{recipient::Recipient, ResponseModel};
use serde::Serialize;

/// The type of sender action to send.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// let model = SenderActionModel::new("sender_id", MarkSeen);
/// # let _ = model;
/// ```
pub enum Actions {
    MarkSeen,
    TypingOn,
    TypingOff,
}

/// A sender action response (mark seen or typing on/off).
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// let model = SenderActionModel::new("sender_id", TypingOn);
/// # let _ = model;
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct SenderActionModel<'a> {
    messaging_type: &'a str,
    recipient: Recipient<'a>,
    sender_action: &'a str,
}

impl<'a> SenderActionModel<'a> {
    /// Creates a new sender action for `sender`.
    ///
    /// # Arguments
    ///
    /// * `sender` - The recipient's Facebook user ID.
    /// * `action` - The sender action to perform.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let model = SenderActionModel::new("sender_id", MarkSeen);
    /// # let _ = model;
    /// ```
    pub fn new(sender: &'a str, action: Actions) -> Self {
        let sender_action = match action {
            Actions::MarkSeen => "mark_seen",
            Actions::TypingOn => "typing_on",
            Actions::TypingOff => "typing_off",
        };
        Self {
            messaging_type: "RESPONSE",
            recipient: Recipient { id: sender },
            sender_action,
        }
    }
}

impl ResponseModel for SenderActionModel<'_> {
    const END_POINT: &'static str = "messages";
}
