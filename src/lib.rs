//! # Bivia SDK
//!
//! Rust client for the [Bivia](https://api.articul8.ai/bivia) calibrated
//! decision engine. Provides typed, async methods for every endpoint.

pub mod client;
pub mod error;
pub mod resources;
pub mod types;

/// Crate version sent in the `X-A8-Client-App` header.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use client::{Client, ClientBuilder, FileUpload};
pub use error::BiviaError;
