//! Shared application state handed to every handler.

use crate::cache::SharedCache;
use crate::config::AppConfig;
use crate::store::SharedStore;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub store: SharedStore,
    pub cache: SharedCache,
}
