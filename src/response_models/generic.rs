//! Generic template messages.
//!
//! A generic template message contains a list of [`GenericElement`] cards, each
//! with a title, subtitle, image, and buttons. Use [`GenericModel`] to send it.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     let elements = vec![GenericElement::new(
//!         "Title",
//!         "https://example.com/image.jpg",
//!         "Subtitle",
//!         vec![Button::Postback {
//!             title: "Hello World",
//!             payload: Payload::new("/hello_world", Some(Data::new("Hello World!"))),
//!         }],
//!     )];
//!     res.send(GenericModel::new(&req.user, elements, None)).await?;
//!     Ok(())
//! }
//! ```
//!
//! [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages/template/generic)
use core::panic;
use serde::Serialize;
use serde_json::value::Value;

use super::{
    button::Button,
    data::{Page, MAX_PAGE},
    recipient::Recipient,
    ResponseModel,
};

/// A single card in a generic template message.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// let element = GenericElement::new(
///     "Title",
///     "https://example.com/image.jpg",
///     "Subtitle",
///     vec![Button::Postback {
///         title: "Hello World",
///         payload: Payload::new("/hello_world", Some(Data::new("Hello World!"))),
///     }],
/// );
/// # let _ = element;
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct GenericElement {
    title: String,
    image_url: String,
    subtitle: String,
    buttons: Vec<Value>,
}

impl GenericElement {
    /// Creates a new generic template element.
    ///
    /// # Arguments
    ///
    /// * `title` - The card title.
    /// * `image_url` - The card image URL.
    /// * `subtitle` - The card subtitle.
    /// * `buttons` - Up to three buttons.
    ///
    /// # Panics
    ///
    /// Panics if more than three buttons are provided.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let element = GenericElement::new(
    ///     "Title",
    ///     "https://example.com/image.jpg",
    ///     "Subtitle",
    ///     vec![Button::Postback {
    ///         title: "Hello World",
    ///         payload: Payload::new("/hello_world", Some(Data::new("Hello World!"))),
    ///     }],
    /// );
    /// # let _ = element;
    /// ```
    pub fn new(
        title: impl ToString,
        image_url: impl ToString,
        subtitle: impl ToString,
        buttons: impl IntoIterator<Item = Button<impl ToString>>,
    ) -> Self {
        let buttons: Vec<_> = buttons.into_iter().map(|btn| btn.to_value()).collect();
        if buttons.len() > 3 {
            panic!("Buttons must be three maximum")
        }
        Self {
            title: title.to_string(),
            image_url: image_url.to_string(),
            subtitle: subtitle.to_string(),
            buttons,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct GenericPayload {
    pub template_type: String,
    pub elements: Vec<GenericElement>,
}

#[derive(Debug, Clone, Serialize)]
struct Attachment {
    #[serde(rename = "type")]
    pub r#type: String,
    pub payload: GenericPayload,
}

#[derive(Debug, Clone, Serialize)]
struct GenericMessage {
    pub attachment: Attachment,
}

/// A generic template message containing [`GenericElement`] cards.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// async fn index(res: Res, req: Req) -> Result<()> {
///     let elements = vec![GenericElement::new(
///         "Title",
///         "https://example.com/image.jpg",
///         "Subtitle",
///         vec![Button::Postback {
///             title: "Hello World",
///             payload: Payload::new("/hello_world", Some(Data::new("Hello World!"))),
///         }],
///     )];
///     res.send(GenericModel::new(&req.user, elements, None)).await?;
///     Ok(())
/// }
/// ```
///
/// [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages/template/generic)
#[derive(Debug, Clone, Serialize)]
pub struct GenericModel<'g> {
    recipient: Recipient<'g>,
    messaging_type: &'g str,
    message: GenericMessage,
}

impl<'g> GenericModel<'g> {
    /// Creates a new generic template message for `sender`.
    ///
    /// # Arguments
    ///
    /// * `sender` - The recipient's Facebook user ID.
    /// * `elements` - The template cards.
    /// * `page` - An optional pagination range; when `None`, elements are
    ///   truncated to [`MAX_PAGE`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let elements = vec![GenericElement::new(
    ///     "Title",
    ///     "https://example.com/image.jpg",
    ///     "Subtitle",
    ///     vec![Button::Postback {
    ///         title: "Hello World",
    ///         payload: Payload::new("/hello_world", Some(Data::new("Hello World!"))),
    ///     }],
    /// )];
    /// let model = GenericModel::new("sender_id", elements, None);
    /// # let _ = model;
    /// ```
    pub fn new(
        sender: &'g str,
        elements: impl IntoIterator<Item = GenericElement>,
        page: Option<Page>,
    ) -> Self {
        let mut elements: Vec<GenericElement> = elements.into_iter().collect();
        if let Some(p) = page {
            elements = elements.into_iter().skip(p.0).take(p.1 - p.0).collect();
        } else if elements.len() >= MAX_PAGE {
            elements.truncate(MAX_PAGE);
        }
        Self {
            recipient: Recipient { id: sender },
            messaging_type: "RESPONSE",
            message: GenericMessage {
                attachment: Attachment {
                    r#type: "template".to_owned(),
                    payload: GenericPayload {
                        template_type: "generic".to_owned(),
                        elements,
                    },
                },
            },
        }
    }
}

impl ResponseModel for GenericModel<'_> {
    const END_POINT: &'static str = "messages";
}
