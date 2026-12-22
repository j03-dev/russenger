//! Media message responses.
//!
//! Use [`MediaModel`] to send an image or video by URL.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn send_file_from_static_dir(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Sending file... Please wait!")).await?;
//!     let url = format!("{host}/static/video.mp4", host = req.host);
//!     res.send(MediaModel::new(&req.user, "video", &url)).await?;
//!     Ok(())
//! }
//! ```
use serde::Serialize;

use super::recipient::Recipient;
use super::ResponseModel;

#[derive(Serialize)]
struct MediaPayload<'p> {
    url: &'p str,
    is_reusable: bool,
}

#[derive(Serialize)]
struct MediaAttachment<'a> {
    #[serde(rename = "type")]
    r#type: &'a str,
    payload: MediaPayload<'a>,
}

#[derive(Serialize)]
struct Attachment<'s> {
    attachment: MediaAttachment<'s>,
}

/// An image or video message attachment.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// let message = MediaModel::new("sender_id", "image", "https://example.com/image.jpg");
/// # let _ = message;
/// ```
///
/// [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages/template/media)
#[derive(Serialize)]
pub struct MediaModel<'m> {
    messaging_type: &'m str,
    recipient: Recipient<'m>,
    message: Attachment<'m>,
}

impl<'m> MediaModel<'m> {
    /// Creates a new media message addressed to `recipient`.
    ///
    /// # Arguments
    ///
    /// * `sender` - The recipient's Facebook user ID.
    /// * `media_type` - Either `"image"` or `"video"`.
    /// * `url` - The media file URL.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let message = MediaModel::new("sender_id", "image", "https://example.com/image.jpg");
    /// # let _ = message;
    /// ```
    pub fn new(sender: &'m str, media_type: &'m str, url: &'m str) -> Self {
        Self {
            messaging_type: "RESPONSE",
            recipient: Recipient { id: sender },
            message: Attachment {
                attachment: MediaAttachment {
                    r#type: media_type,
                    payload: MediaPayload {
                        url,
                        is_reusable: true,
                    },
                },
            },
        }
    }
}

impl ResponseModel for MediaModel<'_> {
    const END_POINT: &'static str = "messages";
}
