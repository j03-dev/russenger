//! Common imports for Russenger applications.
//!
//! Import everything needed for a bot with a single glob:
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Hello!")).await?;
//!     Ok(())
//! }
//! ```
//!
//! This re-exports [`Req`], [`Res`], [`Router`], response models, the
//! `rusql_alchemy` prelude, and [`App`].
pub use crate::core::{request::Req, response::Res, router::Router};
pub use crate::error::{self, Result};
pub use crate::response_models::{
    button::{Button, ButtonModel},
    data::Data,
    generic::{GenericElement, GenericModel},
    get_started::GetStartedButtonModel,
    media::MediaModel,
    next::NextModel,
    payload::Payload,
    persistent_menu::PersistentMenuModel,
    quick_replies::{QuickReply, QuickReplyModel},
    sender_action::{Actions::*, SenderActionModel},
    text::TextModel,
    ResponseModel,
};
pub use crate::router;
pub use crate::rusql_alchemy::{self, prelude::*};
pub use crate::App;
