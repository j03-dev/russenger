use std::{collections::HashMap, future::Future, pin::Pin};

use crate::core::{request::Req, response::Res};
use crate::error::Result;

type FutureResult = Pin<Box<dyn Future<Output = Result<()>> + Send>>;

/// A collection of action paths mapped to async handlers.
///
/// A `Router` is attached to an [`App`](crate::App) before launch. Each handler
/// receives a [`Res`] and a [`Req`] and must return a `Result<()>`.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// async fn index(res: Res, req: Req) -> Result<()> {
///     res.send(TextModel::new(&req.user, "Hello!")).await?;
///     Ok(())
/// }
///
/// let router = Router::new().add("/", index);
/// # let _ = router;
/// ```
pub struct Router {
    pub(crate) routes: HashMap<String, Box<dyn Fn(Res, Req) -> FutureResult + Send + Sync>>,
}

impl Router {
    /// Creates an empty router.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            routes: HashMap::new(),
        }
    }

    /// Registers an async handler for `path`.
    ///
    /// If a handler is already registered for the same path, it is replaced.
    pub fn add<F, Fut>(mut self, path: &str, action: F) -> Self
    where
        F: Fn(Res, Req) -> Fut + 'static + Send + Sync,
        Fut: Future<Output = Result<()>> + Send + 'static,
    {
        let boxed =
            Box::new(move |res: Res, req: Req| -> FutureResult { Box::pin(action(res, req)) });

        self.routes.insert(path.to_owned(), boxed);
        self
    }
}

/// Creates a [`Router`] from `(path, handler)` pairs.
///
/// # Examples
///
/// ```rust
/// use russenger::prelude::*;
///
/// async fn index(res: Res, req: Req) -> Result<()> {
///     Ok(())
/// }
///
/// let router = router![("/", index), ("/next", index)];
/// # let _ = router;
/// ```
#[macro_export]
macro_rules! router {
    ( $( ($path:expr, $action:expr) ),* $(,)? ) => {
        {
            russenger::prelude::Router::new()
            $(
                .add($path, $action)
            )*
        }
    };
}
