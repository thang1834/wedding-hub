//! Wedding Hub backend (GĐ0): auth, organizations, media, notifications.
//!
//! English identifiers/comments; user-facing messages are Vietnamese.

pub mod audit;
pub mod auth;
pub mod booking;
pub mod cache;
pub mod config;
pub mod error;
pub mod growth;
pub mod lunar;
pub mod marketplace;
pub mod media;
pub mod models;
pub mod notifications;
pub mod orgs;
pub mod pg;
pub mod planning;
pub mod planning_io;
pub mod platform_ext;
pub mod rbac;
pub mod routes;
pub mod seed_data;
pub mod state;
pub mod store;
pub mod vendor_ops;

pub use routes::build_app;
pub use state::AppState;
