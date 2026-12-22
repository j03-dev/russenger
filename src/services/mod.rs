//! Webhook request types and handlers.
//!
//! This module contains the deserialization types for Facebook Messenger
//! webhook events and the Actix handlers that process them.

pub mod handlers;

use actix_web::HttpResponse;
use serde::{Deserialize, Serialize};

/// The query parameters sent by Facebook when verifying a webhook.
#[derive(Debug, Deserialize)]
pub struct WebQuery {
    #[serde(rename = "hub.mode")]
    hub_mode: Option<String>,
    #[serde(rename = "hub.challenge")]
    hub_challenge: Option<String>,
    #[serde(rename = "hub.verify_token")]
    hub_verify_token: Option<String>,
}

impl WebQuery {
    /// Validates the verification token and returns the hub challenge.
    ///
    /// Requires the `VERIFY_TOKEN` environment variable to be set.
    pub fn get_hub_challenge(&self) -> HttpResponse {
        match (
            self.hub_mode.clone(),
            self.hub_challenge.clone(),
            self.hub_verify_token.clone(),
        ) {
            (Some(hub_mode), Some(hub_challenge), Some(token)) => {
                if hub_mode.eq("subscribe") && std::env::var("VERIFY_TOKEN").unwrap().eq(&token) {
                    HttpResponse::Ok().body(hub_challenge)
                } else {
                    HttpResponse::Unauthorized().body("Token mismatch")
                }
            }
            _ => HttpResponse::Unauthorized().body("Insufficient arguments provided"),
        }
    }
}

/// The sender of a Messenger webhook event.
#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Sender {
    /// The sender's Facebook user ID.
    pub id: String,
}

/// The payload of a quick-reply button.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct QuickReplyPayload {
    /// The serialized payload string.
    pub payload: String,
}

impl QuickReplyPayload {
    /// Returns the payload string.
    pub fn get_payload(&self) -> &String {
        &self.payload
    }
}

/// A Messenger message event.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Message {
    /// The message text, if present.
    pub text: Option<String>,
    /// The quick-reply payload, if present.
    pub quick_reply: Option<QuickReplyPayload>,
}

impl Message {
    /// Returns the message text, or an empty string if absent.
    pub fn get_text(&self) -> String {
        self.text.clone().unwrap_or_default()
    }

    /// Returns the quick-reply payload, if present.
    pub fn get_quick_reply(&self) -> Option<QuickReplyPayload> {
        self.quick_reply.clone()
    }
}

/// A postback event returned when a button is pressed.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Postback {
    /// The serialized payload string.
    pub payload: String,
}

impl Postback {
    /// Returns the payload string.
    pub fn get_payload(&self) -> &String {
        &self.payload
    }
}

/// A single messaging event in a webhook entry.
#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Messaging {
    /// The event sender.
    pub sender: Sender,
    /// The postback event, if present.
    pub postback: Option<Postback>,
    /// The message event, if present.
    pub message: Option<Message>,
}

/// A webhook entry containing one or more messaging events.
#[derive(Debug, Deserialize, Serialize)]
pub struct Entry {
    /// The messaging events in this entry.
    pub messaging: Vec<Messaging>,
}

/// The top-level body of a Messenger webhook request.
#[derive(Debug, Deserialize, Serialize)]
pub struct InComingData {
    /// The webhook entries.
    pub entry: Vec<Entry>,
}

impl InComingData {
    /// Returns the sender ID of the first messaging event.
    pub fn get_sender(&self) -> &String {
        &self.entry[0].messaging[0].sender.id
    }

    /// Returns the first message event, if present.
    pub fn get_message(&self) -> Option<Message> {
        self.entry[0].messaging[0].message.clone()
    }

    /// Returns the first postback event, if present.
    pub fn get_postback(&self) -> Option<Postback> {
        self.entry[0].messaging[0].postback.clone()
    }
}
