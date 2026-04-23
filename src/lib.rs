#![forbid(unsafe_code)]
#![deny(clippy::correctness)]

pub mod client;
pub mod config;
pub mod encoding;
pub mod error;
pub mod integrations;
pub mod pagination;
pub mod params;
pub mod response;
pub mod services;
pub mod streaming;
pub mod tool_runner;
pub mod types;
pub mod util;

pub use client::{Client, ClientBuilder, RequestOptions};
pub use config::{RequestConfig, RequestConfigBuilder};
pub use error::{ApiError, Error, ErrorDetail, Result};
pub use response::{Field, ResponseJson};
