//! Actix HTTP handlers for the Messenger webhook endpoints.

use std::{io, str::FromStr, sync::Arc};

use actix_web::{dev, get, post, web, HttpResponse};

use crate::{
    core::{request::Req, response::Res, router::Router},
    db::Db,
    error::Result,
    response_models::{data::Data, payload::Payload},
    App,
};

use super::{InComingData, WebQuery};

enum Message<'a> {
    Payload(&'a str, &'a str, &'a str, Arc<Db>, String, String),
    TextMessage(&'a str, &'a str, &'a str, Arc<Db>, String, String),
}

async fn handle(message: Message<'_>, router: Arc<Router>) -> Result<()> {
    match message {
        Message::Payload(user, payload, host, db, version, token) => {
            let payload = Payload::from_str(payload).unwrap_or_default();
            let data = payload.get_data();
            let res = Res::new(user, db.clone(), version, token);
            let req = Req::new(user, db, data, host);
            let path = payload.get_path();
            let action = router.routes.get(&path).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("Action not found  for path {path}"),
                )
            })?;
            action(res, req).await?
        }
        Message::TextMessage(user, text_message, host, db, version, token) => {
            let path = db.get_path(user).await?.unwrap_or("/".to_string());
            let res = Res::new(user, db.clone(), version, token);
            let req = Req::new(user, db, Data::new(text_message), host);
            let action = router.routes.get(&path).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("Action not found  for path {path}"),
                )
            })?;
            action(res, req).await?
        }
    }

    Ok(())
}

/// Handles the `GET /webhook` verification request from Facebook.
#[get("/webhook")]
pub async fn webhook_verify(web_query: web::Query<WebQuery>) -> HttpResponse {
    web_query.get_hub_challenge()
}

/// Handles incoming `POST /webhook` Messenger events.
#[post("/webhook")]
pub async fn webhook_core(
    data: web::Json<InComingData>,
    app_state: web::Data<App>,
    conn: dev::ConnectionInfo,
) -> HttpResponse {
    let db = app_state.db.clone();
    let router = app_state.router.clone();
    let version = app_state.facebook_api_version.clone();
    let token = app_state.page_access_token.clone();

    let user = data.get_sender();
    let host = conn.host();

    db.create(user).await.unwrap();

    if app_state.action_lock.lock(user).await {
        if let Some(message) = data.get_message() {
            if let Some(quick_reply) = message.get_quick_reply() {
                let quick_reply_payload = quick_reply.get_payload();
                let payload = Message::Payload(
                    user,
                    quick_reply_payload,
                    host,
                    db,
                    version.to_string(),
                    token.to_string(),
                );
                let result = handle(payload, router).await;
                result.unwrap_or_else(|err| {
                    eprintln!("Error handling quick reply payload: {:?}", err)
                })
            } else {
                let text = message.get_text();
                let text_message = Message::TextMessage(
                    user,
                    &text,
                    host,
                    db,
                    version.to_string(),
                    token.to_string(),
                );
                let result = handle(text_message, router).await;
                result.unwrap_or_else(|err| eprintln!("Error handling text message: {:?}", err))
            }
        } else if let Some(postback) = data.get_postback() {
            let postback_payload = postback.get_payload();
            let payload = Message::Payload(
                user,
                postback_payload,
                host,
                db,
                version.to_string(),
                token.to_string(),
            );
            let result = handle(payload, router).await;
            result.unwrap_or_else(|err| eprintln!("Error handling postback payload: {:?}", err))
        }
        app_state.action_lock.unlock(user).await;
    }

    HttpResponse::Ok().finish()
}
