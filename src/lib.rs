//! # Russenger
//!
//! A Rust library for building Facebook Messenger bots.
//!
//! Russenger handles Messenger webhooks, user action routing, and response
//! serialization, and integrates with [`rusql_alchemy`] for persistence.
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use russenger::prelude::*;
//!
//! async fn index(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Hello!")).await?;
//!     Ok(())
//! }
//!
//! #[tokio::main(flavor = "current_thread")]
//! async fn main() -> Result<()> {
//!     let database = russenger::Database::new("sqlite://database.db").await?;
//!     App::init(database, "PAGE_ACCESS_TOKEN".to_string(), None, None)
//!         .await?
//!         .attach(Router::new().add("/", index))
//!         .launch()
//!         .await?;
//!     Ok(())
//! }
//! ```
//!
//! ## Modules
//!
//! - [`core`]: requests, responses, and routing.
//! - [`db`]: database handle and user model.
//! - [`prelude`]: common imports for applications.
//! - [`response_models`]: Messenger response payloads.
//! - [`services`]: webhook request types and handlers.
//!
//! ## Feature flags
//!
//! - `sqlite` (default): SQLite support.
//! - `postgres`: PostgreSQL support.
//! - `mysql`: MySQL support.
//! - `turso`: Turso support.
pub mod core;
pub mod db;
pub mod prelude;
pub mod response_models;
pub mod services;
pub mod error {
    pub type Error = Box<dyn std::error::Error + Send + Sync>;
    pub type Result<T, E = Error> = std::result::Result<T, E>;
}

use crate::db::Db;
use actix_files as fs;
use actix_web::{web, App as ActixApp, HttpServer};
pub use core::router::Router;
use error::Result;
pub use rusql_alchemy::{self, Database};
use std::{collections::HashSet, sync::Arc};
use tokio::sync::Mutex;

#[derive(Clone, Default)]
struct ActionLock {
    locked_users: Arc<Mutex<HashSet<String>>>,
}

impl ActionLock {
    async fn lock(&self, user: &str) -> bool {
        let mut locked_user = self.locked_users.lock().await;
        if !locked_user.contains(user) {
            locked_user.insert(user.to_string());
            true
        } else {
            false
        }
    }

    async fn unlock(&self, user: &str) {
        let mut locked_users = self.locked_users.lock().await;
        locked_users.remove(user);
    }
}

/// Application state and configuration for a Russenger bot.
///
/// `App` owns the database handle, the routing table, and the Facebook API
/// credentials used by the webhook handlers.
#[derive(Clone)]
pub struct App {
    db: Arc<Db>,
    router: Arc<Router>,
    action_lock: ActionLock,
    facebook_api_version: String,
    page_access_token: String,
    addr: (&'static str, u16),
}

impl App {
    /// Creates a new application instance.
    ///
    /// # Arguments
    ///
    /// * `database` - The database used to store user action paths.
    /// * `page_access_token` - The Facebook Page access token.
    /// * `facebook_api_version` - The Graph API version; defaults to `"v19"`.
    /// * `addr` - The address and port to bind; defaults to `("0.0.0.0", 5555)`.
    ///
    /// # Errors
    ///
    /// Returns an error if the application cannot be initialized.
    pub async fn init(
        database: Database,
        page_access_token: String,
        facebook_api_version: Option<String>,
        addr: Option<(&'static str, u16)>,
    ) -> Result<Self> {
        let db = Db {
            conn: database.conn,
        };

        Ok(Self {
            db: db.into(),
            router: Arc::new(Router::new()),
            action_lock: ActionLock::default(),
            facebook_api_version: facebook_api_version
                .unwrap_or("v19".to_string())
                .to_string(),
            page_access_token,
            addr: addr.unwrap_or(("0.0.0.0", 5555)),
        })
    }

    /// Adds routes from a [`Router`] to the application.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use russenger::prelude::*;
    ///
    /// async fn index(res: Res, req: Req) -> Result<()> {
    ///     res.send(TextModel::new(&req.user, "hello world")).await?;
    ///     Ok(())
    /// }
    ///
    /// async fn next_action(res: Res, req: Req) -> Result<()> {
    ///     let message: String = req.data.get_value()?;
    ///     res.send(TextModel::new(&req.user, &message)).await?;
    ///     Ok(())
    /// }
    ///
    /// let router = Router::new()
    ///     .add("/", index)
    ///     .add("/next_action", next_action);
    /// # let _ = router;
    /// ```
    pub fn attach(mut self, router: Router) -> Self {
        Arc::get_mut(&mut self.router)
            .expect("Router already shared")
            .routes
            .extend(router.routes);
        self
    }

    /// Starts the HTTP server and listens for Facebook webhook events.
    ///
    /// # Errors
    ///
    /// Returns an error if the server cannot start.
    pub async fn launch(self) -> error::Result<()> {
        run_server(self).await?;
        Ok(())
    }
}

fn print_info(host: &str, port: u16) {
    let url = format!("http://{}:{}", host, port);
    println!("Endpoints:");
    println!("  GET: {}/webhook - Webhook verification endpoint", url);
    println!("  POST: {}/webhook - Webhook core endpoint", url);
}

async fn run_server(app: App) -> error::Result<()> {
    let addr = app.addr.clone();
    print_info(&addr.0, addr.1);
    HttpServer::new(move || {
        ActixApp::new()
            .app_data(web::Data::new(app.clone()))
            .service(services::handlers::webhook_verify)
            .service(services::handlers::webhook_core)
            .service(fs::Files::new("/static", "static").show_files_listing())
    })
    .bind(addr)
    .unwrap()
    .run()
    .await
    .unwrap();
    Ok(())
}
