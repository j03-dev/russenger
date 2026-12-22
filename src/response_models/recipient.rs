use serde::Serialize;

/// The recipient of a Messenger API request.
#[derive(Debug, Clone, Serialize)]
pub struct Recipient<'r> {
    /// The recipient's Facebook user ID.
    pub id: &'r str,
}
