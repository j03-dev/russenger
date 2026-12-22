//! Response models for the Messenger Send API.
//!
//! Each model serializes a Messenger message payload and implements
//! [`ResponseModel`] so it can be sent with [`Res::send`](crate::core::response::Res::send).
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Hello!")).await?;
//!     Ok(())
//! }
//! ```
pub mod button;
pub mod generic;
pub mod get_started;
pub mod media;
pub mod next;
pub mod payload;
pub mod persistent_menu;
pub mod quick_replies;
pub mod recipient;
pub mod sender_action;
pub mod text;

use serde::Serialize;

/// A serializable response payload that can be sent to a Messenger user.
pub trait ResponseModel: Serialize {
    /// The Graph API endpoint used by [`Res::send`](crate::core::response::Res::send).
    const END_POINT: &'static str;

    /// Returns the endpoint for this response model.
    fn get_endpoint(&self) -> &'static str {
        Self::END_POINT
    }
}

pub mod data {
    use crate::error::Result;
    use serde::{Deserialize, Serialize};

    const MAX_VALUE_AUTHORIZED: usize = 500;
    const MIN_PAGE: usize = 0;
    pub const MAX_PAGE: usize = 10;

    /// A pagination range: `(start, end)`.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Page(pub usize, pub usize);

    impl Page {
        /// Advances the page range by [`MAX_PAGE`] elements.
        pub fn next(&mut self) {
            self.0 += MAX_PAGE;
            self.1 += MAX_PAGE;
        }
    }

    impl Default for Page {
        fn default() -> Self {
            Self(MIN_PAGE, MAX_PAGE)
        }
    }

    trait Verify {
        fn verify(&self) -> String;
    }

    impl Verify for String {
        fn verify(&self) -> String {
            if self.len() >= MAX_VALUE_AUTHORIZED {
                self[..MAX_VALUE_AUTHORIZED].to_string()
            } else {
                self.clone()
            }
        }
    }

    /// Message data attached to a [`Payload`](super::payload::Payload) or request.
    ///
    /// Values are serialized to JSON. Values longer than 500 characters are
    /// truncated.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::response_models::data::{Data, Page};
    ///
    /// let data = Data::new_with_page("value", Some(Page::default()));
    /// let value: String = data.get_value().unwrap();
    /// let page = data.get_page();
    /// # let _ = (value, page);
    /// ```
    #[derive(Debug, Default, Clone, Deserialize, Serialize)]
    pub struct Data {
        value: String,
        page: Option<Page>,
    }

    impl Data {
        /// Creates a new `Data` with no pagination.
        pub fn new(value: impl Serialize) -> Self {
            let value = serde_json::to_string(&value).unwrap_or_default().verify();
            Self { value, page: None }
        }

        /// Creates a new `Data` with an optional pagination range.
        pub fn new_with_page(value: impl Serialize, page: Option<Page>) -> Self {
            let value = serde_json::to_string(&value).unwrap_or_default().verify();
            Self { value, page }
        }

        /// Returns a copy of this data advanced to the next page.
        pub fn next(&self) -> Self {
            let mut page = self.page.clone().unwrap_or_default();
            page.next();
            Self {
                page: Some(page),
                ..self.clone()
            }
        }

        /// Deserializes the stored JSON value into `T`.
        ///
        /// # Errors
        ///
        /// Returns an error if the stored value is not valid JSON for `T`.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use russenger::response_models::data::Data;
        ///
        /// let data = Data::new("value");
        /// let value: String = data.get_value().unwrap();
        /// assert_eq!(value, "value");
        /// ```
        pub fn get_value<T: for<'a> Deserialize<'a>>(&self) -> Result<T> {
            Ok(serde_json::from_str::<T>(&self.value)?)
        }

        /// Returns the pagination range, if one is set.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use russenger::response_models::data::{Data, Page};
        ///
        /// let data = Data::new_with_page("value", Some(Page::default()));
        /// let page = data.get_page();
        /// # let _ = page;
        /// ```
        pub fn get_page(&self) -> Option<Page> {
            self.page.clone()
        }
    }
}
