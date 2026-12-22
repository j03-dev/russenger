//! Postback and quick-reply payloads.
//!
//! A [`Payload`] contains an action path and optional [`Data`] sent back to
//! the bot when a button or quick reply is pressed.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! let data = Data::new("HelloWorld");
//! let payload = Payload::new("/hello_world", Some(data));
//! assert_eq!(payload.get_path(), "/hello_world");
//! ```
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::data::Data;
/// An action path and optional data returned when a button is pressed.
///
/// `Payload` serializes to JSON when converted to a `String` and implements
/// [`FromStr`] for parsing it back.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// let payload = Payload::new("/hello_world", Some(Data::new("HelloWorld")));
/// let json = payload.to_string();
/// let parsed: Payload = json.parse().unwrap();
/// assert_eq!(parsed.get_path(), "/hello_world");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payload {
    action_path: String,
    data: Option<Data>,
}

impl Payload {
    /// Creates a new payload pointing to `action_path`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// let payload = Payload::new("/some_action", None);
    /// assert_eq!(payload.get_path(), "/some_action");
    /// ```
    pub fn new(action_path: &str, data: Option<Data>) -> Self {
        Self {
            action_path: action_path.to_owned(),
            data,
        }
    }

    /// Returns the action path associated with the payload.
    pub fn get_path(&self) -> String {
        self.action_path.clone()
    }

    /// Returns the attached data, or an empty [`Data`] if none was set.
    pub fn get_data(&self) -> Data {
        self.data.clone().unwrap_or_default()
    }
}

impl FromStr for Payload {
    type Err = String;

    fn from_str(payload: &str) -> Result<Self, String> {
        serde_json::from_str(payload).map_err(|err| err.to_string())
    }
}

impl std::fmt::Display for Payload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json_string) => write!(f, "{}", json_string),
            Err(_) => write!(f, ""), // Outputs an empty string if there is an error in serialization
        }
    }
}

impl Default for Payload {
    fn default() -> Self {
        Payload {
            action_path: "/".to_owned(),
            data: None,
        }
    }
}
