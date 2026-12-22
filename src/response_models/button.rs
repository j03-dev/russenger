//! Button and button-template messages.
//!
//! [`Button`] describes a single button and [`ButtonModel`] wraps a list of
//! buttons in a Messenger button template message.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     let buttons = vec![Button::Postback {
//!         title: "Click me",
//!         payload: Payload::new("/hello_world", Some(Data::new("HelloWorld"))),
//!     }];
//!     res.send(ButtonModel::new(&req.user, "Choose an option", buttons)).await?;
//!     Ok(())
//! }
//! ```
use serde::Serialize;
use serde_json::json;
use serde_json::value::Value;

use super::{payload::Payload, recipient::Recipient, ResponseModel};

/// A button shown in a Messenger button template.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// let account_link = Button::AccountLink { url: "https://example.com" };
/// let web_url = Button::WebUrl {
///     title: "Visit website",
///     url: "https://example.com",
/// };
/// let postback = Button::Postback {
///     title: "Click me",
///     payload: Payload::new("/hello_world", Some(Data::new("HelloWorld"))),
/// };
/// let phone = Button::PhoneNumber {
///     title: "Call me",
///     payload: Payload::new("/call", None),
/// };
/// # let _ = (account_link, web_url, postback, phone);
/// ```
#[derive(Clone, Debug, Serialize)]
pub enum Button<T: ToString> {
    AccountUnlink,
    AccountLink { url: T },
    WebUrl { title: T, url: T },
    Postback { title: T, payload: Payload },
    PhoneNumber { title: T, payload: Payload },
}

impl<T: ToString> Button<T> {
    pub(crate) fn to_value(&self) -> Value {
        match self {
            Self::AccountUnlink => json!({"type": "account_unlink"}),
            Self::AccountLink { url } => json!({"type": "account_link", "url": url.to_string()}),
            Self::WebUrl { title, url } => json!({
                "type": "web_url",
                "title": title.to_string(),
                "url": url.to_string()
            }),
            Self::Postback { title, payload } | Self::PhoneNumber { title, payload } => json!({
                "type": "postback",
                "title": title.to_string(),
                "payload": payload.to_string()
            }),
        }
    }
}

#[derive(Serialize)]
struct ButtonPayload<'p> {
    template_type: &'p str,
    text: &'p str,
    buttons: Vec<Value>,
}

#[derive(Serialize)]
struct ButtonAttachment<'a> {
    #[serde(rename = "type")]
    r#type: &'a str,
    payload: ButtonPayload<'a>,
}
/// A button-template message containing a text prompt and up to three buttons.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// async fn index(res: Res, req: Req) -> Result<()> {
///     let buttons = vec![Button::WebUrl {
///         title: "Click me",
///         url: "https://example.com",
///     }];
///     res.send(ButtonModel::new(&req.user, "Option", buttons)).await?;
///     Ok(())
/// }
/// ```
///
/// [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages/template/button)
#[derive(Serialize)]
pub struct ButtonModel<'b> {
    recipient: Recipient<'b>,
    message: Value,
}

impl<'b> ButtonModel<'b> {
    /// Creates a new button-template message for `sender`.
    ///
    /// # Arguments
    ///
    /// * `sender` - The recipient's Facebook user ID.
    /// * `text` - The prompt text shown above the buttons.
    /// * `buttons` - The buttons to display.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let buttons = vec![Button::WebUrl {
    ///     title: "Click me",
    ///     url: "https://example.com",
    /// }];
    /// let model = ButtonModel::new("sender_id", "Option", buttons);
    /// # let _ = model;
    /// ```
    pub fn new(
        sender: &'b str,
        text: &'b str,
        buttons: impl IntoIterator<Item = Button<impl ToString>>,
    ) -> Self {
        let buttons = buttons
            .into_iter()
            .map(|button| button.to_value())
            .collect();
        Self {
            recipient: Recipient { id: sender },
            message: json!({
                "attachment": ButtonAttachment {
                    r#type: "template",
                    payload: ButtonPayload {
                        template_type: "button",
                        text ,
                        buttons
                    }
                }
            }),
        }
    }
}

impl ResponseModel for ButtonModel<'_> {
    const END_POINT: &'static str = "messages";
}
