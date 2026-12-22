//! Persistent menu responses.
//!
//! Use [`PersistentMenuModel`] to configure the always-available menu inside a
//! Messenger conversation.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(GetStartedButtonModel::new(Payload::default())).await?;
//!     let buttons = vec![Button::Postback {
//!         title: "Option 1",
//!         payload: Payload::new("/option_1", None),
//!     }];
//!     res.send(PersistentMenuModel::new(&req.user, buttons)).await?;
//!     Ok(())
//! }
//! ```
use super::button::Button;
use super::ResponseModel;
use serde::Serialize;
use serde_json::value::Value;

#[derive(Serialize)]
struct Menu<'m> {
    locale: &'m str,
    composer_input_disabled: bool,
    call_to_actions: Vec<Value>,
}

/// A persistent menu configuration for a Messenger user or page.
///
/// [Facebook documentation](https://developers.facebook.com/docs/messenger-platform/send-messages/persistent-menu)
#[derive(Serialize)]
pub struct PersistentMenuModel<'p> {
    psid: &'p str,
    persistent_menu: Vec<Menu<'p>>,
}

impl<'p> PersistentMenuModel<'p> {
    /// Creates a new persistent menu for `sender`.
    ///
    /// # Arguments
    ///
    /// * `sender` - The recipient's Facebook user ID.
    /// * `buttons` - The menu buttons.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let buttons = vec![Button::Postback {
    ///     title: "Option 1",
    ///     payload: Payload::new("/option_1", None),
    /// }];
    /// let menu = PersistentMenuModel::new("sender_id", buttons);
    /// # let _ = menu;
    /// ```
    pub fn new(sender: &'p str, buttons: impl IntoIterator<Item = Button<impl ToString>>) -> Self {
        let buttons: Vec<_> = buttons.into_iter().map(|btn| btn.to_value()).collect();

        Self {
            psid: sender,
            persistent_menu: vec![Menu {
                locale: "default",
                composer_input_disabled: false,
                call_to_actions: buttons,
            }],
        }
    }
}

impl ResponseModel for PersistentMenuModel<'_> {
    const END_POINT: &'static str = "custom_user_settings";
}
