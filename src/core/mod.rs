//! Core runtime types for Russenger applications.
//!
//! This module contains the request, response, and routing primitives used by
//! webhook actions.
//!
//! # Examples
//!
//! ```rust
//! use russenger::prelude::*;
//!
//! async fn greet(res: Res, req: Req) -> Result<()> {
//!     res.send(TextModel::new(&req.user, "Hello, welcome to our bot!")).await?;
//!     Ok(())
//! }
//! ```

pub mod request;
pub mod response;
pub mod router;
