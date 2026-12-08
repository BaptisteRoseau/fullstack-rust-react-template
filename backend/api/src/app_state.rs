use std::sync::Arc;

use authenticator::Authenticator;
use axum::extract::FromRef;
use cache::Cache;
use config::Config;
use database::DatabasePool;
use storage::Storage;

#[derive(Clone)]
pub struct AppState {
    pub database: Arc<dyn DatabasePool>,
    pub storage: Arc<dyn Storage>,
    pub cache: Arc<dyn Cache>,
    pub authenticator: Arc<dyn Authenticator>,
    pub config: Arc<Config>,
}

impl AppState {
    pub fn new(
        database: Arc<dyn DatabasePool>,
        storage: Arc<dyn Storage>,
        cache: Arc<dyn Cache>,
        authenticator: Arc<dyn Authenticator>,
        config: Arc<Config>,
    ) -> Self {
        Self {
            database,
            storage,
            cache,
            authenticator,
            config,
        }
    }
}

impl FromRef<AppState> for Arc<dyn Storage> {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.storage.clone()
    }
}

impl FromRef<AppState> for Arc<dyn DatabasePool> {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.database.clone()
    }
}

impl FromRef<AppState> for Arc<dyn Cache> {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.cache.clone()
    }
}

impl FromRef<AppState> for Arc<dyn Authenticator> {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.authenticator.clone()
    }
}

impl FromRef<AppState> for Arc<Config> {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.config.clone()
    }
}
